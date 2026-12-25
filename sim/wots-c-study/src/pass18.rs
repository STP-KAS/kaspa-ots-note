use crate::wots::{WotsKey, WotsTables};
use kaspa_addresses::{Address, Prefix, Version};
use kaspa_consensus_core::{
    block::Block,
    config::params::TESTNET14_PARAMS,
    hashing::{
        sighash::{SigHashReusedValuesUnsync, calc_schnorr_signature_hash},
        sighash_type::SIG_HASH_ALL,
    },
    mass::{ComputeBudget, MassCalculator, ScriptUnits},
    merkle::calc_hash_merkle_root,
    tx::{
        PopulatedTransaction, ScriptPublicKey, Transaction, TransactionInput, TransactionOutpoint, TransactionOutput,
        UtxoEntry,
    },
};
use kaspa_grpc_client::GrpcClient;
use kaspa_pow::State as PowState;
use kaspa_rpc_core::{RpcRawBlock, RpcTransaction, api::rpc::RpcApi};
use kaspa_txscript::{
    EngineCtx, EngineFlags, TxScriptEngine, caches::Cache, opcodes::codes, pay_to_address_script,
    pay_to_script_hash_script, pay_to_script_hash_signature_script_with_flags, script_builder::ScriptBuilder,
};
use secp256k1::{Keypair, Message, Secp256k1, SecretKey};
use slh_dsa::{ParameterSet, Sha2_128s, Shake192f, Shake256f, SigningKey, signature::Signer};
use std::fs::File;
use std::io::Write;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

fn mine_block_pow(block: &mut Block) -> u64 {
    let state = PowState::new(&block.header);
    let mut nonce = 0u64;
    loop {
        let (ok, _) = state.check_pow(nonce);
        if ok {
            let hdr = Arc::make_mut(&mut block.header);
            hdr.nonce = nonce;
            hdr.finalize();
            return nonce;
        }
        nonce = nonce.wrapping_add(1);
    }
}

async fn mine_one_block(client: &GrpcClient, miner_addr: &Address) -> (kaspa_hashes::Hash, usize, f64) {
    let resp = client.get_block_template(miner_addr.clone(), vec![]).await.expect("get_block_template");
    let mut block: Block = resp.block.try_into().expect("RpcBlock -> Block");
    let tx_count = block.transactions.len();
    mine_block_pow(&mut block);
    let h = block.hash();
    let t0 = Instant::now();
    let sub = client.submit_block(RpcRawBlock::from(&block), false).await.expect("submit_block");
    let dt = t0.elapsed().as_secs_f64() * 1e3;
    assert!(sub.report.is_success(), "submit_block rejected: {:?}", sub.report);
    (h, tx_count, dt)
}

fn sign_schnorr_input(tx: &mut Transaction, utxos: &[UtxoEntry], idx: usize, kp: &Keypair) {
    let reused = SigHashReusedValuesUnsync::new();
    let pop = PopulatedTransaction::new(tx, utxos.to_vec());
    let sh = calc_schnorr_signature_hash(&pop, idx, SIG_HASH_ALL, &reused);
    let sig = kp.sign_schnorr(Message::from_digest(sh.as_bytes()));
    tx.inputs[idx].signature_script = std::iter::once(65u8).chain(*sig.as_ref()).chain([SIG_HASH_ALL.to_u8()]).collect();
}

fn set_tx_storage_mass(tx: &mut Transaction, entry: &UtxoEntry, mc: &MassCalculator) {
    let cm = mc.calc_contextual_masses(&PopulatedTransaction::new(tx, vec![entry.clone()])).expect("contextual mass");
    tx.set_storage_mass(cm.storage_mass);
}

#[derive(Clone)]
struct FundedUtxo {
    outpoint: TransactionOutpoint,
    entry: UtxoEntry,
}

fn craft_block(tpl_block: Block, extra_txs: Vec<Transaction>) -> Block {
    let mut blk = tpl_block;
    let mut txs = (*blk.transactions).clone();
    txs.truncate(1);
    txs.extend(extra_txs);
    blk.transactions = Arc::new(txs);
    Arc::make_mut(&mut blk.header).hash_merkle_root = calc_hash_merkle_root(blk.transactions.iter());
    mine_block_pow(&mut blk);
    blk
}

async fn fanout_direct(
    client: &GrpcClient,
    miner_addr: &Address,
    miner_kp: &Keypair,
    coinbases: &mut Vec<FundedUtxo>,
    target_spk: &ScriptPublicKey,
    count: usize,
    amt_each: u64,
) -> Vec<FundedUtxo> {
    let mut out = Vec::with_capacity(count);
    let mut remaining = count;
    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);
    while remaining > 0 {
        let cb = coinbases.pop().expect("out of coinbases");
        let n_out = remaining.min(30);
        let fee = 50_000_000u64;
        let change = cb.entry.amount.checked_sub(amt_each * (n_out as u64) + fee).unwrap();
        let mut outputs = Vec::with_capacity(n_out + 1);
        for _ in 0..n_out {
            outputs.push(TransactionOutput::new(amt_each, target_spk.clone()));
        }
        if change >= 100_000_000 {
            outputs.push(TransactionOutput::new(change, pay_to_address_script(miner_addr)));
        }
        let mut tx = Transaction::new(
            1,
            vec![TransactionInput {
                previous_outpoint: cb.outpoint,
                signature_script: vec![],
                sequence: 0,
                compute_commit: ComputeBudget(10).into(),
            }],
            outputs,
            0, Default::default(), 0, vec![],
        );
        sign_schnorr_input(&mut tx, &[cb.entry.clone()], 0, miner_kp);
        set_tx_storage_mass(&mut tx, &cb.entry, &mc);
        let txid = tx.id();
        let tpl = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap();
        let blk = craft_block(tpl.block.try_into().unwrap(), vec![tx]);
        let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
        assert!(sub.report.is_success(), "fanout rejected: {:?}", sub.report);
        for idx in 0..n_out {
            out.push(FundedUtxo {
                outpoint: TransactionOutpoint::new(txid, idx as u32),
                entry: UtxoEntry::new(amt_each, target_spk.clone(), 0, false, None),
            });
        }
        remaining -= n_out;
    }
    out
}

fn read_proc_metrics(pid: u32) -> (u64, f64) {
    let mut rss_kb = 0u64;
    if let Ok(st) = std::fs::read_to_string(format!("/proc/{pid}/status")) {
        for line in st.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                if let Some(val) = rest.split_whitespace().next() { rss_kb = val.parse().unwrap_or(0); }
            }
        }
    }
    let mut cpu_ticks = 0.0f64;
    if let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        if let Some(rparen) = stat.rfind(')') {
            let fields: Vec<&str> = stat[rparen + 2..].split_whitespace().collect();
            if fields.len() > 13 {
                cpu_ticks = fields[11].parse::<f64>().unwrap_or(0.0) + fields[12].parse::<f64>().unwrap_or(0.0);
            }
        }
    }
    (rss_kb, cpu_ticks)
}

struct ProcSampler {
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<(f64, f64)>>,
}
impl ProcSampler {
    fn start(pid: u32) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let s2 = stop.clone();
        let handle = std::thread::spawn(move || {
            let (mut max_rss, mut prev_ticks) = read_proc_metrics(pid);
            let mut prev_t = Instant::now();
            let mut max_cpu = 0.0f64;
            while !s2.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(50));
                let (rss, ticks) = read_proc_metrics(pid);
                let dt = prev_t.elapsed().as_secs_f64();
                if dt > 0.01 {
                    let c = ((ticks - prev_ticks) / 100.0) / dt * 100.0;
                    if c > max_cpu { max_cpu = c; }
                }
                if rss > max_rss { max_rss = rss; }
                prev_ticks = ticks;
                prev_t = Instant::now();
            }
            (max_rss as f64 / 1024.0, max_cpu)
        });
        Self { stop, handle: Some(handle) }
    }
    fn finish(mut self) -> (f64, f64) {
        self.stop.store(true, Ordering::Relaxed);
        self.handle.take().unwrap().join().unwrap()
    }
}

fn build_multi_sphincs_redeem<P: ParameterSet>(tag: i64, n: usize, checks: usize, flip_idx: Option<usize>) -> (Vec<u8>, Vec<u8>) {
    let msg = [0x42u8; 32];
    let sk = SigningKey::<P>::slh_keygen_internal(&vec![0x11u8; n], &vec![0x22u8; n], &vec![0x33u8; n]);
    let pk = sk.as_ref().to_bytes().to_vec();
    let sig = sk.sign(&msg).to_bytes().to_vec();
    let mut bad_msg = msg;
    bad_msg[0] ^= 1;

    let mut rb = ScriptBuilder::new();
    for i in 0..checks {
        let m = if flip_idx == Some(i) { &bad_msg } else { &msg };
        rb.add_op(codes::OpDup).unwrap()
            .add_data(m).unwrap()
            .add_data(&pk).unwrap()
            .add_i64(tag).unwrap()
            .add_ops(&[codes::OpSphincs, codes::OpVerify]).unwrap();
    }
    rb.add_ops(&[codes::OpDrop, codes::OpTrue]).unwrap();
    (rb.drain(), sig)
}

fn build_multi_wots_redeem(checks: usize, flip_idx: Option<usize>) -> (Vec<u8>, Vec<u8>) {
    let wtables = WotsTables::new(5);
    let kp = WotsKey::from_seed(&wtables, &[0x55u8; 32]);
    let msg = [0x42u8; 32];
    let mut bad_msg = msg;
    bad_msg[0] ^= 1;
    let sig = kp.sign(&wtables, &msg).0;
    let mut rb = ScriptBuilder::new();
    for i in 0..checks {
        let m = if flip_idx == Some(i) { &bad_msg } else { &msg };
        rb.add_op(codes::OpDup).unwrap()
            .add_data(m).unwrap()
            .add_data(&kp.public_key).unwrap()
            .add_i64(0).unwrap()
            .add_ops(&[codes::OpWotsC, codes::OpVerify]).unwrap();
    }
    rb.add_ops(&[codes::OpDrop, codes::OpTrue]).unwrap();
    (rb.drain(), sig)
}

pub fn run_pass18() {
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
    rt.block_on(run_pass18_async());
}

async fn run_pass18_async() {
    let rpc_url = std::env::var("TN14_RPC_URL").unwrap_or_else(|_| "grpc://127.0.0.1:28110".to_string());
    let kaspad_pid: u32 = std::env::var("TN14_KASPAD_PID").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    println!("=== PASS 18: ComputeBudget Griefing, Invalid-Sig Mempool DoS & Mempool-vs-Consensus Matrix ===");
    println!("RPC: {rpc_url} | kaspad PID: {kaspad_pid}");

    let client = GrpcClient::connect(rpc_url.clone()).await.expect("connect TN14 kaspad");
    let secp = Secp256k1::new();
    let miner_kp = Keypair::from_secret_key(&secp, &SecretKey::from_slice(&[0x41u8; 32]).unwrap());
    let miner_addr = Address::new(Prefix::Testnet, Version::PubKey, &miner_kp.x_only_public_key().0.serialize());
    let miner_spk = pay_to_address_script(&miner_addr);
    let recip_kp = Keypair::from_secret_key(&secp, &SecretKey::from_slice(&[0x42u8; 32]).unwrap());
    let recip_addr = Address::new(Prefix::Testnet, Version::PubKey, &recip_kp.x_only_public_key().0.serialize());
    let recip_spk = pay_to_address_script(&recip_addr);
    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);
    let cache: Cache<kaspa_txscript::SigCacheKey, bool> = Cache::new(0);
    let flags = EngineFlags::default();

    println!("Mining 1045 blocks for coinbase maturity...");
    for _ in 0..1045 { mine_one_block(&client, &miner_addr).await; }
    let dag = client.get_block_dag_info().await.unwrap();
    let mut coinbases: Vec<FundedUtxo> = client
        .get_utxos_by_addresses(vec![miner_addr.clone()]).await.unwrap()
        .into_iter()
        .filter(|e| e.utxo_entry.block_daa_score + 1000 <= dag.virtual_daa_score && e.utxo_entry.amount >= 4_000_000_000)
        .map(|e| FundedUtxo { outpoint: e.outpoint.into(), entry: e.utxo_entry.into() })
        .collect();
    println!("Matured {} coinbases (virtual_daa={}).", coinbases.len(), dag.virtual_daa_score);

    // -------------------------------------------------------------------------
    // PART 18A: ComputeBudget Exact Off-by-1 & Over-Commit Block-Stuffing Griefing
    // -------------------------------------------------------------------------
    println!("\n--- PART 18A: ComputeBudget Off-by-1 Boundaries & Block-Stuffing Griefing ---");
    {
        let (redeem, sig) = build_multi_wots_redeem(1, None);
        let spk = pay_to_script_hash_script(&redeem);
        let mut utxos = fanout_direct(&client, &miner_addr, &miner_kp, &mut coinbases, &spk, 4, 200_000_000).await;
        let push = ScriptBuilder::new().add_data(&sig).unwrap().drain();
        let ss = pay_to_script_hash_signature_script_with_flags(redeem, push, flags).unwrap();

        // Find exact required ComputeBudget for 1x OpWotsC (~139,000 units -> ComputeBudget(14) covers 140,000 units)
        let u0 = &utxos[0];
        let mut probe_tx = Transaction::new(
            1,
            vec![TransactionInput {
                previous_outpoint: u0.outpoint,
                signature_script: ss.clone(),
                sequence: 0,
                compute_commit: ComputeBudget(100).into(),
            }],
            vec![TransactionOutput::new(150_000_000, recip_spk.clone())],
            0, Default::default(), 0, vec![],
        );
        let r = SigHashReusedValuesUnsync::new();
        let pop = PopulatedTransaction::new(&probe_tx, vec![u0.entry.clone()]);
        let mut vm = TxScriptEngine::from_transaction_input(
            &pop, &probe_tx.inputs[0], 0, &u0.entry, EngineCtx::new(&cache).with_reused(&r).with_pq_opcodes(true), flags,
        );
        vm.execute().unwrap();
        let used = vm.used_script_units().0;
        let req_budget = ComputeBudget::checked_covering_script_units(ScriptUnits(used)).unwrap().value();
        println!("  1x OpWotsC used_units={} -> exact ComputeBudget({})", used, req_budget);

        for (label, bval) in [
            ("ComputeBudget(0)", 0u16),
            ("req_budget - 1", req_budget - 1),
            ("req_budget (exact)", req_budget),
            ("req_budget + 1", req_budget + 1),
        ] {
            let u = utxos.pop().unwrap();
            probe_tx.inputs[0].previous_outpoint = u.outpoint;
            probe_tx.inputs[0].compute_commit = ComputeBudget(bval).into();
            set_tx_storage_mass(&mut probe_tx, &u.entry, &mc);
            let mp = client.submit_transaction(RpcTransaction::from(&probe_tx), false).await;
            println!("  {:<22} (val={:2}): mempool={:?}", label, bval, mp.as_ref().map(|_| "ACCEPTED").map_err(|e| format!("{e}")));
        }
        mine_one_block(&client, &miner_addr).await; // drain mempool
    }

    // Over-Commit Block-Stuffing Griefing Test!
    println!("\n--- PART 18A-2: Over-Commit Block-Stuffing Griefing Test ---");
    {
        let mut honest_utxos = fanout_direct(&client, &miner_addr, &miner_kp, &mut coinbases, &miner_spk, 11, 200_000_000).await;
        // 1) Build 1 tiny 1-in/1-out Schnorr tx declaring ComputeBudget(4950) => ~495,000 compute mass (99% of block!)
        let stuff_u = honest_utxos.pop().unwrap();
        // Check minimum fee needed: try 500,000 sompi (0.005 tKAS = 1 sompi/mass!) first, then 5,000,000 sompi if needed
        let mut stuffed_tx = Transaction::new(
            1,
            vec![TransactionInput {
                previous_outpoint: stuff_u.outpoint,
                signature_script: vec![],
                sequence: 0,
                compute_commit: ComputeBudget(4950).into(),
            }],
            vec![TransactionOutput::new(stuff_u.entry.amount - 50_000_000, recip_spk.clone())],
            0, Default::default(), 0, vec![],
        );
        sign_schnorr_input(&mut stuffed_tx, &[stuff_u.entry.clone()], 0, &miner_kp);
        set_tx_storage_mass(&mut stuffed_tx, &stuff_u.entry, &mc);
        let nc = mc.calc_non_contextual_masses(&stuffed_tx);
        let mp_500k = client.submit_transaction(RpcTransaction::from(&stuffed_tx), false).await;
        println!(
            "  Over-commit Schnorr tx: bytes={} ComputeBudget(4950) C={} T={} fee=50,000,000 sompi (0.50 tKAS = 100 sompi/mass) -> mempool={:?}",
            stuffed_tx.inputs[0].signature_script.len() + 180, nc.compute_mass, nc.transient_mass,
            mp_500k.as_ref().map(|_| "ACCEPTED").map_err(|e| format!("{e}"))
        );

        // 2) Submit 10 normal honest Schnorr txs (fee 50,000 sompi each, ~2,000 mass each)
        let mut honest_accepted = 0usize;
        for u in honest_utxos {
            let mut htx = Transaction::new(
                1,
                vec![TransactionInput {
                    previous_outpoint: u.outpoint,
                    signature_script: vec![],
                    sequence: 0,
                    compute_commit: ComputeBudget(2).into(),
                }],
                vec![TransactionOutput::new(u.entry.amount - 500_000, recip_spk.clone())],
                0, Default::default(), 0, vec![],
            );
            sign_schnorr_input(&mut htx, &[u.entry.clone()], 0, &miner_kp);
            set_tx_storage_mass(&mut htx, &u.entry, &mc);
            if client.submit_transaction(RpcTransaction::from(&htx), false).await.is_ok() {
                honest_accepted += 1;
            }
        }
        // 3) Call get_block_template and see how many txs get packed!
        let tpl = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap();
        let blk: Block = tpl.block.try_into().unwrap();
        let non_cb = blk.transactions.len() - 1;
        let stuffed_in_blk = blk.transactions.iter().any(|t| t.id() == stuffed_tx.id());
        println!(
            "  Honest txs admitted to mempool: {}/10 | get_block_template packed non-cb txs: {} | over-commit tx included: {}",
            honest_accepted, non_cb, stuffed_in_blk
        );
        // Drain mempool
        for _ in 0..3 { mine_one_block(&client, &miner_addr).await; }
    }

    // -------------------------------------------------------------------------
    // PART 18B: Invalid-Signature Mempool CPU DoS Audit (submit_transaction)
    // -------------------------------------------------------------------------
    println!("\n--- PART 18B: Invalid-Signature Mempool CPU DoS Audit (submit_transaction) ---");
    let mut dos_csv = File::create("/workspace/ots-study/logs/pass18-mempool-dos.csv").unwrap();
    writeln!(dos_csv, "case,checks,flip_pos,submit_ms,err").unwrap();

    // Test single invalid submissions for Shake256f (5 chk first/last), Shake192f (5 chk last), Sha2_128s (15 chk last), OpWotsC (15 chk last)
    let mut test_invalid = |label: &str, redeem: Vec<u8>, sig: Vec<u8>, checks: usize, flip_pos: &str, budget: u16, u: FundedUtxo| {
        let client_ref = &client;
        let recip_ref = &recip_spk;
        let mc_ref = &mc;
        let label_s = label.to_string();
        let fp_s = flip_pos.to_string();
        async move {
            let push = ScriptBuilder::new().add_data(&sig).unwrap().drain();
            let ss = pay_to_script_hash_signature_script_with_flags(redeem, push, flags).unwrap();
            let mut tx = Transaction::new(
                1,
                vec![TransactionInput {
                    previous_outpoint: u.outpoint,
                    signature_script: ss,
                    sequence: 0,
                    compute_commit: ComputeBudget(budget).into(),
                }],
                vec![TransactionOutput::new(100_000_000, recip_ref.clone())],
                0, Default::default(), 0, vec![],
            );
            set_tx_storage_mass(&mut tx, &u.entry, mc_ref);
            let t0 = Instant::now();
            let res = client_ref.submit_transaction(RpcTransaction::from(&tx), false).await;
            let dt = t0.elapsed().as_secs_f64() * 1e3;
            let err_s = format!("{:?}", res.err());
            println!("  {:<30} chk={:2} flip={:<5} -> {:6.2} ms | {}", label_s, checks, fp_s, dt, &err_s[..err_s.len().min(70)]);
            (tx, dt, err_s)
        }
    };

    let (r_256f_last, s_256f) = build_multi_sphincs_redeem::<Shake256f>(11, 32, 5, Some(4));
    let spk_256f_last = pay_to_script_hash_script(&r_256f_last);
    let mut u_256f_last = fanout_direct(&client, &miner_addr, &miner_kp, &mut coinbases, &spk_256f_last, 2, 200_000_000).await;
    let (_bad_256f_tx, dt_last, e1) = test_invalid("Shake256f_5chk_last_bad", r_256f_last.clone(), s_256f.clone(), 5, "last", 4460, u_256f_last.pop().unwrap()).await;
    writeln!(dos_csv, "Shake256f_5chk_last_bad,5,last,{:.2},{}", dt_last, e1.replace('"', "'").replace(',', ";")).unwrap();



    let (r_256f_first, _) = build_multi_sphincs_redeem::<Shake256f>(11, 32, 5, Some(0));
    let spk_256f_first = pay_to_script_hash_script(&r_256f_first);
    let mut u_256f_first = fanout_direct(&client, &miner_addr, &miner_kp, &mut coinbases, &spk_256f_first, 1, 200_000_000).await;
    let (_, dt_first, e2) = test_invalid("Shake256f_5chk_first_bad", r_256f_first, s_256f.clone(), 5, "first", 4500, u_256f_first.pop().unwrap()).await;
    writeln!(dos_csv, "Shake256f_5chk_first_bad,5,first,{:.2},{}", dt_first, e2.replace('"', "'")).unwrap();

    let (r_192f, s_192f) = build_multi_sphincs_redeem::<Shake192f>(7, 24, 5, Some(4));
    let spk_192f = pay_to_script_hash_script(&r_192f);
    let mut u_192f = fanout_direct(&client, &miner_addr, &miner_kp, &mut coinbases, &spk_192f, 1, 200_000_000).await;
    let (bad_192f_tx, dt_192, e3) = test_invalid("Shake192f_5chk_last_bad", r_192f, s_192f, 5, "last", 4400, u_192f.pop().unwrap()).await;
    writeln!(dos_csv, "Shake192f_5chk_last_bad,5,last,{:.2},{}", dt_192, e3.replace('"', "'")).unwrap();

    let (r_128s, s_128s) = build_multi_sphincs_redeem::<Sha2_128s>(0, 16, 15, Some(14));
    let spk_128s = pay_to_script_hash_script(&r_128s);
    let mut u_128s = fanout_direct(&client, &miner_addr, &miner_kp, &mut coinbases, &spk_128s, 1, 200_000_000).await;
    let (_, dt_128, e4) = test_invalid("Sha2_128s_15chk_last_bad", r_128s, s_128s, 15, "last", 1050, u_128s.pop().unwrap()).await;
    writeln!(dos_csv, "Sha2_128s_15chk_last_bad,15,last,{:.2},{}", dt_128, e4.replace('"', "'")).unwrap();

    let (r_w15, s_w15) = build_multi_wots_redeem(15, Some(14));
    let spk_w15 = pay_to_script_hash_script(&r_w15);
    let mut u_w15 = fanout_direct(&client, &miner_addr, &miner_kp, &mut coinbases, &spk_w15, 1, 200_000_000).await;
    let (_, dt_w15, e5) = test_invalid("OpWotsC_15chk_last_bad", r_w15, s_w15, 15, "last", 220, u_w15.pop().unwrap()).await;
    writeln!(dos_csv, "OpWotsC_15chk_last_bad,15,last,{:.2},{}", dt_w15, e5.replace('"', "'")).unwrap();

    // Repeat the EXACT same invalid Shake192f_5chk tx immediately to see if kaspad caches rejections or re-verifies!
    let t_dup = Instant::now();
    let _ = client.submit_transaction(RpcTransaction::from(&bad_192f_tx), false).await;
    let dt_dup = t_dup.elapsed().as_secs_f64() * 1e3;
    println!("  Repeat EXACT same invalid Shake192f -> {:6.2} ms (if ~= 23ms, NO rejection cache!)", dt_dup);
    writeln!(dos_csv, "Shake192f_5chk_exact_repeat,5,last,{:.2},repeat", dt_dup).unwrap();

    // 100-tx Invalid Shake192f Mempool Flood (50 sequential + 104 concurrent 8-task)
    println!("  Running 50 sequential + 104 concurrent (8-task) invalid Shake192f_5chk mempool flood...");
    let sampler1 = if kaspad_pid > 0 { Some(ProcSampler::start(kaspad_pid)) } else { None };
    let t_seq = Instant::now();
    for i in 0..50u64 {
        let mut tx = bad_192f_tx.clone();
        tx.lock_time = i; // distinct txid each time!
        let _ = client.submit_transaction(RpcTransaction::from(&tx), false).await;
    }
    let dt_seq = t_seq.elapsed().as_secs_f64();
    let (rss_seq, cpu_seq) = sampler1.map(|s| s.finish()).unwrap_or((0.0, 0.0));
    println!("  50 sequential invalid Shake192f: {:.2}s ({:.1} rej/s, {:.2} ms/tx) | kaspad peak RSS={:.1}MB CPU={:.1}%", dt_seq, 50.0 / dt_seq, dt_seq * 1e3 / 50.0, rss_seq, cpu_seq);

    let sampler2 = if kaspad_pid > 0 { Some(ProcSampler::start(kaspad_pid)) } else { None };
    let t_conc = Instant::now();
    let mut futs = Vec::new();
    for tid in 0..8u64 {
        let url_c = rpc_url.clone();
        let base_tx = bad_192f_tx.clone();
        futs.push(tokio::spawn(async move {
            let c = GrpcClient::connect(url_c).await.unwrap();
            for j in 0..13u64 {
                let mut tx = base_tx.clone();
                tx.lock_time = 1000 + tid * 100 + j;
                let _ = c.submit_transaction(RpcTransaction::from(&tx), false).await;
            }
        }));
    }
    for f in futs { f.await.unwrap(); }
    let dt_conc = t_conc.elapsed().as_secs_f64();
    let (rss_conc, cpu_conc) = sampler2.map(|s| s.finish()).unwrap_or((0.0, 0.0));
    println!("  104 concurrent (8-task) invalid Shake192f: {:.2}s ({:.1} rej/s) | kaspad peak RSS={:.1}MB CPU={:.1}%", dt_conc, 104.0 / dt_conc, rss_conc, cpu_conc);

    // -------------------------------------------------------------------------
    // PART 18C: Mempool-vs-Consensus Asymmetry Matrix
    // -------------------------------------------------------------------------
    println!("\n--- PART 18C: Mempool-vs-Consensus Asymmetry Matrix ---");
    let mut asym_csv = File::create("/workspace/ots-study/logs/pass18-asymmetry.csv").unwrap();
    writeln!(asym_csv, "case,mempool,consensus,asymmetry").unwrap();

    // Helper: test both submit_transaction (mempool) and craft_block + submit_block (consensus)
    let mut check_pair = |label: &str, tx: Transaction| {
        let client_ref = &client;
        let miner_ref = &miner_addr;
        let label_s = label.to_string();
        async move {
            let mp = client_ref.submit_transaction(RpcTransaction::from(&tx), false).await;
            let mp_ok = mp.is_ok();
            let mp_s = if mp_ok { "ACCEPT".to_string() } else { "REJECT".to_string() };
            let cons_ok = if mp_ok {
                // Mine it in a block
                let (_, _, _) = mine_one_block(client_ref, miner_ref).await;
                true
            } else {
                let tpl = client_ref.get_block_template(miner_ref.clone(), vec![]).await.unwrap();
                let blk = craft_block(tpl.block.try_into().unwrap(), vec![tx]);
                let sub = client_ref.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
                sub.report.is_success()
            };
            let cons_s = if cons_ok { "ACCEPT" } else { "REJECT" };
            let asym = if mp_ok != cons_ok { "ASYMMETRIC" } else { "MATCH" };
            println!("  {:<34} | mempool={:<6} | consensus={:<6} | {}", label_s, mp_s, cons_s, asym);
            (mp_s, cons_s.to_string(), asym.to_string())
        }
    };

    // 1. Sha2_128s multi-check: 1, 15, 16, 20 checks
    for &chk in &[1usize, 15, 16, 20] {
        let (r, s) = build_multi_sphincs_redeem::<Sha2_128s>(0, 16, chk, None);
        let spk = pay_to_script_hash_script(&r);
        let mut us = fanout_direct(&client, &miner_addr, &miner_kp, &mut coinbases, &spk, 1, 200_000_000).await;
        let u = us.pop().unwrap();
        let push = ScriptBuilder::new().add_data(&s).unwrap().drain();
        let ss = pay_to_script_hash_signature_script_with_flags(r, push, flags).unwrap();
        let mut tx = Transaction::new(
            1,
            vec![TransactionInput {
                previous_outpoint: u.outpoint,
                signature_script: ss,
                sequence: 0,
                compute_commit: ComputeBudget((chk as u16) * 70 + 10).into(),
            }],
            vec![TransactionOutput::new(150_000_000, recip_spk.clone())],
            0, Default::default(), 0, vec![],
        );
        set_tx_storage_mass(&mut tx, &u.entry, &mc);
        let lbl = format!("P2SH_Sha2_128s_{chk}chk");
        let (m, c, a) = check_pair(&lbl, tx).await;
        writeln!(asym_csv, "{},{},{},{}", lbl, m, c, a).unwrap();
    }

    // 2. OpWotsC multi-check: 1, 15, 16, 100 checks
    for &chk in &[1usize, 15, 16, 100] {
        let (r, s) = build_multi_wots_redeem(chk, None);
        let spk = pay_to_script_hash_script(&r);
        let mut us = fanout_direct(&client, &miner_addr, &miner_kp, &mut coinbases, &spk, 1, 200_000_000).await;
        let u = us.pop().unwrap();
        let push = ScriptBuilder::new().add_data(&s).unwrap().drain();
        let ss = pay_to_script_hash_signature_script_with_flags(r, push, flags).unwrap();
        let mut tx = Transaction::new(
            1,
            vec![TransactionInput {
                previous_outpoint: u.outpoint,
                signature_script: ss,
                sequence: 0,
                compute_commit: ComputeBudget((chk as u16) * 15 + 10).into(),
            }],
            vec![TransactionOutput::new(150_000_000, recip_spk.clone())],
            0, Default::default(), 0, vec![],
        );
        set_tx_storage_mass(&mut tx, &u.entry, &mc);
        let lbl = format!("P2SH_OpWotsC_{chk}chk");
        let (m, c, a) = check_pair(&lbl, tx).await;
        writeln!(asym_csv, "{},{},{},{}", lbl, m, c, a).unwrap();
    }

    // 3. P2SH OpSigHash repeated 100x & 1000x (does p2sh_sig_scanner count OpSigHash?!)
    for &cnt in &[10usize, 100, 1000] {
        let mut r = Vec::with_capacity(cnt * 3 + 4);
        r.push(1); r.push(0x01);
        for _ in 0..cnt { r.push(codes::OpDup); r.push(codes::OpSigHash); r.push(codes::OpDrop); }
        r.push(codes::OpDrop); r.push(codes::OpTrue);
        let spk = pay_to_script_hash_script(&r);
        let mut us = fanout_direct(&client, &miner_addr, &miner_kp, &mut coinbases, &spk, 1, 200_000_000).await;
        let u = us.pop().unwrap();
        let ss = pay_to_script_hash_signature_script_with_flags(r, vec![], flags).unwrap();
        let mut tx = Transaction::new(
            1,
            vec![TransactionInput {
                previous_outpoint: u.outpoint,
                signature_script: ss,
                sequence: 0,
                compute_commit: ComputeBudget(10).into(),
            }],
            vec![TransactionOutput::new(150_000_000, recip_spk.clone())],
            0, Default::default(), 0, vec![],
        );
        set_tx_storage_mass(&mut tx, &u.entry, &mc);
        let lbl = format!("P2SH_OpSigHash_{cnt}x");
        let (m, c, a) = check_pair(&lbl, tx).await;
        writeln!(asym_csv, "{},{},{},{}", lbl, m, c, a).unwrap();
    }

    // 4. Bare (non-P2SH) OpWotsC SPK
    {
        let wtables = WotsTables::new(5);
        let kp = WotsKey::from_seed(&wtables, &[0x88u8; 32]);
        let msg = [0x42u8; 32];
        let sig = kp.sign(&wtables, &msg).0;
        let bare_spk_bytes = ScriptBuilder::new().add_data(&msg).unwrap().add_data(&kp.public_key).unwrap().add_i64(0).unwrap().add_op(codes::OpWotsC).unwrap().drain();
        let bare_spk = ScriptPublicKey::new(0, bare_spk_bytes.into());
        let mut us = fanout_direct(&client, &miner_addr, &miner_kp, &mut coinbases, &bare_spk, 1, 200_000_000).await;
        let u = us.pop().unwrap();
        let ss = ScriptBuilder::new().add_data(&sig).unwrap().drain();
        let mut tx = Transaction::new(
            1,
            vec![TransactionInput {
                previous_outpoint: u.outpoint,
                signature_script: ss,
                sequence: 0,
                compute_commit: ComputeBudget(20).into(),
            }],
            vec![TransactionOutput::new(150_000_000, recip_spk.clone())],
            0, Default::default(), 0, vec![],
        );
        set_tx_storage_mass(&mut tx, &u.entry, &mc);
        let (m, c, a) = check_pair("Bare_NonP2SH_OpWotsC", tx).await;
        writeln!(asym_csv, "Bare_NonP2SH_OpWotsC,{},{},{}", m, c, a).unwrap();
    }

    // 5. KIP-0009 dust (1,000 sompi) + high ComputeBudget(2000)
    {
        let mut us = fanout_direct(&client, &miner_addr, &miner_kp, &mut coinbases, &miner_spk, 1, 200_000_000).await;
        let u = us.pop().unwrap();
        let mut tx = Transaction::new(
            1,
            vec![TransactionInput {
                previous_outpoint: u.outpoint,
                signature_script: vec![],
                sequence: 0,
                compute_commit: ComputeBudget(2000).into(),
            }],
            vec![
                TransactionOutput::new(1_000, recip_spk.clone()), // dust!
                TransactionOutput::new(150_000_000, recip_spk.clone()),
            ],
            0, Default::default(), 0, vec![],
        );
        sign_schnorr_input(&mut tx, &[u.entry.clone()], 0, &miner_kp);
        let cm = mc.calc_contextual_masses(&PopulatedTransaction::new(&tx, vec![u.entry.clone()]));
        println!("  KIP-0009 dust (1,000 sompi) + ComputeBudget(2000): contextual_mass={:?}", cm);
        if let Some(c) = cm {
            tx.set_storage_mass(c.storage_mass);
            let (m, cs, a) = check_pair("Dust_1000sompi_HighBudget", tx).await;
            writeln!(asym_csv, "Dust_1000sompi_HighBudget,{},{},{}", m, cs, a).unwrap();
        }
    }

    let final_info = client.get_block_dag_info().await.unwrap();
    println!("\nPASS 18 COMPLETE. Final virtual_daa={} blocks={}", final_info.virtual_daa_score, final_info.block_count);
}

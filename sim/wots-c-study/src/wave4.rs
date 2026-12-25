use crate::wots::{WotsKey, WotsTables};
use kaspa_addresses::{Address, Prefix, Version};
use kaspa_consensus_core::{
    block::Block,
    config::params::TESTNET14_PARAMS,
    hashing::{
        sighash::{SigHashReusedValuesUnsync, calc_schnorr_signature_hash},
        sighash_type::SIG_HASH_ALL,
    },
    mass::{ComputeBudget, MassCalculator},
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
use slh_dsa::{ParameterSet, Sha2_128s, Shake128f, Shake192f, Shake256f, SigningKey, signature::Signer};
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
    let rpc_block: RpcRawBlock = (&block).into();
    let t0 = Instant::now();
    let sub = client.submit_block(rpc_block, false).await.expect("submit_block");
    let dt_ms = t0.elapsed().as_secs_f64() * 1e3;
    assert!(sub.report.is_success(), "submit_block rejected: {:?}", sub.report);
    (h, tx_count, dt_ms)
}

fn set_tx_storage_mass(tx: &mut Transaction, entry: &UtxoEntry, mc: &MassCalculator) {
    let cm = mc.calc_contextual_masses(&PopulatedTransaction::new(tx, vec![entry.clone()])).expect("contextual mass");
    tx.set_mass(cm.storage_mass);
}

fn sign_schnorr_input(tx: &mut Transaction, utxos: &[UtxoEntry], idx: usize, kp: &Keypair) {
    let reused = SigHashReusedValuesUnsync::new();
    let pop = PopulatedTransaction::new(tx, utxos.to_vec());
    let sh = calc_schnorr_signature_hash(&pop, idx, SIG_HASH_ALL, &reused);
    let sig = kp.sign_schnorr(Message::from_digest(sh.as_bytes()));
    tx.inputs[idx].signature_script = std::iter::once(65u8).chain(*sig.as_ref()).chain([SIG_HASH_ALL.to_u8()]).collect();
}

#[derive(Clone)]
struct FundedUtxo {
    outpoint: TransactionOutpoint,
    entry: UtxoEntry,
}

async fn fanout_coinbases(
    client: &GrpcClient,
    miner_addr: &Address,
    miner_kp: &Keypair,
    coinbases: &mut Vec<FundedUtxo>,
    target_spk: &ScriptPublicKey,
    count: usize,
) -> Vec<FundedUtxo> {
    let mut out = Vec::with_capacity(count);
    let mut remaining = count;
    let mut pending_in_block = 0usize;
    while remaining > 0 {
        let cb = coinbases.pop().expect("out of matured coinbases for fanout");
        let n_out = remaining.min(40);
        let amt_each = 100_000_000u64; // 1.0 tKAS
        let fee = 10_000_000u64; // 0.10 tKAS (plenty for 41-out compute mass at 100 sompi/mass)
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
            0,
            Default::default(),
            0,
            vec![],
        );
        sign_schnorr_input(&mut tx, &[cb.entry], 0, miner_kp);
        let txid = client.submit_transaction(RpcTransaction::from(&tx), false).await.expect("submit fanout tx");
        for idx in 0..n_out {
            out.push(FundedUtxo {
                outpoint: TransactionOutpoint::new(txid, idx as u32),
                entry: UtxoEntry::new(amt_each, target_spk.clone(), 0, false, None),
            });
        }
        remaining -= n_out;
        pending_in_block += 1;
        if pending_in_block >= 1 {
            mine_one_block(client, miner_addr).await;
            pending_in_block = 0;
        }
    }
    // Drain any residual mempool txs completely so 100% of fanout UTXOs are confirmed
    loop {
        let (_, cnt, _) = mine_one_block(client, miner_addr).await;
        if cnt <= 1 {
            break;
        }
    }
    out
}

fn build_wots_honest_tx(
    u: &FundedUtxo,
    wkey: &WotsKey,
    tables: &WotsTables,
    redeem: &[u8],
    recip_spk: &ScriptPublicKey,
    change_spk: &ScriptPublicKey,
    cache: &Cache<kaspa_txscript::SigCacheKey, bool>,
    flags: EngineFlags,
    mc: &MassCalculator,
) -> Transaction {
    let mut tx = Transaction::new(
        1,
        vec![TransactionInput {
            previous_outpoint: u.outpoint,
            signature_script: vec![],
            sequence: 0,
            compute_commit: ComputeBudget(15).into(),
        }],
        vec![
            TransactionOutput::new(98_000_000, recip_spk.clone()),
        ],
        0,
        Default::default(),
        0,
        vec![],
    );
    let r = SigHashReusedValuesUnsync::new();
    let sh = calc_schnorr_signature_hash(&PopulatedTransaction::new(&tx, vec![u.entry.clone()]), 0, SIG_HASH_ALL, &r);
    let (sig, _, _) = wkey.sign(tables, &sh.as_bytes());
    let push = ScriptBuilder::new().add_data(&sig).unwrap().drain();
    tx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(redeem.to_vec(), push, flags).unwrap();
    let used = {
        let pop = PopulatedTransaction::new(&tx, vec![u.entry.clone()]);
        let mut vm = TxScriptEngine::from_transaction_input(
            &pop,
            &tx.inputs[0],
            0,
            &u.entry,
            EngineCtx::new(cache).with_reused(&r).with_pq_opcodes(true),
            flags,
        );
        vm.execute().unwrap();
        vm.used_script_units()
    };
    tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(used).unwrap().into();
    set_tx_storage_mass(&mut tx, &u.entry, mc);
    tx
}

fn build_sphincs_honest_tx<P: ParameterSet>(
    u: &FundedUtxo,
    sk: &SigningKey<P>,
    redeem: &[u8],
    recip_spk: &ScriptPublicKey,
    change_spk: &ScriptPublicKey,
    cache: &Cache<kaspa_txscript::SigCacheKey, bool>,
    flags: EngineFlags,
    mc: &MassCalculator,
) -> Transaction {
    let mut tx = Transaction::new(
        1,
        vec![TransactionInput {
            previous_outpoint: u.outpoint,
            signature_script: vec![],
            sequence: 0,
            compute_commit: ComputeBudget(15).into(),
        }],
        vec![
            TransactionOutput::new(95_000_000, recip_spk.clone()),
        ],
        0,
        Default::default(),
        0,
        vec![],
    );
    let r = SigHashReusedValuesUnsync::new();
    let sh = calc_schnorr_signature_hash(&PopulatedTransaction::new(&tx, vec![u.entry.clone()]), 0, SIG_HASH_ALL, &r);
    let sig = sk.sign(&sh.as_bytes()).to_bytes();
    let push = ScriptBuilder::new().add_data(&sig).unwrap().drain();
    tx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(redeem.to_vec(), push, flags).unwrap();
    let used = {
        let pop = PopulatedTransaction::new(&tx, vec![u.entry.clone()]);
        let mut vm = TxScriptEngine::from_transaction_input(
            &pop,
            &tx.inputs[0],
            0,
            &u.entry,
            EngineCtx::new(cache).with_reused(&r).with_pq_opcodes(true),
            flags,
        );
        vm.execute().unwrap();
        vm.used_script_units()
    };
    tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(used).unwrap().into();
    set_tx_storage_mass(&mut tx, &u.entry, mc);
    tx
}

fn build_adv_wots_redeem(tables: &WotsTables, checks: usize) -> (Vec<u8>, Vec<u8>) {
    let fixed_msg = [0x42u8; 32];
    let wkey = WotsKey::from_seed(tables, &[0x99; 32]);
    let (wsig, _, _) = wkey.sign(tables, &fixed_msg);
    let mut rb = ScriptBuilder::new();
    rb.add_data(&fixed_msg).unwrap().add_data(&wkey.public_key).unwrap();
    for _ in 0..(checks - 1) {
        rb.add_ops(&[codes::Op3Dup, codes::OpFalse, codes::OpWotsC, codes::OpVerify]).unwrap();
    }
    rb.add_ops(&[codes::OpFalse, codes::OpWotsC]).unwrap();
    (rb.drain(), wsig)
}

fn build_adv_sphincs_redeem<P: ParameterSet>(tag: i64, n: usize, checks: usize) -> (Vec<u8>, Vec<u8>) {
    let fixed_msg = [0x42u8; 32];
    let sk = SigningKey::<P>::slh_keygen_internal(&vec![0x11u8; n], &vec![0x22u8; n], &vec![0x33u8; n]);
    let pk = sk.as_ref().to_bytes().to_vec();
    let sig = sk.sign(&fixed_msg).to_bytes().to_vec();
    let mut rb = ScriptBuilder::new();
    rb.add_data(&fixed_msg).unwrap().add_data(&pk).unwrap();
    for _ in 0..(checks - 1) {
        rb.add_op(codes::Op3Dup).unwrap().add_i64(tag).unwrap().add_ops(&[codes::OpSphincs, codes::OpVerify]).unwrap();
    }
    rb.add_i64(tag).unwrap().add_op(codes::OpSphincs).unwrap();
    (rb.drain(), sig)
}

fn build_adv_spend_tx(
    u: &FundedUtxo,
    redeem: &[u8],
    sig: &[u8],
    recip_spk: &ScriptPublicKey,
    cache: &Cache<kaspa_txscript::SigCacheKey, bool>,
    flags: EngineFlags,
    mc: &MassCalculator,
) -> (Transaction, u64, u64, u64) {
    let push = ScriptBuilder::new().add_data(sig).unwrap().drain();
    let ss = pay_to_script_hash_signature_script_with_flags(redeem.to_vec(), push, flags).unwrap();
    let mut tx = Transaction::new(
        1,
        vec![TransactionInput {
            previous_outpoint: u.outpoint,
            signature_script: ss,
            sequence: 0,
            compute_commit: ComputeBudget(15).into(),
        }],
        vec![TransactionOutput::new(90_000_000, recip_spk.clone())],
        0,
        Default::default(),
        0,
        vec![],
    );
    let used = {
        let r = SigHashReusedValuesUnsync::new();
        let pop = PopulatedTransaction::new(&tx, vec![u.entry.clone()]);
        let mut vm = TxScriptEngine::from_transaction_input(
            &pop,
            &tx.inputs[0],
            0,
            &u.entry,
            EngineCtx::new(cache).with_reused(&r).with_pq_opcodes(true),
            flags,
        );
        vm.execute().unwrap();
        vm.used_script_units()
    };
    tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(used).unwrap().into();
    set_tx_storage_mass(&mut tx, &u.entry, mc);
    let nc = mc.calc_non_contextual_masses(&tx);
    (tx, used.0, nc.compute_mass, nc.transient_mass)
}

fn craft_block_from_template(tpl_block: Block, extra_txs: Vec<Transaction>) -> Block {
    let mut blk = tpl_block;
    let mut txs = (*blk.transactions).clone();
    txs.truncate(1); // keep coinbase only, replace with exact test payload
    txs.extend(extra_txs);
    blk.transactions = Arc::new(txs);
    Arc::make_mut(&mut blk.header).hash_merkle_root = calc_hash_merkle_root(blk.transactions.iter());
    mine_block_pow(&mut blk);
    blk
}

fn stats_ms(samples: &[f64]) -> (f64, f64, f64, f64) {
    let mut s = samples.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = s.len();
    let min = s[0];
    let max = s[n - 1];
    let p50 = s[n / 2];
    let p95 = s[((n as f64 * 0.95).ceil() as usize).saturating_sub(1).min(n - 1)];
    (min, p50, p95, max)
}

fn read_proc_metrics(pid: u32) -> (u64, f64) {
    let mut rss_kb = 0u64;
    if let Ok(st) = std::fs::read_to_string(format!("/proc/{pid}/status")) {
        for line in st.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                if let Some(val) = rest.split_whitespace().next() {
                    rss_kb = val.parse().unwrap_or(0);
                }
            }
        }
    }
    let mut cpu_ticks = 0.0f64;
    if let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        if let Some(rparen) = stat.rfind(')') {
            let fields: Vec<&str> = stat[rparen + 2..].split_whitespace().collect();
            if fields.len() > 13 {
                let utime: f64 = fields[11].parse().unwrap_or(0.0);
                let stime: f64 = fields[12].parse().unwrap_or(0.0);
                cpu_ticks = utime + stime;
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
            let (mut max_rss_kb, mut prev_ticks) = read_proc_metrics(pid);
            let mut prev_t = Instant::now();
            let mut max_cpu_pct = 0.0f64;
            while !s2.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(100));
                let (rss_kb, ticks) = read_proc_metrics(pid);
                let dt = prev_t.elapsed().as_secs_f64();
                if dt > 0.01 {
                    let cpu_pct = ((ticks - prev_ticks) / 100.0) / dt * 100.0;
                    if cpu_pct > max_cpu_pct {
                        max_cpu_pct = cpu_pct;
                    }
                }
                if rss_kb > max_rss_kb {
                    max_rss_kb = rss_kb;
                }
                prev_ticks = ticks;
                prev_t = Instant::now();
            }
            (max_rss_kb as f64 / 1024.0, max_cpu_pct)
        });
        Self { stop, handle: Some(handle) }
    }

    fn finish(mut self) -> (f64, f64) {
        self.stop.store(true, Ordering::Relaxed);
        self.handle.take().unwrap().join().unwrap()
    }
}

pub fn run_wave4() {
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
    rt.block_on(async_wave4());
}

async fn async_wave4() {
    let kaspad_pid: u32 = std::env::var("KASPAD_PID").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    println!("=== WAVE 4 (PASSES 11 & 12): LIVE ISOLATED TN14 kaspad AT-SCALE STRESS STUDY (kaspad PID={kaspad_pid}) ===");
    let url = "grpc://127.0.0.1:28110".to_string();
    let client = GrpcClient::connect(url.clone()).await.expect("connect local TN14 kaspad");
    let dag = client.get_block_dag_info().await.unwrap();
    println!("Connected to {url}: network={}, blocks={}, virtual_daa={}", dag.network, dag.block_count, dag.virtual_daa_score);

    let secp = Secp256k1::new();
    let miner_kp = Keypair::from_secret_key(&secp, &SecretKey::from_slice(&[0x42u8; 32]).unwrap());
    let miner_addr = Address::new(Prefix::Testnet, Version::PubKey, &miner_kp.x_only_public_key().0.serialize());
    let miner_spk = pay_to_address_script(&miner_addr);
    let recip_kp = Keypair::from_secret_key(&secp, &SecretKey::from_slice(&[0x77u8; 32]).unwrap());
    let recip_addr = Address::new(Prefix::Testnet, Version::PubKey, &recip_kp.x_only_public_key().0.serialize());
    let recip_spk = pay_to_address_script(&recip_addr);

    // 1. Bootstrap: mine 1,125 real kHeavyHash PoW blocks -> ~124 matured 44-tKAS coinbases
    let target_blocks = 1_125usize;
    let t_mine = Instant::now();
    for i in 1..=target_blocks {
        mine_one_block(&client, &miner_addr).await;
        if i % 250 == 0 {
            println!("  Bootstrap mined {i}/{target_blocks} blocks ({:.2} s)...", t_mine.elapsed().as_secs_f64());
        }
    }
    let dag2 = client.get_block_dag_info().await.unwrap();
    println!(
        "[PASS] Mined {target_blocks} real kHeavyHash PoW blocks in {:.2} s (virtual_daa={})",
        t_mine.elapsed().as_secs_f64(),
        dag2.virtual_daa_score
    );

    let utxo_entries = client.get_utxos_by_addresses(vec![miner_addr.clone()]).await.unwrap();
    let mut coinbases: Vec<FundedUtxo> = utxo_entries
        .into_iter()
        .filter(|e| e.utxo_entry.block_daa_score + 1000 <= dag2.virtual_daa_score && e.utxo_entry.amount >= 4_000_000_000)
        .map(|e| FundedUtxo { outpoint: e.outpoint.into(), entry: e.utxo_entry.into() })
        .collect();
    println!("  Matured coinbases available: {} (total {:.1} tKAS)", coinbases.len(), coinbases.len() as f64 * 44.0);
    assert!(coinbases.len() >= 115, "Need at least 115 matured coinbases");

    let tables = WotsTables::new(5);
    let flags = EngineFlags::default();
    let cache = Cache::new(0);
    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);

    // Prepare reusable keys & redeem scripts
    let wkey_hon = WotsKey::from_seed(&tables, &[0x11; 32]);
    let wots_hon_redeem = ScriptBuilder::new()
        .add_data(&[SIG_HASH_ALL.to_u8()]).unwrap()
        .add_op(codes::OpSigHash).unwrap()
        .add_data(&wkey_hon.public_key).unwrap()
        .add_ops(&[codes::OpFalse, codes::OpWotsC]).unwrap()
        .drain();
    let wots_hon_spk = pay_to_script_hash_script(&wots_hon_redeem);

    let (wots_adv_redeem, wots_adv_sig) = build_adv_wots_redeem(&tables, 352);
    let wots_adv_spk = pay_to_script_hash_script(&wots_adv_redeem);

    let (s192f_adv_redeem, s192f_adv_sig) = build_adv_sphincs_redeem::<Shake192f>(0x07, 24, 196);
    let s192f_adv_spk = pay_to_script_hash_script(&s192f_adv_redeem);

    let (s256f_adv_redeem, s256f_adv_sig) = build_adv_sphincs_redeem::<Shake256f>(0x0b, 32, 179);
    let s256f_adv_spk = pay_to_script_hash_script(&s256f_adv_redeem);

    let (s128f_adv_redeem, s128f_adv_sig) = build_adv_sphincs_redeem::<Shake128f>(0x03, 16, 221);
    let s128f_adv_spk = pay_to_script_hash_script(&s128f_adv_redeem);

    let (s128s_adv_redeem, s128s_adv_sig) = build_adv_sphincs_redeem::<Sha2_128s>(0x00, 16, 235);
    let s128s_adv_spk = pay_to_script_hash_script(&s128s_adv_redeem);

    // Parallelism-proof multi-tx scripts:
    // 6 txs x 32 checks = 192 Shake192f checks (T ~ 870k <= 1M, C ~ 488k <= 500k)
    let (s192f_par_redeem, s192f_par_sig) = build_adv_sphincs_redeem::<Shake192f>(0x07, 24, 19);
    let s192f_par_spk = pay_to_script_hash_script(&s192f_par_redeem);

    // 8 txs x 27 checks = 216 Shake128f checks (T ~ 555k <= 1M, C ~ 487k <= 500k)
    let (s128f_par_redeem, s128f_par_sig) = build_adv_sphincs_redeem::<Shake128f>(0x03, 16, 20);
    let s128f_par_spk = pay_to_script_hash_script(&s128f_par_redeem);

    // Honest OpSphincs keys for Pass 12 mempool drain
    let sph_128s_sk = SigningKey::<Sha2_128s>::slh_keygen_internal(&[0x11; 16], &[0x22; 16], &[0x33; 16]);
    let sph_128s_redeem = ScriptBuilder::new()
        .add_ops(&[codes::Op1, codes::OpSigHash]).unwrap()
        .add_data(&sph_128s_sk.as_ref().to_bytes()).unwrap()
        .add_ops(&[codes::OpFalse, codes::OpSphincs]).unwrap()
        .drain();
    let sph_128s_spk = pay_to_script_hash_script(&sph_128s_redeem);

    let sph_128f_sk = SigningKey::<Shake128f>::slh_keygen_internal(&[0x11; 16], &[0x22; 16], &[0x33; 16]);
    let sph_128f_redeem = ScriptBuilder::new()
        .add_ops(&[codes::Op1, codes::OpSigHash]).unwrap()
        .add_data(&sph_128f_sk.as_ref().to_bytes()).unwrap()
        .add_i64(0x03).unwrap()
        .add_op(codes::OpSphincs).unwrap()
        .drain();
    let sph_128f_spk = pay_to_script_hash_script(&sph_128f_redeem);

    // Fan out all UTXOs up front!
    println!("
--- Pre-funding UTXOs for Pass 11 & Pass 12 ---");
    let t_fan = Instant::now();
    let mut u_schnorr = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &miner_spk, 300).await;
    // Pass 11 (3*123=369) + Pass 12 burst (25*123=3075) + Pass 12 drain (400) = 3844
    let mut u_wots_hon = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &wots_hon_spk, 3844).await;
    let mut u_wots_adv = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &wots_adv_spk, 28).await;
    let mut u_s192f_adv = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &s192f_adv_spk, 28).await;
    let mut u_s256f_adv = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &s256f_adv_spk, 3).await;
    let mut u_s128f_adv = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &s128f_adv_spk, 3).await;
    let mut u_s128s_adv = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &s128s_adv_spk, 3).await;
    let mut u_s192f_par = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &s192f_par_spk, 18).await;
    let mut u_s128f_par = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &s128f_par_spk, 24).await;
    let mut u_sph_128s_hon = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &sph_128s_spk, 80).await;
    let mut u_sph_128f_hon = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &sph_128f_spk, 40).await;
    println!("  Pre-funded all UTXOs in {:.2} s (remaining coinbases={})", t_fan.elapsed().as_secs_f64(), coinbases.len());

    // =========================================================================
    // PASS 11: LIVE kaspad SINGLE-BLOCK ADVERSARIAL MATRIX & PARALLELISM PROOF
    // =========================================================================
    println!("
=== PASS 11: LIVE TN14 kaspad SINGLE-BLOCK ADVERSARIAL MATRIX & CORE-SCALING PROOF ===");
    let mut p11_csv = File::create("/workspace/ots-study/logs/pass11-tn14-adv-matrix.csv").unwrap();
    writeln!(p11_csv, "regime,txs,total_checks,block_C,block_T,trials,min_ms,p50_ms,max_ms,budget_100ms_ratio,status").unwrap();

    let mut run_regime = |name: &str, txs_per_blk: usize, total_chk: usize, blk_c: u64, blk_t: u64, samples: &[f64]| {
        let (min, p50, _p95, max) = stats_ms(samples);
        let ratio = p50 / 100.0;
        let status = if p50 <= 100.0 { "SAFE" } else { "EXCEED" };
        println!(
            "  {:<36} | txs={:>3} chk={:>3} C={:>6} T={:>7} | n={} min={:>6.2}ms p50={:>6.2}ms max={:>6.2}ms ({:>4.2}x) {}",
            name, txs_per_blk, total_chk, blk_c, blk_t, samples.len(), min, p50, max, ratio, status
        );
        writeln!(
            p11_csv,
            "{},{},{},{},{},{},{:.2},{:.2},{:.2},{:.2},{}",
            name, txs_per_blk, total_chk, blk_c, blk_t, samples.len(), min, p50, max, ratio, status
        )
        .unwrap();
    };

    // 1. Control: Empty coinbase-only block (5 trials)
    let mut empty_ms = Vec::new();
    for _ in 0..5 {
        let (_, _, dt) = mine_one_block(&client, &miner_addr).await;
        empty_ms.push(dt);
    }
    run_regime("Control_Empty_Coinbase", 0, 0, 0, 0, &empty_ms);

    // 2. Control: Standard Schnorr block (100 txs, 3 trials)
    let mut schnorr_ms = Vec::new();
    let mut schnorr_c = 0u64;
    let mut schnorr_t = 0u64;
    for _ in 0..3 {
        let tpl: Block = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap().block.try_into().unwrap();
        let mut txs = Vec::with_capacity(100);
        schnorr_c = 0;
        schnorr_t = 0;
        for _ in 0..100 {
            let u = u_schnorr.pop().unwrap();
            let mut tx = Transaction::new(
                1,
                vec![TransactionInput { previous_outpoint: u.outpoint, signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(10).into() }],
                vec![TransactionOutput::new(99_000_000, recip_spk.clone())],
                0, Default::default(), 0, vec![],
            );
            sign_schnorr_input(&mut tx, &[u.entry.clone()], 0, &miner_kp);
            set_tx_storage_mass(&mut tx, &u.entry, &mc);
            let nc = mc.calc_non_contextual_masses(&tx);
            schnorr_c += nc.compute_mass;
            schnorr_t += nc.transient_mass;
            txs.push(tx);
        }
        let blk = craft_block_from_template(tpl, txs);
        let t0 = Instant::now();
        let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
        let dt = t0.elapsed().as_secs_f64() * 1e3;
        assert!(sub.report.is_success(), "Schnorr block rejected: {:?}", sub.report);
        schnorr_ms.push(dt);
    }
    run_regime("Control_Schnorr_100tx", 100, 100, schnorr_c, schnorr_t, &schnorr_ms);

    // 3. Honest full-capacity OpWotsC (123 txs, 3 trials)
    let mut wots_hon_ms = Vec::new();
    let mut wh_c = 0u64;
    let mut wh_t = 0u64;
    for _ in 0..3 {
        let tpl: Block = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap().block.try_into().unwrap();
        let mut txs = Vec::with_capacity(123);
        wh_c = 0;
        wh_t = 0;
        for _ in 0..123 {
            let u = u_wots_hon.pop().unwrap();
            let tx = build_wots_honest_tx(&u, &wkey_hon, &tables, &wots_hon_redeem, &recip_spk, &miner_spk, &cache, flags, &mc);
            let nc = mc.calc_non_contextual_masses(&tx);
            wh_c += nc.compute_mass;
            wh_t += nc.transient_mass;
            txs.push(tx);
        }
        let blk = craft_block_from_template(tpl, txs);
        let t0 = Instant::now();
        let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
        let dt = t0.elapsed().as_secs_f64() * 1e3;
        assert!(sub.report.is_success(), "Honest OpWotsC block rejected: {:?}", sub.report);
        wots_hon_ms.push(dt);
    }
    run_regime("Honest_OpWotsC_123tx", 123, 123, wh_c, wh_t, &wots_hon_ms);

    // Helper for 1-tx adversarial regimes (3 trials)
    async fn run_1tx_adv(
        client: &GrpcClient,
        miner_addr: &Address,
        utxos: &mut Vec<FundedUtxo>,
        redeem: &[u8],
        sig: &[u8],
        recip_spk: &ScriptPublicKey,
        cache: &Cache<kaspa_txscript::SigCacheKey, bool>,
        flags: EngineFlags,
        mc: &MassCalculator,
    ) -> (Vec<f64>, u64, u64) {
        let mut ms = Vec::new();
        let mut last_c = 0u64;
        let mut last_t = 0u64;
        for _ in 0..3 {
            let u = utxos.pop().unwrap();
            let (tx, _u, c, t) = build_adv_spend_tx(&u, redeem, sig, recip_spk, cache, flags, mc);
            last_c = c;
            last_t = t;
            let tpl: Block = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap().block.try_into().unwrap();
            let blk = craft_block_from_template(tpl, vec![tx]);
            let t0 = Instant::now();
            let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
            let dt = t0.elapsed().as_secs_f64() * 1e3;
            assert!(sub.report.is_success(), "Adversarial block rejected: {:?}", sub.report);
            ms.push(dt);
        }
        (ms, last_c, last_t)
    }

    let (m_wa, c_wa, t_wa) = run_1tx_adv(&client, &miner_addr, &mut u_wots_adv, &wots_adv_redeem, &wots_adv_sig, &recip_spk, &cache, flags, &mc).await;
    run_regime("Adv_1in_OpWotsC_352chk", 1, 352, c_wa, t_wa, &m_wa);

    let (m_128s, c_128s, t_128s) = run_1tx_adv(&client, &miner_addr, &mut u_s128s_adv, &s128s_adv_redeem, &s128s_adv_sig, &recip_spk, &cache, flags, &mc).await;
    run_regime("Adv_1in_OpSphincs_Sha2_128s_235chk", 1, 235, c_128s, t_128s, &m_128s);

    let (m_128f, c_128f, t_128f) = run_1tx_adv(&client, &miner_addr, &mut u_s128f_adv, &s128f_adv_redeem, &s128f_adv_sig, &recip_spk, &cache, flags, &mc).await;
    run_regime("Adv_1in_OpSphincs_Shake128f_221chk", 1, 221, c_128f, t_128f, &m_128f);

    let (m_256f, c_256f, t_256f) = run_1tx_adv(&client, &miner_addr, &mut u_s256f_adv, &s256f_adv_redeem, &s256f_adv_sig, &recip_spk, &cache, flags, &mc).await;
    run_regime("Adv_1in_OpSphincs_Shake256f_179chk", 1, 179, c_256f, t_256f, &m_256f);

    let (m_192f, c_192f, t_192f) = run_1tx_adv(&client, &miner_addr, &mut u_s192f_adv, &s192f_adv_redeem, &s192f_adv_sig, &recip_spk, &cache, flags, &mc).await;
    run_regime("Adv_1in_OpSphincs_Shake192f_196chk", 1, 196, c_192f, t_192f, &m_192f);

    // Parallelism proof: multi-tx Shake192f (6 txs x 32 checks = 192 checks) & Shake128f (8 txs x 27 checks = 216 checks)
    let mut par192_ms = Vec::new();
    let mut p192_c = 0u64;
    let mut p192_t = 0u64;
    for _ in 0..3 {
        let mut txs = Vec::with_capacity(6);
        p192_c = 0;
        p192_t = 0;
        for _ in 0..6 {
            let u = u_s192f_par.pop().unwrap();
            let (tx, _, c, t) = build_adv_spend_tx(&u, &s192f_par_redeem, &s192f_par_sig, &recip_spk, &cache, flags, &mc);
            p192_c += c;
            p192_t += t;
            txs.push(tx);
        }
        let tpl: Block = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap().block.try_into().unwrap();
        let blk = craft_block_from_template(tpl, txs);
        let t0 = Instant::now();
        let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
        let dt = t0.elapsed().as_secs_f64() * 1e3;
        assert!(sub.report.is_success(), "6-tx Shake192f block rejected: {:?}", sub.report);
        par192_ms.push(dt);
    }
    run_regime("Par_6tx_OpSphincs_Shake192f_114chk", 6, 114, p192_c, p192_t, &par192_ms);

    let mut par128_ms = Vec::new();
    let mut p128_c = 0u64;
    let mut p128_t = 0u64;
    for _ in 0..3 {
        let mut txs = Vec::with_capacity(8);
        p128_c = 0;
        p128_t = 0;
        for _ in 0..8 {
            let u = u_s128f_par.pop().unwrap();
            let (tx, _, c, t) = build_adv_spend_tx(&u, &s128f_par_redeem, &s128f_par_sig, &recip_spk, &cache, flags, &mc);
            p128_c += c;
            p128_t += t;
            txs.push(tx);
        }
        let tpl: Block = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap().block.try_into().unwrap();
        let blk = craft_block_from_template(tpl, txs);
        let t0 = Instant::now();
        let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
        let dt = t0.elapsed().as_secs_f64() * 1e3;
        assert!(sub.report.is_success(), "8-tx Shake128f block rejected: {:?}", sub.report);
        par128_ms.push(dt);
    }
    run_regime("Par_8tx_OpSphincs_Shake128f_160chk", 8, 160, p128_c, p128_t, &par128_ms);

    let p50_192_1in = stats_ms(&m_192f).1;
    let p50_192_6tx = stats_ms(&par192_ms).1;
    let p50_128_1in = stats_ms(&m_128f).1;
    let p50_128_8tx = stats_ms(&par128_ms).1;
    println!(
        "  [PARALLELISM PROOF] Shake192f: 1-in/196chk ({:.2} ms, {:.2} ms/chk) vs 6-tx/114chk ({:.2} ms, {:.2} ms/chk) => {:.2}x raw / {:.2}x per-check core scaling",
        p50_192_1in, p50_192_1in / 196.0, p50_192_6tx, p50_192_6tx / 114.0, p50_192_1in / p50_192_6tx, (p50_192_1in / 196.0) / (p50_192_6tx / 114.0)
    );
    println!(
        "  [PARALLELISM PROOF] Shake128f: 1-in/221chk ({:.2} ms, {:.2} ms/chk) vs 8-tx/160chk ({:.2} ms, {:.2} ms/chk) => {:.2}x raw / {:.2}x per-check core scaling",
        p50_128_1in, p50_128_1in / 221.0, p50_128_8tx, p50_128_8tx / 160.0, p50_128_1in / p50_128_8tx, (p50_128_1in / 221.0) / (p50_128_8tx / 160.0)
    );

    // =========================================================================
    // PASS 12: SUSTAINED 25-BLOCK 10-BPS BURSTS & MEMPOOL-TO-TEMPLATE PQ DRAIN
    // =========================================================================
    println!("
=== PASS 12 PART A: SUSTAINED 25-BLOCK BACK-TO-BACK BURSTS ON LIVE TN14 kaspad ===");
    let mut p12_csv = File::create("/workspace/ots-study/logs/pass12-tn14-burst.csv").unwrap();
    writeln!(p12_csv, "burst,blocks,total_s,eff_bps,min_ms,p50_ms,p95_ms,max_ms,lag_25blk_s,extrap_100blk_lag_s,peak_rss_mb,peak_cpu_pct,daa_delta").unwrap();

    // Helper: 25-block sequential chain burst on live TN14 kaspad (mergeset=1 per block, exact 10-BPS chain topology)
    async fn run_25blk_burst(
        name: &str,
        client: &GrpcClient,
        miner_addr: &Address,
        payloads: Vec<Vec<Transaction>>,
        kaspad_pid: u32,
        csv: &mut File,
    ) {
        let n = payloads.len();
        let daa_before = client.get_block_dag_info().await.unwrap().virtual_daa_score;
        let sampler = if kaspad_pid > 0 { Some(ProcSampler::start(kaspad_pid)) } else { None };
        let mut per_blk = Vec::with_capacity(n);
        let mut consensus_total_s = 0.0f64;
        for (i, txs) in payloads.into_iter().enumerate() {
            let extra = format!("w4-{name}-{i}").into_bytes();
            let tpl: Block = client.get_block_template(miner_addr.clone(), extra).await.unwrap().block.try_into().unwrap();
            let blk = craft_block_from_template(tpl, txs);
            let t0 = Instant::now();
            let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
            let dt_s = t0.elapsed().as_secs_f64();
            assert!(sub.report.is_success(), "Burst {name} block {i} rejected: {:?}", sub.report);
            consensus_total_s += dt_s;
            per_blk.push(dt_s * 1e3);
        }
        let (peak_rss_mb, peak_cpu_pct) = sampler.map(|s| s.finish()).unwrap_or((0.0, 0.0));
        let daa_after = client.get_block_dag_info().await.unwrap().virtual_daa_score;
        let daa_delta = daa_after.saturating_sub(daa_before);
        let eff_bps = n as f64 / consensus_total_s;
        let (min, p50, p95, max) = stats_ms(&per_blk);
        let target_s = n as f64 * 0.1;
        let lag_s = (consensus_total_s - target_s).max(0.0);
        let extrap_100 = lag_s * (100.0 / n as f64);
        println!(
            "  {:<28} | N={} val={:>6.2}s eff={:>5.2} BPS | min={:>6.2} p50={:>6.2} p95={:>6.2} max={:>6.2}ms | lag25=+{:>5.2}s (100blk=+{:>5.2}s) | RSS={:>5.1}MB CPU={:>5.1}% DAA=+{}",
            name, n, consensus_total_s, eff_bps, min, p50, p95, max, lag_s, extrap_100, peak_rss_mb, peak_cpu_pct, daa_delta
        );
        writeln!(
            csv,
            "{},{},{:.3},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.1},{:.1},{}",
            name, n, consensus_total_s, eff_bps, min, p50, p95, max, lag_s, extrap_100, peak_rss_mb, peak_cpu_pct, daa_delta
        )
        .unwrap();
    }

    // Burst 1: 25 x Adversarial OpSphincs Shake192f (1-input, 196 checks)
    let mut b_s192f = Vec::with_capacity(25);
    for _ in 0..25 {
        let u = u_s192f_adv.pop().unwrap();
        let (tx, _, _, _) = build_adv_spend_tx(&u, &s192f_adv_redeem, &s192f_adv_sig, &recip_spk, &cache, flags, &mc);
        b_s192f.push(vec![tx]);
    }
    run_25blk_burst("Burst_Adv_Shake192f_1in", &client, &miner_addr, b_s192f, kaspad_pid, &mut p12_csv).await;

    // Burst 2: 25 x Adversarial OpWotsC (1-input, 352 checks)
    let mut b_wots_adv = Vec::with_capacity(25);
    for _ in 0..25 {
        let u = u_wots_adv.pop().unwrap();
        let (tx, _, _, _) = build_adv_spend_tx(&u, &wots_adv_redeem, &wots_adv_sig, &recip_spk, &cache, flags, &mc);
        b_wots_adv.push(vec![tx]);
    }
    run_25blk_burst("Burst_Adv_OpWotsC_1in", &client, &miner_addr, b_wots_adv, kaspad_pid, &mut p12_csv).await;

    // Burst 3: 25 x Honest full-capacity OpWotsC (123 txs/block = 3,075 txs!)
    let mut b_wots_hon = Vec::with_capacity(25);
    for _ in 0..25 {
        let mut txs = Vec::with_capacity(123);
        for _ in 0..123 {
            let u = u_wots_hon.pop().unwrap();
            txs.push(build_wots_honest_tx(&u, &wkey_hon, &tables, &wots_hon_redeem, &recip_spk, &miner_spk, &cache, flags, &mc));
        }
        b_wots_hon.push(txs);
    }
    run_25blk_burst("Burst_Honest_OpWotsC_123tx", &client, &miner_addr, b_wots_hon, kaspad_pid, &mut p12_csv).await;

    // =========================================================================
    // PASS 12 PART B: LIVE MEMPOOL FLOOD + get_block_template PQ DRAIN
    // =========================================================================
    println!("
=== PASS 12 PART B: LIVE MEMPOOL FLOOD & get_block_template PQ DRAIN ===");
    let mut p12_drain_csv = File::create("/workspace/ots-study/logs/pass12-tn14-drain.csv").unwrap();
    writeln!(p12_drain_csv, "batch,tx_count,admit_ms,admit_tps,drain_blocks,txs_per_block,gbt_p50_ms,gbt_max_ms,drain_total_ms").unwrap();

    async fn run_mempool_drain(
        name: &str,
        client: &GrpcClient,
        miner_addr: &Address,
        txs: Vec<Transaction>,
        csv: &mut File,
    ) {
        let n = txs.len();
        let t_adm = Instant::now();
        for tx in &txs {
            client.submit_transaction(RpcTransaction::from(tx), false).await.expect("mempool admit tx");
        }
        let admit_ms = t_adm.elapsed().as_secs_f64() * 1e3;
        let admit_tps = n as f64 / (admit_ms / 1e3);

        let mut drained = 0usize;
        let mut blocks = 0usize;
        let mut per_blk_txs = Vec::new();
        let mut gbt_ms = Vec::new();
        let t_drain = Instant::now();
        while drained < n && blocks < 20 {
            let tg = Instant::now();
            let resp = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap();
            gbt_ms.push(tg.elapsed().as_secs_f64() * 1e3);
            let mut blk: Block = resp.block.try_into().unwrap();
            let non_cb = blk.transactions.len().saturating_sub(1);
            mine_block_pow(&mut blk);
            let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
            assert!(sub.report.is_success());
            blocks += 1;
            drained += non_cb;
            per_blk_txs.push(non_cb.to_string());
            if non_cb == 0 {
                break;
            }
        }
        let drain_total_ms = t_drain.elapsed().as_secs_f64() * 1e3;
        let (_, gbt_p50, _, gbt_max) = stats_ms(&gbt_ms);
        let packed_str = per_blk_txs.join("+");
        println!(
            "  {:<26} | n={:>3} admit={:>7.1}ms ({:>6.1} tx/s) | drain={} blks [{}] ({:.1}ms) | GBT p50={:.2}ms max={:.2}ms",
            name, n, admit_ms, admit_tps, blocks, packed_str, drain_total_ms, gbt_p50, gbt_max
        );
        writeln!(
            csv,
            "{},{},{:.1},{:.1},{},{},{:.2},{:.2},{:.1}",
            name, n, admit_ms, admit_tps, blocks, packed_str, gbt_p50, gbt_max, drain_total_ms
        )
        .unwrap();
    }

    // Drain 1: 400 honest OpWotsC P2SH txs
    let mut drain_wots = Vec::with_capacity(400);
    for _ in 0..400 {
        let u = u_wots_hon.pop().unwrap();
        drain_wots.push(build_wots_honest_tx(&u, &wkey_hon, &tables, &wots_hon_redeem, &recip_spk, &miner_spk, &cache, flags, &mc));
    }
    run_mempool_drain("Drain_Honest_OpWotsC_400", &client, &miner_addr, drain_wots, &mut p12_drain_csv).await;

    // Drain 2: 80 honest OpSphincs Sha2_128s P2SH txs
    let mut drain_s128s = Vec::with_capacity(80);
    for _ in 0..80 {
        let u = u_sph_128s_hon.pop().unwrap();
        drain_s128s.push(build_sphincs_honest_tx(&u, &sph_128s_sk, &sph_128s_redeem, &recip_spk, &miner_spk, &cache, flags, &mc));
    }
    run_mempool_drain("Drain_Honest_Sha2_128s_80", &client, &miner_addr, drain_s128s, &mut p12_drain_csv).await;

    // Drain 3: 40 honest OpSphincs Shake128f P2SH txs
    let mut drain_s128f = Vec::with_capacity(40);
    for _ in 0..40 {
        let u = u_sph_128f_hon.pop().unwrap();
        drain_s128f.push(build_sphincs_honest_tx(&u, &sph_128f_sk, &sph_128f_redeem, &recip_spk, &miner_spk, &cache, flags, &mc));
    }
    run_mempool_drain("Drain_Honest_Shake128f_40", &client, &miner_addr, drain_s128f, &mut p12_drain_csv).await;

    let final_dag = client.get_block_dag_info().await.unwrap();
    println!("
=== WAVE 4 COMPLETE (final virtual_daa={}) ===", final_dag.virtual_daa_score);
}

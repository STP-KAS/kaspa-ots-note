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
use slh_dsa::{
    ParameterSet, Sha2_128f, Sha2_128s, Sha2_192f, Sha2_192s, Sha2_256f, Sha2_256s, Shake128f, Shake128s, Shake192f,
    Shake192s, Shake256f, Shake256s, SigningKey, signature::Signer,
};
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
    tx.set_mass(cm.storage_mass);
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
    while remaining > 0 {
        let cb = coinbases.pop().expect("out of coinbases");
        let n_out = remaining.min(40);
        let amt_each = 100_000_000u64;
        let fee = 10_000_000u64;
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
        let txid = client.submit_transaction(RpcTransaction::from(&tx), false).await.expect("submit fanout");
        for idx in 0..n_out {
            out.push(FundedUtxo {
                outpoint: TransactionOutpoint::new(txid, idx as u32),
                entry: UtxoEntry::new(amt_each, target_spk.clone(), 0, false, None),
            });
        }
        remaining -= n_out;
        mine_one_block(client, miner_addr).await;
    }
    loop {
        let (_, cnt, _) = mine_one_block(client, miner_addr).await;
        if cnt <= 1 {
            break;
        }
    }
    out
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

fn build_patched_adv_tx(
    u: &FundedUtxo,
    redeem: &[u8],
    sig: &[u8],
    checks: usize,
    patched_units_per_chk: u64,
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
    let base_used = {
        let r = SigHashReusedValuesUnsync::new();
        let pop = PopulatedTransaction::new(&tx, vec![u.entry.clone()]);
        let mut vm = TxScriptEngine::from_transaction_input(
            &pop, &tx.inputs[0], 0, &u.entry, EngineCtx::new(cache).with_reused(&r).with_pq_opcodes(true), flags,
        );
        vm.execute().unwrap();
        vm.used_script_units().0
    };
    // Adjust from stock 200_000 units/check to patched_units_per_chk
    let patched_used = base_used - (checks as u64) * 200_000 + (checks as u64) * patched_units_per_chk;
    tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(ScriptUnits(patched_used)).unwrap_or(ComputeBudget(u16::MAX)).into();
    set_tx_storage_mass(&mut tx, &u.entry, mc);
    let nc = mc.calc_non_contextual_masses(&tx);
    (tx, patched_used, nc.compute_mass, nc.transient_mass)
}

fn find_max_checks<P: ParameterSet>(
    tag: i64,
    n: usize,
    patched_units: u64,
    recip_spk: &ScriptPublicKey,
    cache: &Cache<kaspa_txscript::SigCacheKey, bool>,
    flags: EngineFlags,
    mc: &MassCalculator,
) -> (usize, Vec<u8>, Vec<u8>) {
    let mut best = 1usize;
    let mut best_r = vec![];
    let mut best_s = vec![];
    let dummy_op = TransactionOutpoint::new(kaspa_consensus_core::tx::TransactionId::from_bytes([1u8; 32]), 0);
    let upper = (500_000u64 / (patched_units / 100)).min(250) as usize;
    for chk in 1..=upper {
        let (r, s) = build_adv_sphincs_redeem::<P>(tag, n, chk);
        let spk = pay_to_script_hash_script(&r);
        let fu = FundedUtxo { outpoint: dummy_op, entry: UtxoEntry::new(100_000_000, spk, 0, false, None) };
        let (_, _, c, t) = build_patched_adv_tx(&fu, &r, &s, chk, patched_units, recip_spk, cache, flags, mc);
        if c <= 499_000 && t <= 999_000 {
            best = chk;
            best_r = r;
            best_s = s;
        } else {
            break;
        }
    }
    (best, best_r, best_s)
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

fn stats_ms(samples: &[f64]) -> (f64, f64, f64, f64) {
    let mut s = samples.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = s.len();
    let p95 = s[((n as f64 * 0.95).ceil() as usize).saturating_sub(1).min(n - 1)];
    (s[0], s[n / 2], p95, s[n - 1])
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

fn build_honest_sphincs_tx<P: ParameterSet>(
    u: &FundedUtxo,
    sk: &SigningKey<P>,
    redeem: &[u8],
    patched_units: u64,
    recip_spk: &ScriptPublicKey,
    cache: &Cache<kaspa_txscript::SigCacheKey, bool>,
    flags: EngineFlags,
    mc: &MassCalculator,
) -> (Transaction, u64, u64) {
    let mut tx = Transaction::new(
        1,
        vec![TransactionInput {
            previous_outpoint: u.outpoint,
            signature_script: vec![],
            sequence: 0,
            compute_commit: ComputeBudget(15).into(),
        }],
        vec![TransactionOutput::new(80_000_000, recip_spk.clone())], // 0.20 tKAS fee covers >115k compute mass at 100 sompi/mass
        0, Default::default(), 0, vec![],
    );
    let r = SigHashReusedValuesUnsync::new();
    let sh = calc_schnorr_signature_hash(&PopulatedTransaction::new(&tx, vec![u.entry.clone()]), 0, SIG_HASH_ALL, &r);
    let sig = sk.sign(&sh.as_bytes()).to_bytes();
    let push = ScriptBuilder::new().add_data(&sig).unwrap().drain();
    tx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(redeem.to_vec(), push, flags).unwrap();
    let base_used = {
        let pop = PopulatedTransaction::new(&tx, vec![u.entry.clone()]);
        let mut vm = TxScriptEngine::from_transaction_input(
            &pop, &tx.inputs[0], 0, &u.entry, EngineCtx::new(cache).with_reused(&r).with_pq_opcodes(true), flags,
        );
        vm.execute().unwrap();
        vm.used_script_units().0
    };
    let patched_used = base_used - 200_000 + patched_units;
    tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(ScriptUnits(patched_used)).unwrap().into();
    set_tx_storage_mass(&mut tx, &u.entry, mc);
    let nc = mc.calc_non_contextual_masses(&tx);
    (tx, nc.compute_mass, nc.transient_mass)
}

fn calc_honest_tradeoff<P: ParameterSet>(
    tag: i64, name: &str, n: usize, patched_units: u64,
    recip_spk: &ScriptPublicKey, cache: &Cache<kaspa_txscript::SigCacheKey, bool>, flags: EngineFlags, mc: &MassCalculator,
) -> (usize, u64, u64, u64, u64, u64) {
    let sk = SigningKey::<P>::slh_keygen_internal(&vec![0x11; n], &vec![0x22; n], &vec![0x33; n]);
    let redeem = ScriptBuilder::new()
        .add_ops(&[codes::Op1, codes::OpSigHash]).unwrap()
        .add_data(&sk.as_ref().to_bytes()).unwrap()
        .add_i64(tag).unwrap()
        .add_op(codes::OpSphincs).unwrap()
        .drain();
    let spk = pay_to_script_hash_script(&redeem);
    let dummy = FundedUtxo {
        outpoint: TransactionOutpoint::new(kaspa_consensus_core::tx::TransactionId::from_bytes([7u8; 32]), 0),
        entry: UtxoEntry::new(100_000_000, spk, 0, false, None),
    };
    let (tx_old, c_old, t) = build_honest_sphincs_tx(&dummy, &sk, &redeem, 200_000, recip_spk, cache, flags, mc);
    let (_tx_new, c_new, _) = build_honest_sphincs_tx(&dummy, &sk, &redeem, patched_units, recip_spk, cache, flags, mc);
    let sig_len = tx_old.inputs[0].signature_script.len();
    let txs_old = (500_000 / c_old).min(1_000_000 / t);
    let txs_new = (500_000 / c_new).min(1_000_000 / t);
    println!(
        "  0x{:02x} {:<10} | sig_ss={:>5}B | old_C={:>6} ({:>2} tx/blk) -> new_C={:>6} ({:>2} tx/blk) | T={:>6} | delta={}",
        tag, name, sig_len, c_old, txs_old, c_new, txs_new, t, (txs_new as i64) - (txs_old as i64)
    );
    (sig_len, c_old, c_new, t, txs_old, txs_new)
}

pub fn run_pass13() {
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
    rt.block_on(async_pass13());
}

async fn async_pass13() {
    let kaspad_pid: u32 = std::env::var("KASPAD_PID").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    println!("=== PASS 13: PATCHED PER-PARAMETER-SET OpSphincs (0xdb) REPRICING PROOF-OF-FIX (PID={kaspad_pid}) ===");
    let client = GrpcClient::connect("grpc://127.0.0.1:28110".to_string()).await.expect("connect patched TN14 kaspad");
    let dag = client.get_block_dag_info().await.unwrap();
    println!("Connected to patched TN14 kaspad: network={}, virtual_daa={}", dag.network, dag.virtual_daa_score);

    let secp = Secp256k1::new();
    let miner_kp = Keypair::from_secret_key(&secp, &SecretKey::from_slice(&[0x42u8; 32]).unwrap());
    let miner_addr = Address::new(Prefix::Testnet, Version::PubKey, &miner_kp.x_only_public_key().0.serialize());
    let recip_kp = Keypair::from_secret_key(&secp, &SecretKey::from_slice(&[0x77u8; 32]).unwrap());
    let recip_addr = Address::new(Prefix::Testnet, Version::PubKey, &recip_kp.x_only_public_key().0.serialize());
    let recip_spk = pay_to_address_script(&recip_addr);

    // Bootstrap 1,030 blocks -> ~29 matured coinbases
    let t_b = Instant::now();
    for i in 1..=1030 {
        mine_one_block(&client, &miner_addr).await;
        if i % 250 == 0 {
            println!("  Bootstrap mined {i}/1030 blocks ({:.2} s)...", t_b.elapsed().as_secs_f64());
        }
    }
    let dag2 = client.get_block_dag_info().await.unwrap();
    println!("[PASS] Mined 1030 real PoW blocks in {:.2} s (virtual_daa={})", t_b.elapsed().as_secs_f64(), dag2.virtual_daa_score);

    let mut coinbases: Vec<FundedUtxo> = client
        .get_utxos_by_addresses(vec![miner_addr.clone()]).await.unwrap()
        .into_iter()
        .filter(|e| e.utxo_entry.block_daa_score + 1000 <= dag2.virtual_daa_score && e.utxo_entry.amount >= 4_000_000_000)
        .map(|e| FundedUtxo { outpoint: e.outpoint.into(), entry: e.utxo_entry.into() })
        .collect();
    println!("  Matured coinbases: {}", coinbases.len());

    let flags = EngineFlags::default();
    let cache = Cache::new(0);
    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);

    // Compute exact new consensus-max check counts under patched pricing
    let (n_128s, r_128s, s_128s) = find_max_checks::<Sha2_128s>(0x00, 16, 420_000, &recip_spk, &cache, flags, &mc);
    let (n_128f, r_128f, s_128f) = find_max_checks::<Shake128f>(0x03, 16, 4_080_000, &recip_spk, &cache, flags, &mc);
    let (n_256f, r_256f, s_256f) = find_max_checks::<Shake256f>(0x0b, 32, 6_240_000, &recip_spk, &cache, flags, &mc);
    let (n_192f, r_192f, s_192f) = find_max_checks::<Shake192f>(0x07, 24, 6_120_000, &recip_spk, &cache, flags, &mc);
    let (r_192f_old, s_192f_old) = build_adv_sphincs_redeem::<Shake192f>(0x07, 24, 196);

    println!("  Patched max 1-input checks: Sha2_128s={n_128s}, Shake128f={n_128f}, Shake256f={n_256f}, Shake192f={n_192f}");

    // Fund UTXOs
    let mut u_old192 = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &pay_to_script_hash_script(&r_192f_old), 1).await;
    let mut u_128s = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &pay_to_script_hash_script(&r_128s), 3).await;
    let mut u_128f = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &pay_to_script_hash_script(&r_128f), 3).await;
    let mut u_256f = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &pay_to_script_hash_script(&r_256f), 3).await;
    let mut u_192f = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &pay_to_script_hash_script(&r_192f), 28).await;

    // --- TEST 13A: Old 196-check Shake192f MUST be rejected; new consensus-max blocks MUST be SAFE ---
    println!("
--- Test 13A: Patched Live TN14 kaspad Adversarial Single-Block Proof-of-Fix ---");
    let uo = u_old192.pop().unwrap();
    let (tx_old192, _, c_old192, _) = build_patched_adv_tx(&uo, &r_192f_old, &s_192f_old, 196, 6_120_000, &recip_spk, &cache, flags, &mc);
    let tpl_old: Block = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap().block.try_into().unwrap();
    let blk_old = craft_block(tpl_old, vec![tx_old192]);
    let sub_old = client.submit_block(RpcRawBlock::from(&blk_old), false).await.unwrap();
    println!("  [PASS] Old 196-check Shake192f block (new C={c_old192} > 500,000) REJECTED by patched consensus: {:?}", sub_old.report);
    assert!(!sub_old.report.is_success(), "Old 196-check Shake192f MUST be rejected by patched consensus!");

    let mut p13_csv = File::create("/workspace/ots-study/logs/pass13-reprice-live.csv").unwrap();
    writeln!(p13_csv, "regime,checks,units_per_chk,block_C,block_T,min_ms,p50_ms,max_ms,unpatched_p50_ms,speedup_x,status").unwrap();

    async fn bench_patched_adv(
        name: &str, checks: usize, units: u64, unpatched_ms: f64,
        client: &GrpcClient, miner_addr: &Address, utxos: &mut Vec<FundedUtxo>,
        redeem: &[u8], sig: &[u8], recip_spk: &ScriptPublicKey,
        cache: &Cache<kaspa_txscript::SigCacheKey, bool>, flags: EngineFlags, mc: &MassCalculator, csv: &mut File,
    ) {
        let mut ms = Vec::new();
        let mut last_c = 0u64;
        let mut last_t = 0u64;
        for _ in 0..3 {
            let u = utxos.pop().unwrap();
            let (tx, _, c, t) = build_patched_adv_tx(&u, redeem, sig, checks, units, recip_spk, cache, flags, mc);
            last_c = c; last_t = t;
            let tpl: Block = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap().block.try_into().unwrap();
            let blk = craft_block(tpl, vec![tx]);
            let t0 = Instant::now();
            let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
            let dt = t0.elapsed().as_secs_f64() * 1e3;
            assert!(sub.report.is_success(), "Patched {name} rejected: {:?}", sub.report);
            ms.push(dt);
        }
        let (min, p50, _, max) = stats_ms(&ms);
        let sp = unpatched_ms / p50;
        let st = if p50 <= 100.0 { "SAFE" } else { "EXCEED" };
        println!(
            "  {:<32} | chk={:>3} units={:>7} C={:>6} T={:>6} | min={:>5.2} p50={:>5.2} max={:>5.2}ms (was {:>6.2}ms -> {:>5.1}x safer) {}",
            name, checks, units, last_c, last_t, min, p50, max, unpatched_ms, sp, st
        );
        writeln!(csv, "{},{},{},{},{},{:.2},{:.2},{:.2},{:.2},{:.2},{}", name, checks, units, last_c, last_t, min, p50, max, unpatched_ms, sp, st).unwrap();
    }

    bench_patched_adv("Patched_Sha2_128s", n_128s, 420_000, 55.87, &client, &miner_addr, &mut u_128s, &r_128s, &s_128s, &recip_spk, &cache, flags, &mc, &mut p13_csv).await;
    bench_patched_adv("Patched_Shake128f", n_128f, 4_080_000, 582.22, &client, &miner_addr, &mut u_128f, &r_128f, &s_128f, &recip_spk, &cache, flags, &mc, &mut p13_csv).await;
    bench_patched_adv("Patched_Shake256f", n_256f, 6_240_000, 705.23, &client, &miner_addr, &mut u_256f, &r_256f, &s_256f, &recip_spk, &cache, flags, &mc, &mut p13_csv).await;
    bench_patched_adv("Patched_Shake192f", n_192f, 6_120_000, 750.00, &client, &miner_addr, &mut u_192f, &r_192f, &s_192f, &recip_spk, &cache, flags, &mc, &mut p13_csv).await;

    // --- TEST 13B: Sustained 25-block consecutive burst of patched consensus-max Shake192f ---
    println!("
--- Test 13B: Sustained 25-Block Adversarial Shake192f Burst on Patched TN14 kaspad ---");
    let daa_before = client.get_block_dag_info().await.unwrap().virtual_daa_score;
    let sampler = if kaspad_pid > 0 { Some(ProcSampler::start(kaspad_pid)) } else { None };
    let mut b_ms = Vec::with_capacity(25);
    let mut total_s = 0.0f64;
    for i in 0..25 {
        let u = u_192f.pop().unwrap();
        let (tx, _, _, _) = build_patched_adv_tx(&u, &r_192f, &s_192f, n_192f, 6_120_000, &recip_spk, &cache, flags, &mc);
        let extra = format!("p13-burst-{i}").into_bytes();
        let tpl: Block = client.get_block_template(miner_addr.clone(), extra).await.unwrap().block.try_into().unwrap();
        let blk = craft_block(tpl, vec![tx]);
        let t0 = Instant::now();
        let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
        let dt_s = t0.elapsed().as_secs_f64();
        assert!(sub.report.is_success());
        total_s += dt_s;
        b_ms.push(dt_s * 1e3);
    }
    let (peak_rss, peak_cpu) = sampler.map(|s| s.finish()).unwrap_or((0.0, 0.0));
    let daa_delta = client.get_block_dag_info().await.unwrap().virtual_daa_score - daa_before;
    let (bmin, bp50, bp95, bmax) = stats_ms(&b_ms);
    let eff_bps = 25.0 / total_s;
    let lag = (total_s - 2.5).max(0.0);
    println!(
        "  Patched_Burst_Shake192f_25blk | N=25 ({} chk/blk) val={:.2}s eff={:.2} BPS (was 1.33 BPS -> {:.1}x recovery!) | min={:.2} p50={:.2} p95={:.2} max={:.2}ms | lag=+{:.2}s (was +16.36s) | RSS={:.1}MB CPU={:.1}% DAA=+{}",
        n_192f, total_s, eff_bps, eff_bps / 1.33, bmin, bp50, bp95, bmax, lag, peak_rss, peak_cpu, daa_delta
    );

    // --- TEST 13C: Honest-tx capacity trade-off across all 12 FIPS 205 sets + live mempool confirmations ---
    println!("\n--- Test 13C: Honest 1-in/1-out OpSphincs Capacity Trade-Off (All 12 Sets) & Live Confirmations ---");
    let mut t_csv = File::create("/workspace/ots-study/logs/pass13-reprice-tradeoff.csv").unwrap();
    writeln!(t_csv, "tag,name,patched_units,sig_ss_bytes,old_C,new_C,T,old_txs_per_blk,new_txs_per_blk,delta_txs").unwrap();
    let rows = vec![
        (0x00, "Sha2_128s", 420_000, calc_honest_tradeoff::<Sha2_128s>(0x00, "Sha2_128s", 16, 420_000, &recip_spk, &cache, flags, &mc)),
        (0x01, "Shake128s", 1_400_000, calc_honest_tradeoff::<Shake128s>(0x01, "Shake128s", 16, 1_400_000, &recip_spk, &cache, flags, &mc)),
        (0x02, "Sha2_128f", 1_090_000, calc_honest_tradeoff::<Sha2_128f>(0x02, "Sha2_128f", 16, 1_090_000, &recip_spk, &cache, flags, &mc)),
        (0x03, "Shake128f", 4_080_000, calc_honest_tradeoff::<Shake128f>(0x03, "Shake128f", 16, 4_080_000, &recip_spk, &cache, flags, &mc)),
        (0x04, "Sha2_192s", 670_000, calc_honest_tradeoff::<Sha2_192s>(0x04, "Sha2_192s", 24, 670_000, &recip_spk, &cache, flags, &mc)),
        (0x05, "Shake192s", 2_240_000, calc_honest_tradeoff::<Shake192s>(0x05, "Shake192s", 24, 2_240_000, &recip_spk, &cache, flags, &mc)),
        (0x06, "Sha2_192f", 1_750_000, calc_honest_tradeoff::<Sha2_192f>(0x06, "Sha2_192f", 24, 1_750_000, &recip_spk, &cache, flags, &mc)),
        (0x07, "Shake192f", 6_120_000, calc_honest_tradeoff::<Shake192f>(0x07, "Shake192f", 24, 6_120_000, &recip_spk, &cache, flags, &mc)),
        (0x08, "Sha2_256s", 980_000, calc_honest_tradeoff::<Sha2_256s>(0x08, "Sha2_256s", 32, 980_000, &recip_spk, &cache, flags, &mc)),
        (0x09, "Shake256s", 3_020_000, calc_honest_tradeoff::<Shake256s>(0x09, "Shake256s", 32, 3_020_000, &recip_spk, &cache, flags, &mc)),
        (0x0a, "Sha2_256f", 1_890_000, calc_honest_tradeoff::<Sha2_256f>(0x0a, "Sha2_256f", 32, 1_890_000, &recip_spk, &cache, flags, &mc)),
        (0x0b, "Shake256f", 6_240_000, calc_honest_tradeoff::<Shake256f>(0x0b, "Shake256f", 32, 6_240_000, &recip_spk, &cache, flags, &mc)),
    ];
    for (tag, name, u, (ss, co, cn, t, to, tn)) in rows {
        writeln!(t_csv, "0x{:02x},{},{},{},{},{},{},{},{},{}", tag, name, u, ss, co, cn, t, to, tn, (tn as i64) - (to as i64)).unwrap();
    }

    async fn confirm_live_honest<P: ParameterSet>(
        tag: i64, name: &str, n: usize, patched_units: u64,
        client: &GrpcClient, miner_addr: &Address, miner_kp: &Keypair, coinbases: &mut Vec<FundedUtxo>,
        recip_spk: &ScriptPublicKey, cache: &Cache<kaspa_txscript::SigCacheKey, bool>, flags: EngineFlags, mc: &MassCalculator,
    ) {
        let sk = SigningKey::<P>::slh_keygen_internal(&vec![0x11; n], &vec![0x22; n], &vec![0x33; n]);
        let redeem = ScriptBuilder::new()
            .add_ops(&[codes::Op1, codes::OpSigHash]).unwrap()
            .add_data(&sk.as_ref().to_bytes()).unwrap()
            .add_i64(tag).unwrap().add_op(codes::OpSphincs).unwrap().drain();
        let mut us = fanout_coinbases(client, miner_addr, miner_kp, coinbases, &pay_to_script_hash_script(&redeem), 1).await;
        let u = us.pop().unwrap();
        let (tx, c, t) = build_honest_sphincs_tx(&u, &sk, &redeem, patched_units, recip_spk, cache, flags, mc);
        let txid = client.submit_transaction(RpcTransaction::from(&tx), false).await.expect("live honest submit");
        let (bh, cnt, dt) = mine_one_block(client, miner_addr).await;
        assert!(cnt >= 2);
        println!("  [PASS] Live patched mempool + block CONFIRMED honest {:<10}: txid={txid}, C={c}, T={t}, block={bh} ({dt:.2} ms)", name);
    }

    confirm_live_honest::<Sha2_128s>(0x00, "Sha2_128s", 16, 420_000, &client, &miner_addr, &miner_kp, &mut coinbases, &recip_spk, &cache, flags, &mc).await;
    confirm_live_honest::<Shake128f>(0x03, "Shake128f", 16, 4_080_000, &client, &miner_addr, &miner_kp, &mut coinbases, &recip_spk, &cache, flags, &mc).await;
    confirm_live_honest::<Shake192f>(0x07, "Shake192f", 24, 6_120_000, &client, &miner_addr, &miner_kp, &mut coinbases, &recip_spk, &cache, flags, &mc).await;
    confirm_live_honest::<Shake256f>(0x0b, "Shake256f", 32, 6_240_000, &client, &miner_addr, &miner_kp, &mut coinbases, &recip_spk, &cache, flags, &mc).await;

    let final_dag = client.get_block_dag_info().await.unwrap();
    println!("\n=== PASS 13 COMPLETE (final virtual_daa={}) ===", final_dag.virtual_daa_score);
}

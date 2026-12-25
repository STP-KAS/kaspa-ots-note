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
use kaspa_rpc_core::{RpcRawBlock, api::rpc::RpcApi};
use kaspa_txscript::{
    EngineCtx, EngineFlags, TxScriptEngine, caches::Cache, opcodes::codes, pay_to_address_script,
    pay_to_script_hash_script, pay_to_script_hash_signature_script_with_flags,
};
use secp256k1::{Keypair, Message, Secp256k1, SecretKey};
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

async fn mine_one_block(client: &GrpcClient, miner_addr: &Address) {
    let resp = client.get_block_template(miner_addr.clone(), vec![]).await.expect("get_block_template");
    let mut block: Block = resp.block.try_into().expect("RpcBlock -> Block");
    mine_block_pow(&mut block);
    let sub = client.submit_block(RpcRawBlock::from(&block), false).await.expect("submit_block");
    assert!(sub.report.is_success(), "mine_one_block rejected: {:?}", sub.report);
}

fn sign_schnorr_input(tx: &mut Transaction, utxos: &[UtxoEntry], idx: usize, kp: &Keypair) {
    let reused = SigHashReusedValuesUnsync::new();
    let pop = PopulatedTransaction::new(tx, utxos.to_vec());
    let sh = calc_schnorr_signature_hash(&pop, idx, SIG_HASH_ALL, &reused);
    let sig = kp.sign_schnorr(Message::from_digest(sh.as_bytes()));
    tx.inputs[idx].signature_script = std::iter::once(65u8).chain(*sig.as_ref()).chain([SIG_HASH_ALL.to_u8()]).collect();
}

fn set_tx_storage_mass(tx: &mut Transaction, entries: &[UtxoEntry], mc: &MassCalculator) {
    let cm = mc.calc_contextual_masses(&PopulatedTransaction::new(tx, entries.to_vec())).expect("contextual mass");
    tx.set_storage_mass(cm.storage_mass);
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

#[derive(Clone)]
struct FundedUtxo {
    outpoint: TransactionOutpoint,
    entry: UtxoEntry,
}

fn make_nbyte_spk(n: usize) -> ScriptPublicKey {
    let mut s = Vec::with_capacity(n);
    s.push(codes::OpPushData2);
    let payload_len = (n - 5) as u16;
    s.extend_from_slice(&payload_len.to_le_bytes());
    s.resize(3 + payload_len as usize, 0xAB);
    s.push(codes::OpDrop);
    s.push(codes::OpTrue);
    ScriptPublicKey::new(0, s.into())
}

async fn fund_p2sh_chain(
    client: &GrpcClient,
    miner_addr: &Address,
    miner_kp: &Keypair,
    coinbases: &mut Vec<FundedUtxo>,
    p2sh_spk: &ScriptPublicKey,
    count: usize,
    cbs_per_utxo: usize,
    mc: &MassCalculator,
) -> Vec<FundedUtxo> {
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let mut chunk = Vec::with_capacity(cbs_per_utxo);
        for _ in 0..cbs_per_utxo { chunk.push(coinbases.pop().expect("not enough coinbases")); }
        let total_in: u64 = chunk.iter().map(|c| c.entry.amount).sum();
        let amt = total_in - 50_000_000;
        let inputs: Vec<TransactionInput> = chunk.iter().map(|c| TransactionInput {
            previous_outpoint: c.outpoint,
            signature_script: vec![],
            sequence: 0,
            compute_commit: ComputeBudget(10).into(),
        }).collect();
        let entries: Vec<UtxoEntry> = chunk.iter().map(|c| c.entry.clone()).collect();
        let mut ftx = Transaction::new(
            1, inputs, vec![TransactionOutput::new(amt, p2sh_spk.clone())], 0, Default::default(), 0, vec![],
        );
        for i in 0..entries.len() { sign_schnorr_input(&mut ftx, &entries, i, miner_kp); }
        set_tx_storage_mass(&mut ftx, &entries, mc);
        let txid = ftx.id();
        let tpl = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap();
        let blk = craft_block(tpl.block.try_into().unwrap(), vec![ftx]);
        let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
        assert!(sub.report.is_success(), "fund_p2sh rejected: {:?}", sub.report);
        out.push(FundedUtxo {
            outpoint: TransactionOutpoint::new(txid, 0),
            entry: UtxoEntry::new(amt, p2sh_spk.clone(), 0, false, None),
        });
    }
    out
}

pub fn run_pass19() {
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
    rt.block_on(run_pass19_async());
}

async fn run_pass19_async() {
    let mode = std::env::var("PASS19_MODE").unwrap_or_else(|_| "unpatched".to_string());
    let rpc_url = std::env::var("TN14_RPC_URL").unwrap_or_else(|_| "grpc://127.0.0.1:28110".to_string());
    let kaspad_pid: u32 = std::env::var("TN14_KASPAD_PID").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    println!("=== PASS 19 ({mode}): OpSigHash Sustained 25-Block Burst & Proof-of-Fix ===");
    println!("RPC: {rpc_url} | kaspad PID: {kaspad_pid}");

    let client = GrpcClient::connect(rpc_url).await.expect("connect TN14 kaspad");
    let secp = Secp256k1::new();
    let miner_kp = Keypair::from_secret_key(&secp, &SecretKey::from_slice(&[0x51u8; 32]).unwrap());
    let miner_addr = Address::new(Prefix::Testnet, Version::PubKey, &miner_kp.x_only_public_key().0.serialize());
    let recip_kp = Keypair::from_secret_key(&secp, &SecretKey::from_slice(&[0x52u8; 32]).unwrap());
    let recip_addr = Address::new(Prefix::Testnet, Version::PubKey, &recip_kp.x_only_public_key().0.serialize());
    let recip_spk = pay_to_address_script(&recip_addr);
    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);
    let cache: Cache<kaspa_txscript::SigCacheKey, bool> = Cache::new(0);
    let flags = EngineFlags::default();

    // Need ~240 matured coinbases for 25 x 8-coinbase UTXOs + single-block tests!
    let blocks_to_mine = if mode == "patched" { 1260 } else { 1220 };
    println!("Mining {blocks_to_mine} blocks for coinbase maturity...");
    for _ in 0..blocks_to_mine { mine_one_block(&client, &miner_addr).await; }
    let dag = client.get_block_dag_info().await.unwrap();
    let mut coinbases: Vec<FundedUtxo> = client
        .get_utxos_by_addresses(vec![miner_addr.clone()]).await.unwrap()
        .into_iter()
        .filter(|e| e.utxo_entry.block_daa_score + 1000 <= dag.virtual_daa_score && e.utxo_entry.amount >= 4_000_000_000)
        .map(|e| FundedUtxo { outpoint: e.outpoint.into(), entry: e.utxo_entry.into() })
        .collect();
    println!("Matured {} coinbases (virtual_daa={}).", coinbases.len(), dag.virtual_daa_score);

    let extra_budget_units: u64 = if mode == "patched" { 30_000 } else { 0 };
    let csv_path = format!("/workspace/ots-study/logs/pass19-{mode}.csv");
    let mut csv = File::create(&csv_path).unwrap();
    writeln!(csv, "mode,test,blocks,calls,compute_mass,min_ms,p50_ms,p95_ms,max_ms,total_s,sustained_bps,lag_25_s,lag_100_s,peak_rss_mb,peak_cpu_pct").unwrap();

    let spk_1500b = make_nbyte_spk(1_500);
    let spk_4000b = make_nbyte_spk(4_000);

    // Helper for 3-block single tests (run in patched mode to compare all Pass 17 variants + 6-flag cycling)
    if mode == "patched" {
        let single_cases: Vec<(&str, Vec<u8>, ScriptPublicKey, usize, usize)> = vec![
            ("OpSigHash_P2SH_ALL_35B_out_75k", {
                let mut r = Vec::with_capacity(75_000 * 3 + 5);
                r.push(1); r.push(0x01);
                for _ in 0..75_000 { r.push(codes::OpDup); r.push(codes::OpSigHash); r.push(codes::OpDrop); }
                r.push(codes::OpDrop); r.push(codes::OpTrue); r
            }, recip_spk.clone(), 75_000, 1),
            ("OpSigHash_P2SH_SINGLE_1500B_70k", {
                let mut r = Vec::with_capacity(70_000 * 3 + 5);
                r.push(1); r.push(0x04);
                for _ in 0..70_000 { r.push(codes::OpDup); r.push(codes::OpSigHash); r.push(codes::OpDrop); }
                r.push(codes::OpDrop); r.push(codes::OpTrue); r
            }, spk_1500b.clone(), 70_000, 1),
            ("OpSigHash_P2SH_SINGLE_4000B_70k", {
                let mut r = Vec::with_capacity(70_000 * 3 + 5);
                r.push(1); r.push(0x04);
                for _ in 0..70_000 { r.push(codes::OpDup); r.push(codes::OpSigHash); r.push(codes::OpDrop); }
                r.push(codes::OpDrop); r.push(codes::OpTrue); r
            }, spk_4000b.clone(), 70_000, 8),
            ("OpSigHash_P2SH_6FLAG_CYCLE_4000B_60k", {
                // Cycle all 6 valid SigHashTypes 10,000x each = 60,000 calls!
                let flags_6 = [0x01u8, 0x02, 0x04, 0x81, 0x82, 0x84];
                let mut r = Vec::with_capacity(60_000 * 4 + 4);
                for _ in 0..10_000 {
                    for &f in &flags_6 {
                        r.push(1); r.push(f); r.push(codes::OpSigHash); r.push(codes::OpDrop);
                    }
                }
                r.push(codes::OpTrue); r
            }, spk_4000b.clone(), 60_000, 8),
        ];

        println!("\n--- Patched Single-Block Verification (3 Blocks Each) ---");
        for (name, redeem, out_spk, calls, cbs_per) in single_cases {
            let p2sh_spk = pay_to_script_hash_script(&redeem);
            let ss = pay_to_script_hash_signature_script_with_flags(redeem, vec![], flags).unwrap();
            let mut utxos = fund_p2sh_chain(&client, &miner_addr, &miner_kp, &mut coinbases, &p2sh_spk, 3, cbs_per, &mc).await;
            let mut times = Vec::with_capacity(3);
            let mut c_mass = 0u64;
            for _ in 0..3 {
                let u = utxos.pop().unwrap();
                let mut tx = Transaction::new(
                    1,
                    vec![TransactionInput {
                        previous_outpoint: u.outpoint,
                        signature_script: ss.clone(),
                        sequence: 0,
                        compute_commit: ComputeBudget(u16::MAX).into(),
                    }],
                    vec![TransactionOutput::new(u.entry.amount - 50_000_000, out_spk.clone())],
                    0, Default::default(), 0, vec![],
                );
                let pop = PopulatedTransaction::new(&tx, vec![u.entry.clone()]);
                let r = SigHashReusedValuesUnsync::new();
                let mut vm = TxScriptEngine::from_transaction_input(
                    &pop, &tx.inputs[0], 0, &u.entry, EngineCtx::new(&cache).with_reused(&r).with_pq_opcodes(true), flags,
                );
                vm.execute().unwrap();
                let used = vm.used_script_units().0 + extra_budget_units;
                tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(ScriptUnits(used)).unwrap().into();
                set_tx_storage_mass(&mut tx, &[u.entry.clone()], &mc);
                c_mass = mc.calc_non_contextual_masses(&tx).compute_mass;
                let tpl = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap();
                let blk = craft_block(tpl.block.try_into().unwrap(), vec![tx]);
                let t0 = Instant::now();
                let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
                let dt = t0.elapsed().as_secs_f64() * 1e3;
                assert!(sub.report.is_success(), "{} rejected: {:?}", name, sub.report);
                times.push(dt);
            }
            let (mn, p50, p95, mx) = stats_ms(&times);
            println!("  {:<38} C={:>6} | min={:6.2} p50={:6.2} max={:6.2}ms", name, c_mass, mn, p50, mx);
            writeln!(csv, "{},{},3,{},{},{:.2},{:.2},{:.2},{:.2},0,0,0,0,0,0", mode, name, calls, c_mass, mn, p50, p95, mx).unwrap();
        }
    }

    // Sustained 25-block burst of OpSigHash_P2SH_SINGLE_4000B_70k!
    println!("\n--- Sustained 25-Block Burst ({mode}): OpSigHash_P2SH_SINGLE_4000B_70k ---");
    let mut redeem = Vec::with_capacity(70_000 * 3 + 5);
    redeem.push(1); redeem.push(0x04);
    for _ in 0..70_000 { redeem.push(codes::OpDup); redeem.push(codes::OpSigHash); redeem.push(codes::OpDrop); }
    redeem.push(codes::OpDrop); redeem.push(codes::OpTrue);
    let p2sh_spk = pay_to_script_hash_script(&redeem);
    let ss = pay_to_script_hash_signature_script_with_flags(redeem, vec![], flags).unwrap();

    // Fund 1 consolidated 8-coinbase UTXO (~350 tKAS) and chain-spend it? Better: fund 25 independent 8-coinbase UTXOs!
    let mut burst_utxos = fund_p2sh_chain(&client, &miner_addr, &miner_kp, &mut coinbases, &p2sh_spk, 25, 8, &mc).await;
    // Compute exact ComputeBudget once
    let mut budget_val = 0u16;
    let mut c_mass = 0u64;
    {
        let u = &burst_utxos[0];
        let mut tx = Transaction::new(
            1,
            vec![TransactionInput {
                previous_outpoint: u.outpoint,
                signature_script: ss.clone(),
                sequence: 0,
                compute_commit: ComputeBudget(u16::MAX).into(),
            }],
            vec![TransactionOutput::new(u.entry.amount - 50_000_000, spk_4000b.clone())],
            0, Default::default(), 0, vec![],
        );
        let pop = PopulatedTransaction::new(&tx, vec![u.entry.clone()]);
        let r = SigHashReusedValuesUnsync::new();
        let mut vm = TxScriptEngine::from_transaction_input(
            &pop, &tx.inputs[0], 0, &u.entry, EngineCtx::new(&cache).with_reused(&r).with_pq_opcodes(true), flags,
        );
        vm.execute().unwrap();
        let used = vm.used_script_units().0 + extra_budget_units;
        budget_val = ComputeBudget::checked_covering_script_units(ScriptUnits(used)).unwrap().value();
        tx.inputs[0].compute_commit = ComputeBudget(budget_val).into();
        c_mass = mc.calc_non_contextual_masses(&tx).compute_mass;
    }

    let daa_before = client.get_block_dag_info().await.unwrap().virtual_daa_score;
    let sampler = if kaspad_pid > 0 { Some(ProcSampler::start(kaspad_pid)) } else { None };
    let mut burst_times = Vec::with_capacity(25);
    let mut submit_wall = 0.0f64;
    for _ in 0..25 {
        let u = burst_utxos.pop().unwrap();
        let mut tx = Transaction::new(
            1,
            vec![TransactionInput {
                previous_outpoint: u.outpoint,
                signature_script: ss.clone(),
                sequence: 0,
                compute_commit: ComputeBudget(budget_val).into(),
            }],
            vec![TransactionOutput::new(u.entry.amount - 50_000_000, spk_4000b.clone())],
            0, Default::default(), 0, vec![],
        );
        set_tx_storage_mass(&mut tx, &[u.entry.clone()], &mc);
        let tpl = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap();
        let blk = craft_block(tpl.block.try_into().unwrap(), vec![tx]);
        let t0 = Instant::now();
        let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
        let dt = t0.elapsed().as_secs_f64() * 1e3;
        assert!(sub.report.is_success(), "burst block rejected: {:?}", sub.report);
        burst_times.push(dt);
        submit_wall += dt / 1e3;
    }
    let (peak_rss_mb, peak_cpu_pct) = sampler.map(|s| s.finish()).unwrap_or((0.0, 0.0));
    let daa_after = client.get_block_dag_info().await.unwrap().virtual_daa_score;
    let (mn, p50, p95, mx) = stats_ms(&burst_times);
    let bps = 25.0 / submit_wall;
    let lag_25 = (submit_wall - 2.5).max(0.0);
    let lag_100 = lag_25 * 4.0;
    println!(
        "  25-block burst ({mode}): DAA=+{} C={} | submit_total={:.3}s | sustained_BPS={:.2} | min={:.2} p50={:.2} p95={:.2} max={:.2}ms | lag_25=+{:.2}s (lag_100=+{:.2}s) | RSS={:.1}MB CPU={:.1}%",
        daa_after - daa_before, c_mass, submit_wall, bps, mn, p50, p95, mx, lag_25, lag_100, peak_rss_mb, peak_cpu_pct
    );
    writeln!(
        csv,
        "{},burst25_OpSigHash_SINGLE_4000B_70k,25,70000,{},{:.2},{:.2},{:.2},{:.2},{:.3},{:.2},{:.2},{:.2},{:.1},{:.1}",
        mode, c_mass, mn, p50, p95, mx, submit_wall, bps, lag_25, lag_100, peak_rss_mb, peak_cpu_pct
    ).unwrap();
    println!("PASS 19 ({mode}) COMPLETE.");
}

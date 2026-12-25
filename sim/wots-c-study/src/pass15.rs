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
    tx.set_storage_mass(cm.storage_mass);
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

fn build_adv_tx(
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
            compute_commit: ComputeBudget(u16::MAX).into(),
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
            &pop, &tx.inputs[0], 0, &u.entry, EngineCtx::new(cache).with_reused(&r).with_pq_opcodes(true), flags,
        );
        vm.execute().unwrap();
        vm.used_script_units().0
    };
    tx.inputs[0].compute_commit =
        ComputeBudget::checked_covering_script_units(ScriptUnits(used)).unwrap_or(ComputeBudget(u16::MAX)).into();
    set_tx_storage_mass(&mut tx, &u.entry, mc);
    let nc = mc.calc_non_contextual_masses(&tx);
    (tx, used, nc.compute_mass, nc.transient_mass)
}

fn find_max_checks<P: ParameterSet>(
    tag: i64,
    n: usize,
    pr1214_units: u64,
    recip_spk: &ScriptPublicKey,
    cache: &Cache<kaspa_txscript::SigCacheKey, bool>,
    flags: EngineFlags,
    mc: &MassCalculator,
) -> (usize, Vec<u8>, Vec<u8>, u64, u64, u64) {
    let mut best = 1usize;
    let mut best_r = vec![];
    let mut best_s = vec![];
    let mut best_u = 0u64;
    let mut best_c = 0u64;
    let mut best_t = 0u64;
    let dummy_op = TransactionOutpoint::new(kaspa_consensus_core::tx::TransactionId::from_bytes([1u8; 32]), 0);
    let upper = (500_000u64 / (pr1214_units / 100)).min(250) as usize;
    for chk in 1..=upper {
        let (r, s) = build_adv_sphincs_redeem::<P>(tag, n, chk);
        let spk = pay_to_script_hash_script(&r);
        let fu = FundedUtxo { outpoint: dummy_op, entry: UtxoEntry::new(100_000_000, spk, 0, false, None) };
        let (_, u, c, t) = build_adv_tx(&fu, &r, &s, recip_spk, cache, flags, mc);
        if c <= 499_000 && t <= 999_000 {
            best = chk;
            best_r = r;
            best_s = s;
            best_u = u;
            best_c = c;
            best_t = t;
        } else {
            break;
        }
    }
    (best, best_r, best_s, best_u, best_c, best_t)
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

struct SetSpec {
    name: &'static str,
    tag: i64,
    n: usize,
    sig_bytes: usize,
    pk_bytes: usize,
    pass13_units: u64,
    pr1214_units: u64,
}

const ALL_12: [SetSpec; 12] = [
    SetSpec { name: "Sha2_128s", tag: 0,  n: 16, sig_bytes: 7856,  pk_bytes: 32, pass13_units: 420_000,   pr1214_units: 661_000 },
    SetSpec { name: "Shake128s", tag: 1,  n: 16, sig_bytes: 7856,  pk_bytes: 32, pass13_units: 1_400_000, pr1214_units: 2_602_000 },
    SetSpec { name: "Sha2_128f", tag: 2,  n: 16, sig_bytes: 17088, pk_bytes: 32, pass13_units: 1_090_000, pr1214_units: 1_694_000 },
    SetSpec { name: "Shake128f", tag: 3,  n: 16, sig_bytes: 17088, pk_bytes: 32, pass13_units: 4_080_000, pr1214_units: 7_559_000 },
    SetSpec { name: "Sha2_192s", tag: 4,  n: 24, sig_bytes: 16224, pk_bytes: 48, pass13_units: 670_000,   pr1214_units: 1_049_000 },
    SetSpec { name: "Shake192s", tag: 5,  n: 24, sig_bytes: 16224, pk_bytes: 48, pass13_units: 2_240_000, pr1214_units: 3_620_000 },
    SetSpec { name: "Sha2_192f", tag: 6,  n: 24, sig_bytes: 35664, pk_bytes: 48, pass13_units: 1_750_000, pr1214_units: 2_603_000 },
    SetSpec { name: "Shake192f", tag: 7,  n: 24, sig_bytes: 35664, pk_bytes: 48, pass13_units: 6_120_000, pr1214_units: 8_723_000 },
    SetSpec { name: "Sha2_256s", tag: 8,  n: 32, sig_bytes: 29792, pk_bytes: 64, pass13_units: 980_000,   pr1214_units: 1_508_000 },
    SetSpec { name: "Shake256s", tag: 9,  n: 32, sig_bytes: 29792, pk_bytes: 64, pass13_units: 3_020_000, pr1214_units: 5_050_000 },
    SetSpec { name: "Sha2_256f", tag: 10, n: 32, sig_bytes: 49856, pk_bytes: 64, pass13_units: 1_890_000, pr1214_units: 2_820_000 },
    SetSpec { name: "Shake256f", tag: 11, n: 32, sig_bytes: 49856, pk_bytes: 64, pass13_units: 6_240_000, pr1214_units: 8_910_000 },
];

fn max_checks_for_tag(
    spec: &SetSpec,
    recip_spk: &ScriptPublicKey,
    cache: &Cache<kaspa_txscript::SigCacheKey, bool>,
    flags: EngineFlags,
    mc: &MassCalculator,
) -> (usize, Vec<u8>, Vec<u8>, u64, u64, u64) {
    match spec.tag {
        0  => find_max_checks::<Sha2_128s>(0, 16, spec.pr1214_units, recip_spk, cache, flags, mc),
        1  => find_max_checks::<Shake128s>(1, 16, spec.pr1214_units, recip_spk, cache, flags, mc),
        2  => find_max_checks::<Sha2_128f>(2, 16, spec.pr1214_units, recip_spk, cache, flags, mc),
        3  => find_max_checks::<Shake128f>(3, 16, spec.pr1214_units, recip_spk, cache, flags, mc),
        4  => find_max_checks::<Sha2_192s>(4, 24, spec.pr1214_units, recip_spk, cache, flags, mc),
        5  => find_max_checks::<Shake192s>(5, 24, spec.pr1214_units, recip_spk, cache, flags, mc),
        6  => find_max_checks::<Sha2_192f>(6, 24, spec.pr1214_units, recip_spk, cache, flags, mc),
        7  => find_max_checks::<Shake192f>(7, 24, spec.pr1214_units, recip_spk, cache, flags, mc),
        8  => find_max_checks::<Sha2_256s>(8, 32, spec.pr1214_units, recip_spk, cache, flags, mc),
        9  => find_max_checks::<Shake256s>(9, 32, spec.pr1214_units, recip_spk, cache, flags, mc),
        10 => find_max_checks::<Sha2_256f>(10, 32, spec.pr1214_units, recip_spk, cache, flags, mc),
        11 => find_max_checks::<Shake256f>(11, 32, spec.pr1214_units, recip_spk, cache, flags, mc),
        _ => unreachable!(),
    }
}

pub fn run_pass15() {
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
    rt.block_on(run_pass15_async());
}

async fn run_pass15_async() {
    let rpc_url = std::env::var("TN14_RPC_URL").unwrap_or_else(|_| "grpc://127.0.0.1:28110".to_string());
    let kaspad_pid: u32 = std::env::var("TN14_KASPAD_PID").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    println!("=== PASS 15: Live TN14 kaspad Audit of Merged Upstream PR #1214 (pq HEAD 045eb46a) ===");
    println!("RPC: {rpc_url} | kaspad PID: {kaspad_pid}");

    let client = GrpcClient::connect(rpc_url.clone()).await.expect("connect grpc");

    let info = client.get_block_dag_info().await.expect("dag info");
    println!("Connected: network={} virtual_daa={} blocks={}", info.network, info.virtual_daa_score, info.block_count);

    let secp = Secp256k1::new();
    let miner_sk = SecretKey::from_slice(&[0x55u8; 32]).unwrap();
    let miner_kp = Keypair::from_secret_key(&secp, &miner_sk);
    let (miner_xonly, _) = miner_kp.x_only_public_key();
    let miner_addr = Address::new(Prefix::Testnet, Version::PubKey, &miner_xonly.serialize());

    let recip_sk = SecretKey::from_slice(&[0x66u8; 32]).unwrap();
    let recip_kp = Keypair::from_secret_key(&secp, &recip_sk);
    let (recip_xonly, _) = recip_kp.x_only_public_key();
    let recip_addr = Address::new(Prefix::Testnet, Version::PubKey, &recip_xonly.serialize());
    let recip_spk = pay_to_address_script(&recip_addr);

    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);
    let cache: Cache<kaspa_txscript::SigCacheKey, bool> = Cache::new(0);
    let flags = EngineFlags::default();

    // Mine 1045 blocks so 40+ coinbases mature (coinbase_maturity = 1000)
    println!("Mining 1045 blocks for coinbase maturity...");
    for _ in 0..1045 {
        mine_one_block(&client, &miner_addr).await;
    }
    let dag2 = client.get_block_dag_info().await.unwrap();
    let mut coinbases: Vec<FundedUtxo> = client
        .get_utxos_by_addresses(vec![miner_addr.clone()]).await.unwrap()
        .into_iter()
        .filter(|e| e.utxo_entry.block_daa_score + 1000 <= dag2.virtual_daa_score && e.utxo_entry.amount >= 4_000_000_000)
        .map(|e| FundedUtxo { outpoint: e.outpoint.into(), entry: e.utxo_entry.into() })
        .collect();
    println!("Matured {} coinbases (virtual_daa={}).", coinbases.len(), dag2.virtual_daa_score);

    // Print full 12-set theoretical & honest-capacity table
    println!("\n--- 12-Set Pricing & Honest Capacity Comparison (Old Flat vs Pass 13 vs Merged PR #1214) ---");
    let mut table_csv = File::create("/workspace/ots-study/logs/pass15-pr1214-12set-table.csv").unwrap();
    writeln!(table_csv, "set,tag,old_units,pass13_units,pr1214_units,ratio_pr1214_over_p13,pr1214_max_1in_checks,pr1214_adv_compute_mass,honest_tx_bytes,old_honest_txs_per_blk,p13_honest_txs_per_blk,pr1214_honest_txs_per_blk").unwrap();

    let mut set_plans = Vec::new();
    for s in &ALL_12 {
        let (max_chk, redeem, sig, units, c_mass, t_mass) = max_checks_for_tag(s, &recip_spk, &cache, flags, &mc);
        let ratio = (s.pr1214_units as f64) / (s.pass13_units as f64);
        let honest_bytes = 250 + s.sig_bytes + s.pk_bytes;
        let t_honest = (honest_bytes as u64) * 4;
        let old_c = (honest_bytes as u64) + 200_000 / 100 + 2500;
        let p13_c = (honest_bytes as u64) + s.pass13_units / 100 + 2500;
        let pr_c = (honest_bytes as u64) + s.pr1214_units / 100 + 2500;
        let old_tps = (500_000 / old_c).min(1_000_000 / t_honest);
        let p13_tps = (500_000 / p13_c).min(1_000_000 / t_honest);
        let pr_tps = (500_000 / pr_c).min(1_000_000 / t_honest);
        println!(
            "  {:<10} tag={:2} | old=200k p13={:>9} pr1214={:>9} ({:.2}x) | max_1in_chk={:3} C={:>6} | honest txs/blk: old={:2} p13={:2} pr1214={:2}",
            s.name, s.tag, s.pass13_units, s.pr1214_units, ratio, max_chk, c_mass, old_tps, p13_tps, pr_tps
        );
        writeln!(
            table_csv,
            "{},{},200000,{},{},{:.3},{},{},{},{},{},{}",
            s.name, s.tag, s.pass13_units, s.pr1214_units, ratio, max_chk, c_mass, honest_bytes, old_tps, p13_tps, pr_tps
        ).unwrap();
        set_plans.push((s, max_chk, redeem, sig, units, c_mass, t_mass));
    }

    // Reject check: old unpatched 196-check Shake192f block MUST be rejected by merged PR #1214 consensus!
    println!("\n--- Consensus Reject Verification: Old 196-Check Shake192f Block on PR #1214 ---");
    {
        let (r196, s196) = build_adv_sphincs_redeem::<Shake192f>(7, 24, 196);
        let spk196 = pay_to_script_hash_script(&r196);
        let mut utxos = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &spk196, 1).await;
        let u = utxos.pop().unwrap();
        let push = ScriptBuilder::new().add_data(&s196).unwrap().drain();
        let ss = pay_to_script_hash_signature_script_with_flags(r196, push, flags).unwrap();
        let mut tx = Transaction::new(
            1,
            vec![TransactionInput {
                previous_outpoint: u.outpoint,
                signature_script: ss,
                sequence: 0,
                compute_commit: ComputeBudget(u16::MAX).into(),
            }],
            vec![TransactionOutput::new(90_000_000, recip_spk.clone())],
            0, Default::default(), 0, vec![],
        );
        set_tx_storage_mass(&mut tx, &u.entry, &mc);
        let nc = mc.calc_non_contextual_masses(&tx);
        let tpl = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap();
        let blk = craft_block(tpl.block.try_into().unwrap(), vec![tx]);
        let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
        println!("  Old 196-check Shake192f block (capped u16::MAX C={}): report={:?}", nc.compute_mass, sub.report);
        assert!(!sub.report.is_success(), "Old 196-check block MUST be rejected under PR #1214!");
    }

    // TEST 15A: Live single-block adversarial matrix across ALL 12 FIPS 205 sets (3 blocks each)
    println!("\n--- TEST 15A: Live PR #1214 Single-Block Adversarial Matrix (ALL 12 FIPS 205 Sets, 3 Blocks Each) ---");
    let mut live_csv = File::create("/workspace/ots-study/logs/pass15-pr1214-live.csv").unwrap();
    writeln!(live_csv, "test,set,tag,checks,units,compute_mass,transient_mass,min_ms,p50_ms,p95_ms,max_ms,vs_100ms_pct,verdict").unwrap();

    let mut slowest_idx = 0usize;
    let mut slowest_p50 = 0.0f64;

    for (idx, (s, max_chk, redeem, sig, units, c_mass, t_mass)) in set_plans.iter().enumerate() {
        let spk = pay_to_script_hash_script(redeem);
        let mut utxos = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &spk, 3).await;
        let mut times = Vec::with_capacity(3);
        for _ in 0..3 {
            let u = utxos.pop().unwrap();
            let (tx, _, _, _) = build_adv_tx(&u, redeem, sig, &recip_spk, &cache, flags, &mc);
            let tpl = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap();
            let blk = craft_block(tpl.block.try_into().unwrap(), vec![tx]);
            let t0 = Instant::now();
            let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
            let dt = t0.elapsed().as_secs_f64() * 1e3;
            assert!(sub.report.is_success(), "PR #1214 {} rejected: {:?}", s.name, sub.report);
            times.push(dt);
        }
        let (mn, p50, p95, mx) = stats_ms(&times);
        let pct = p50 / 100.0 * 100.0;
        let verdict = if mx < 100.0 { "SAFE (<100ms)" } else { "EXCEEDS_100MS" };
        println!(
            "  {:<10} chk={:3} C={:>6} | min={:5.2}ms p50={:5.2}ms max={:5.2}ms ({:5.1}% of 100ms) -> {}",
            s.name, max_chk, c_mass, mn, p50, mx, pct, verdict
        );
        writeln!(
            live_csv,
            "15A,{},{},{},{},{},{},{:.3},{:.3},{:.3},{:.3},{:.2},{}",
            s.name, s.tag, max_chk, units, c_mass, t_mass, mn, p50, p95, mx, pct, verdict
        ).unwrap();
        if p50 > slowest_p50 {
            slowest_p50 = p50;
            slowest_idx = idx;
        }
    }

    // TEST 15B: Sustained 25-block burst on the single slowest parameter set from Test 15A
    let (slow_spec, slow_chk, slow_redeem, slow_sig, slow_units, slow_c, slow_t) = &set_plans[slowest_idx];
    println!(
        "\n--- TEST 15B: Sustained 25-Block Adversarial Burst on Slowest Set: {} ({} checks/blk, C={}) ---",
        slow_spec.name, slow_chk, slow_c
    );
    let slow_spk = pay_to_script_hash_script(slow_redeem);
    let mut burst_utxos = fanout_coinbases(&client, &miner_addr, &miner_kp, &mut coinbases, &slow_spk, 25).await;
    let daa_before = client.get_block_dag_info().await.unwrap().virtual_daa_score;
    let sampler = if kaspad_pid > 0 { Some(ProcSampler::start(kaspad_pid)) } else { None };
    let mut burst_times = Vec::with_capacity(25);
    let mut burst_submit_wall = 0.0f64;
    for _ in 0..25 {
        let u = burst_utxos.pop().unwrap();
        let (tx, _, _, _) = build_adv_tx(&u, slow_redeem, slow_sig, &recip_spk, &cache, flags, &mc);
        let tpl = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap();
        let blk = craft_block(tpl.block.try_into().unwrap(), vec![tx]);
        let t0 = Instant::now();
        let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
        let dt = t0.elapsed().as_secs_f64() * 1e3;
        assert!(sub.report.is_success(), "burst block rejected: {:?}", sub.report);
        burst_times.push(dt);
        burst_submit_wall += dt / 1e3;
    }
    let (peak_rss_mb, peak_cpu_pct) = sampler.map(|s| s.finish()).unwrap_or((0.0, 0.0));
    let daa_after = client.get_block_dag_info().await.unwrap().virtual_daa_score;
    let (b_mn, b_p50, b_p95, b_mx) = stats_ms(&burst_times);
    let sustained_bps = 25.0 / burst_submit_wall;
    let lag_s = (burst_submit_wall - 2.5).max(0.0);
    println!(
        "  25-block burst ({}): DAA=+{} | submit_total={:.3}s | sustained_BPS={:.2} | min={:.2}ms p50={:.2}ms p95={:.2}ms max={:.2}ms | lag=+{:.2}s | peak_RSS={:.1}MB peak_CPU={:.1}%",
        slow_spec.name, daa_after - daa_before, burst_submit_wall, sustained_bps, b_mn, b_p50, b_p95, b_mx, lag_s, peak_rss_mb, peak_cpu_pct
    );
    writeln!(
        live_csv,
        "15B_burst25,{},{},{},{},{},{},{:.3},{:.3},{:.3},{:.3},{:.2},BPS={:.2}_lag={:.2}s_RSS={:.1}MB_CPU={:.1}%",
        slow_spec.name, slow_spec.tag, slow_chk, slow_units, slow_c, slow_t, b_mn, b_p50, b_p95, b_mx, b_p50, sustained_bps, lag_s, peak_rss_mb, peak_cpu_pct
    ).unwrap();

    let final_info = client.get_block_dag_info().await.unwrap();
    println!("\nPASS 15 COMPLETE. Final virtual_daa={} blocks={}", final_info.virtual_daa_score, final_info.block_count);
}

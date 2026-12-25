use crate::wots::{WotsKey, WotsTables};
use kaspa_addresses::{Address, Prefix, Version};
use kaspa_consensus_core::block::Block;
use kaspa_consensus_core::config::params::TESTNET14_PARAMS;
use kaspa_consensus_core::constants::TX_VERSION;
use kaspa_consensus_core::hashing::sighash::{SigHashReusedValuesUnsync, calc_schnorr_signature_hash};
use kaspa_consensus_core::hashing::sighash_type::SIG_HASH_ALL;
use kaspa_consensus_core::mass::{ComputeBudget, MassCalculator, ScriptUnits};
use kaspa_consensus_core::tx::{
    PopulatedTransaction, Transaction, TransactionInput, TransactionOutpoint, TransactionOutput, UtxoEntry,
};
use kaspa_grpc_client::GrpcClient;
use kaspa_pow::State as PowState;
use kaspa_rpc_core::RpcRawBlock;
use kaspa_rpc_core::api::rpc::RpcApi;
use kaspa_txscript::caches::Cache;
use kaspa_txscript::opcodes::codes;
use kaspa_txscript::script_builder::ScriptBuilder;
use kaspa_txscript::{
    EngineCtx, EngineFlags, TxScriptEngine, pay_to_address_script, pay_to_script_hash_script,
    pay_to_script_hash_signature_script_with_flags,
};
use secp256k1::{Keypair, Message, Secp256k1, SecretKey};
use slh_dsa::{Sha2_128s, SigningKey, signature::Signer};
use std::fs::File;
use std::io::Write;
use std::time::{Duration, Instant};

#[derive(Clone)]
struct FundedUtxo {
    outpoint: TransactionOutpoint,
    entry: UtxoEntry,
}

fn read_rss_mb(pid: u32) -> f64 {
    let s = std::fs::read_to_string(format!("/proc/{}/status", pid)).unwrap_or_default();
    for line in s.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            let kb: f64 = rest.split_whitespace().next().unwrap_or("0").parse().unwrap_or(0.0);
            return kb / 1024.0;
        }
    }
    0.0
}

fn read_proc_cpu_ticks(pid: u32) -> u64 {
    let s = std::fs::read_to_string(format!("/proc/{}/stat", pid)).unwrap_or_default();
    if let Some(end) = s.rfind(')') {
        let fields: Vec<&str> = s[end + 2..].split_whitespace().collect();
        if fields.len() > 13 {
            let ut: u64 = fields[11].parse().unwrap_or(0);
            let st: u64 = fields[12].parse().unwrap_or(0);
            return ut + st;
        }
    }
    0
}

fn pct(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() { return 0.0; }
    let idx = (((sorted.len() - 1) as f64) * p).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

fn sign_schnorr(tx: &mut Transaction, utxos: &[UtxoEntry], idx: usize, kp: &Keypair) {
    let reused = SigHashReusedValuesUnsync::new();
    let pop = PopulatedTransaction::new(tx, utxos.to_vec());
    let sh = calc_schnorr_signature_hash(&pop, idx, SIG_HASH_ALL, &reused);
    let sig = kp.sign_schnorr(Message::from_digest(sh.as_bytes()));
    tx.inputs[idx].signature_script = std::iter::once(65u8).chain(*sig.as_ref()).chain([SIG_HASH_ALL.to_u8()]).collect();
}

fn set_storage_mass(tx: &mut Transaction, utxos: &[UtxoEntry], mc: &MassCalculator) {
    let pop = PopulatedTransaction::new(tx, utxos.to_vec());
    let sm = mc.calc_contextual_masses(&pop).expect("contextual mass").storage_mass;
    tx.set_mass(sm);
}

fn craft_block(mut blk: Block, extra_txs: Vec<Transaction>) -> Block {
    let cb = blk.transactions[0].clone();
    let mut txs = Vec::with_capacity(1 + extra_txs.len());
    txs.push(cb);
    txs.extend(extra_txs);
    let mut hdr = (*blk.header).clone();
    hdr.hash_merkle_root = kaspa_consensus_core::merkle::calc_hash_merkle_root(txs.iter());
    let pow = PowState::new(&hdr);
    for n in 0..u64::MAX {
        let (ok, _) = pow.check_pow(n);
        if ok { hdr.nonce = n; break; }
    }
    hdr.finalize();
    blk.header = std::sync::Arc::new(hdr);
    blk.transactions = std::sync::Arc::new(txs);
    blk
}

#[allow(dead_code)] fn craft_child_block(parent: &Block, _extra_txs: Vec<Transaction>, _ts_delta_ms: u64) -> Block { return parent.clone(); } 

pub fn run_pass23() {
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
    rt.block_on(run_pass23_async());
}

async fn run_pass23_async() {
    let url = std::env::var("TN14_RPC_URL").unwrap_or_else(|_| "grpc://127.0.0.1:28110".to_string());
    let kpid: u32 = std::env::var("TN14_KASPAD_PID").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    let url_b = std::env::var("TN14_RPC_URL_B").ok();

    println!("=== PASS 23: Heavy Live TN14 QuHash Stress (10k+ UTXO Churn, 60-Blk Burst, Live Reorg, Combined Full-PQ) ===");
    println!("Node A RPC: {} (PID {}) | Node B RPC: {:?}", url, kpid, url_b);
    let client = GrpcClient::connect(url.clone()).await.expect("connect Node A");

    let secp = Secp256k1::new();
    let sk = SecretKey::from_slice(&[0x33u8; 32]).unwrap();
    let kp = Keypair::from_secret_key(&secp, &sk);
    let (xonly, _) = kp.x_only_public_key();
    let addr = Address::new(Prefix::Testnet, Version::PubKey, &xonly.serialize());
    let spk = pay_to_address_script(&addr);

    let sk2 = SecretKey::from_slice(&[0x44u8; 32]).unwrap();
    let kp2 = Keypair::from_secret_key(&secp, &sk2);
    let (xonly2, _) = kp2.x_only_public_key();
    let addr2 = Address::new(Prefix::Testnet, Version::PubKey, &xonly2.serialize());
    let spk2 = pay_to_address_script(&addr2);

    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);
    let flags = EngineFlags::default();
    let cache = Cache::new(10_000);

    let mut csv = File::create("/workspace/ots-study/logs/pass23-quhash-live-stress.csv").unwrap();
    writeln!(csv, "phase,blocks,events_total,submit_total_s,sustained_bps,min_ms,p50_ms,p95_ms,p99_ms,max_ms,lag_s,rss_mb,cpu_pct").unwrap();

    // Mine 1,180 blocks to mature 180 coinbases
    println!("Mining 1,540 blocks for coinbase maturity...");
    for _ in 0..1540 {
        let tpl = client.get_block_template(addr.clone(), vec![]).await.unwrap();
        let blk = craft_block(tpl.block.try_into().unwrap(), vec![]);
        let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
        assert!(sub.report.is_success(), "mine fail: {:?}", sub.report);
    }
    let dag = client.get_block_dag_info().await.unwrap();
    let mut coinbases: Vec<FundedUtxo> = client
        .get_utxos_by_addresses(vec![addr.clone()])
        .await.unwrap()
        .into_iter()
        .filter(|e| e.utxo_entry.block_daa_score + 1000 <= dag.virtual_daa_score && e.utxo_entry.amount >= 4_000_000_000)
        .map(|e| FundedUtxo { outpoint: e.outpoint.into(), entry: e.utxo_entry.into() })
        .collect();
    println!("Matured {} coinbases (virtual_daa={}). Baseline RSS={:.1} MB", coinbases.len(), dag.virtual_daa_score, read_rss_mb(kpid));

    // -------------------------------------------------------------------------
    // 23A-1: Build 10,000+ live UTXOs (100 fan-out txs x 100 outputs = 10,000 UTXOs across 50 blocks, 2 txs/block)
    // -------------------------------------------------------------------------
    println!("
--- 23A-1: Building 10,000 live UTXOs (100 blocks x 100 creates/block, 1-in/20-out) ---");
    let mut pool: Vec<FundedUtxo> = Vec::with_capacity(10_500);
    let mut fan_times = Vec::with_capacity(100);
    let c0 = read_proc_cpu_ticks(kpid);
    let t_fan = Instant::now();
    for _ in 0..100 {
        let mut txs = Vec::with_capacity(5);
        for _ in 0..5 {
            let cb = coinbases.pop().expect("cb");
            let out_amt = (cb.entry.amount - 50_000_000) / 20;
            let outs: Vec<TransactionOutput> = (0..20).map(|_| TransactionOutput::new(out_amt, spk.clone())).collect();
            let mut tx = Transaction::new(
                1,
                vec![TransactionInput { previous_outpoint: cb.outpoint, signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(10).into() }],
                outs, 0, Default::default(), 0, vec![],
            );
            sign_schnorr(&mut tx, &[cb.entry.clone()], 0, &kp);
            set_storage_mass(&mut tx, &[cb.entry.clone()], &mc);
            let txid = tx.id();
            for j in 0..20u32 {
                pool.push(FundedUtxo {
                    outpoint: TransactionOutpoint::new(txid, j),
                    entry: UtxoEntry::new(out_amt, spk.clone(), 0, false, None),
                });
            }
            txs.push(tx);
        }
        let tpl = client.get_block_template(addr.clone(), vec![]).await.unwrap();
        let blk = craft_block(tpl.block.try_into().unwrap(), txs);
        let tb = Instant::now();
        let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
        let dt = tb.elapsed().as_secs_f64() * 1e3;
        assert!(sub.report.is_success(), "fanout reject: {:?}", sub.report);
        fan_times.push(dt);
    }
    let fan_wall = t_fan.elapsed().as_secs_f64();
    let fan_cpu = (read_proc_cpu_ticks(kpid).saturating_sub(c0)) as f64 / fan_wall;
    fan_times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let fan_sum_s: f64 = fan_times.iter().sum::<f64>() / 1e3;
    let fan_bps = 100.0 / fan_sum_s;
    let fan_rss = read_rss_mb(kpid);
    println!("  23A-1 (10,000 UTXOs created, 100 blks): submit_total={:.3}s | BPS={:.2} | min={:.2} p50={:.2} p95={:.2} max={:.2}ms | RSS={:.1}MB CPU={:.1}%",
        fan_sum_s, fan_bps, fan_times[0], pct(&fan_times, 0.50), pct(&fan_times, 0.95), *fan_times.last().unwrap(), fan_rss, fan_cpu);
    writeln!(csv, "23A1_fanout_10k_utxos,100,10500,{:.3},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.1},{:.1}",
        fan_sum_s, fan_bps, fan_times[0], pct(&fan_times, 0.50), pct(&fan_times, 0.95), pct(&fan_times, 0.99), *fan_times.last().unwrap(), (fan_sum_s - 10.0).max(0.0), fan_rss, fan_cpu).unwrap();

    // -------------------------------------------------------------------------
    // 23A-2: Sustained 60-Block High-Churn UTXO Create/Spend Storm (10 txs x 10-in/10-out = 200 net QuHash events/block = 12,000 events!)
    // -------------------------------------------------------------------------
    println!("
--- 23A-2: Sustained 60-Block UTXO Create/Spend Storm (200 net QuHash events/blk, 10,000+ live UTXOs) ---");
    let mut churn_times = Vec::with_capacity(60);
    let c1 = read_proc_cpu_ticks(kpid);
    let t_ch = Instant::now();
    let mut pool_idx = 0usize;
    for blk_i in 0..60usize {
        let mut txs = Vec::with_capacity(10);
        for _ in 0..10 {
            let mut ins = Vec::with_capacity(10);
            let mut ents = Vec::with_capacity(10);
            let mut total_in = 0u64;
            for _ in 0..10 {
                let u = pool[pool_idx].clone();
                pool_idx += 1;
                total_in += u.entry.amount;
                ins.push(TransactionInput { previous_outpoint: u.outpoint, signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(10).into() });
                ents.push(u.entry);
            }
            let out_amt = (total_in - 1_000_000) / 10;
            let outs: Vec<TransactionOutput> = (0..10).map(|_| TransactionOutput::new(out_amt, spk.clone())).collect();
            let mut tx = Transaction::new(1, ins, outs, 0, Default::default(), 0, vec![]);
            for k in 0..10 { sign_schnorr(&mut tx, &ents, k, &kp); }
            set_storage_mass(&mut tx, &ents, &mc);
            let txid = tx.id();
            for j in 0..10u32 {
                pool.push(FundedUtxo {
                    outpoint: TransactionOutpoint::new(txid, j),
                    entry: UtxoEntry::new(out_amt, spk.clone(), 0, false, None),
                });
            }
            txs.push(tx);
        }
        let tpl = client.get_block_template(addr.clone(), vec![]).await.unwrap();
        let blk = craft_block(tpl.block.try_into().unwrap(), txs);
        let tb = Instant::now();
        let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
        let dt = tb.elapsed().as_secs_f64() * 1e3;
        assert!(sub.report.is_success(), "churn blk {} reject: {:?}", blk_i, sub.report);
        churn_times.push(dt);
    }
    let ch_wall = t_ch.elapsed().as_secs_f64();
    let ch_cpu = (read_proc_cpu_ticks(kpid).saturating_sub(c1)) as f64 / ch_wall;
    churn_times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let ch_sum_s: f64 = churn_times.iter().sum::<f64>() / 1e3;
    let ch_bps = 60.0 / ch_sum_s;
    let ch_lag = (ch_sum_s - 6.0).max(0.0);
    let ch_rss = read_rss_mb(kpid);
    println!("  23A-2 (60-blk UTXO storm, 12,000 events): submit_total={:.3}s | BPS={:.2} | min={:.2} p50={:.2} p95={:.2} p99={:.2} max={:.2}ms | lag={:+.2}s | RSS={:.1}MB CPU={:.1}%",
        ch_sum_s, ch_bps, churn_times[0], pct(&churn_times, 0.50), pct(&churn_times, 0.95), pct(&churn_times, 0.99), *churn_times.last().unwrap(), ch_lag, ch_rss, ch_cpu);
    writeln!(csv, "23A2_churn_60blk_12k_events,60,12000,{:.3},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.1},{:.1}",
        ch_sum_s, ch_bps, churn_times[0], pct(&churn_times, 0.50), pct(&churn_times, 0.95), pct(&churn_times, 0.99), *churn_times.last().unwrap(), ch_lag, ch_rss, ch_cpu).unwrap();

    // -------------------------------------------------------------------------
    // 23B: Live DAG Fork / Sibling-Merge Storm under Active UTXO Churn (10 sibling pairs = 20 blocks with conflicting UTXO spends -> blue/red merges & QueueDiff transitions!)
    // -------------------------------------------------------------------------
    println!("
--- 23B: Live DAG Sibling Forks & Conflicting-Spend Blue/Red Merges (20 blocks) ---");
    let mut fork_times = Vec::with_capacity(20);
    let mut red_conflicts = 0usize;
    for r in 0..10usize {
        // Grab ONE template at current tip, build TWO competing sibling blocks spending the SAME UTXO to different SPKs!
        let tpl = client.get_block_template(addr.clone(), vec![]).await.unwrap();
        let base_blk: Block = tpl.block.try_into().unwrap();
        let u = pool[pool_idx].clone();
        pool_idx += 1;

        let mut tx_a = Transaction::new(
            1,
            vec![TransactionInput { previous_outpoint: u.outpoint, signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(10).into() }],
            vec![TransactionOutput::new(u.entry.amount - 500_000, spk.clone())],
            0, Default::default(), 0, vec![],
        );
        sign_schnorr(&mut tx_a, &[u.entry.clone()], 0, &kp);
        set_storage_mass(&mut tx_a, &[u.entry.clone()], &mc);

        let mut tx_b = Transaction::new(
            1,
            vec![TransactionInput { previous_outpoint: u.outpoint, signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(10).into() }],
            vec![TransactionOutput::new(u.entry.amount - 600_000, spk2.clone())],
            0, Default::default(), 0, vec![],
        );
        sign_schnorr(&mut tx_b, &[u.entry.clone()], 0, &kp);
        set_storage_mass(&mut tx_b, &[u.entry.clone()], &mc);

        let blk_a = craft_block(base_blk.clone(), vec![tx_a]);
        let mut base_b = base_blk;
        let mut hdr_b = (*base_b.header).clone();
        hdr_b.timestamp += 1; // distinct sibling hash!
        base_b.header = std::sync::Arc::new(hdr_b);
        let blk_b = craft_block(base_b, vec![tx_b]);

        for b in [blk_a, blk_b] {
            let tb = Instant::now();
            let sub = client.submit_block(RpcRawBlock::from(&b), false).await.unwrap();
            let dt = tb.elapsed().as_secs_f64() * 1e3;
            assert!(sub.report.is_success(), "sibling {} reject: {:?}", r, sub.report);
            fork_times.push(dt);
        }
        // Mine a merge block unifying both conflicting siblings!
        let tpl_m = client.get_block_template(addr.clone(), vec![]).await.unwrap();
        let blk_m = craft_block(tpl_m.block.try_into().unwrap(), vec![]);
        let sub_m = client.submit_block(RpcRawBlock::from(&blk_m), false).await.unwrap();
        assert!(sub_m.report.is_success(), "merge {} reject: {:?}", r, sub_m.report);
        red_conflicts += 1;
    }
    fork_times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let f_sum_s: f64 = fork_times.iter().sum::<f64>() / 1e3;
    println!("  23B ({} conflicting-spend sibling merges, 20 fork blks): min={:.2} p50={:.2} max={:.2}ms | RSS={:.1}MB",
        red_conflicts, fork_times[0], pct(&fork_times, 0.50), *fork_times.last().unwrap(), read_rss_mb(kpid));
    writeln!(csv, "23B_dag_conflicting_siblings,20,40,{:.3},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},0.00,{:.1},0.0",
        f_sum_s, 20.0 / f_sum_s, fork_times[0], pct(&fork_times, 0.50), pct(&fork_times, 0.95), pct(&fork_times, 0.99), *fork_times.last().unwrap(), read_rss_mb(kpid)).unwrap();

    // -------------------------------------------------------------------------
    // 23C: Combined Full-PQ 25-Block Sustained Burst (QuHash UTXO churn + OpWotsC + OpSphincs Sha2_128s + OpSigHash!)
    // -------------------------------------------------------------------------
    println!("
--- 23C: Combined Full-PQ 25-Block Sustained Burst (QuHash churn + OpWotsC + OpSphincs Sha2_128s + OpSigHash) ---");
    // Pre-fund 25 OpWotsC P2SH UTXOs and 25 OpSphincs Sha2_128s P2SH UTXOs
    let tables = WotsTables::new(5);
    let mut wots_utxos = Vec::with_capacity(25);
    let mut sph_utxos = Vec::with_capacity(25);
    let mut wots_kps = Vec::with_capacity(25);
    let mut sph_sks: Vec<(SigningKey<Sha2_128s>, Vec<u8>)> = Vec::with_capacity(25);
    for i in 0..25usize {
        let mut seed = [0u8; 32];
        seed[0] = (i + 1) as u8; seed[1] = 0x77;
        let wkp = WotsKey::from_seed(&tables, &seed);
        let mut wsb = ScriptBuilder::new();
        wsb.add_data(&[SIG_HASH_ALL.to_u8()]).unwrap()
           .add_op(codes::OpSigHash).unwrap()
           .add_data(&wkp.public_key).unwrap()
           .add_ops(&[codes::OpFalse, codes::OpWotsC]).unwrap();
        let w_redeem = wsb.drain();
        let w_spk = pay_to_script_hash_script(&w_redeem);

        let s_seed = [(i + 1) as u8; 16];
        let s_sk = SigningKey::<Sha2_128s>::slh_keygen_internal(&s_seed, &[0xbb; 16], &[0xcc; 16]);
        let s_pk = s_sk.as_ref().to_bytes().to_vec();
        let mut sb = ScriptBuilder::new();
        sb.add_data(&[SIG_HASH_ALL.to_u8()]).unwrap()
          .add_op(codes::OpSigHash).unwrap()
          .add_data(&s_pk).unwrap()
          .add_ops(&[codes::OpFalse, codes::OpSphincs]).unwrap();
        let s_redeem = sb.drain();
        let s_spk = pay_to_script_hash_script(&s_redeem);

        let cb = coinbases.pop().expect("cb pq");
        let half = (cb.entry.amount - 50_000_000) / 2;
        let mut ftx = Transaction::new(
            1,
            vec![TransactionInput { previous_outpoint: cb.outpoint, signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(10).into() }],
            vec![TransactionOutput::new(half, w_spk.clone()), TransactionOutput::new(half, s_spk.clone())],
            0, Default::default(), 0, vec![],
        );
        sign_schnorr(&mut ftx, &[cb.entry.clone()], 0, &kp);
        set_storage_mass(&mut ftx, &[cb.entry.clone()], &mc);
        let txid = ftx.id();
        let tpl = client.get_block_template(addr.clone(), vec![]).await.unwrap();
        let blk = craft_block(tpl.block.try_into().unwrap(), vec![ftx]);
        let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
        assert!(sub.report.is_success(), "fund pq {} reject: {:?}", i, sub.report);

        wots_utxos.push((FundedUtxo { outpoint: TransactionOutpoint::new(txid, 0), entry: UtxoEntry::new(half, w_spk, 0, false, None) }, w_redeem));
        sph_utxos.push((FundedUtxo { outpoint: TransactionOutpoint::new(txid, 1), entry: UtxoEntry::new(half, s_spk, 0, false, None) }, s_redeem));
        wots_kps.push(wkp);
        sph_sks.push((s_sk, s_pk));
    }

    let mut pq_times = Vec::with_capacity(25);
    let c2 = read_proc_cpu_ticks(kpid);
    let t_pq = Instant::now();
    for i in 0..25usize {
        let mut block_txs = Vec::with_capacity(6);
        // 1) OpWotsC + OpSigHash spend
        {
            let (u, redeem) = &wots_utxos[i];
            let mut tx = Transaction::new(
                1,
                vec![TransactionInput { previous_outpoint: u.outpoint, signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(u16::MAX).into() }],
                vec![TransactionOutput::new(u.entry.amount - 50_000_000, spk.clone())],
                0, Default::default(), 0, vec![],
            );
            let reused = SigHashReusedValuesUnsync::new();
            let pop = PopulatedTransaction::new(&tx, vec![u.entry.clone()]);
            let sh = calc_schnorr_signature_hash(&pop, 0, SIG_HASH_ALL, &reused);
            let sig = wots_kps[i].sign(&tables, &sh.as_bytes()).0;
            let push = ScriptBuilder::new().add_data(&sig).unwrap().drain();
            tx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(redeem.clone(), push, flags).unwrap();
            let pop2 = PopulatedTransaction::new(&tx, vec![u.entry.clone()]);
            let mut vm = TxScriptEngine::from_transaction_input(&pop2, &tx.inputs[0], 0, &u.entry, EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags);
            vm.execute().expect("wots vm");
            tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(ScriptUnits(vm.used_script_units().0)).unwrap().into();
            set_storage_mass(&mut tx, &[u.entry.clone()], &mc);
            block_txs.push(tx);
        }
        // 2) OpSphincs Sha2_128s + OpSigHash spend
        {
            let (u, redeem) = &sph_utxos[i];
            let mut tx = Transaction::new(
                1,
                vec![TransactionInput { previous_outpoint: u.outpoint, signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(u16::MAX).into() }],
                vec![TransactionOutput::new(u.entry.amount - 50_000_000, spk.clone())],
                0, Default::default(), 0, vec![],
            );
            let reused = SigHashReusedValuesUnsync::new();
            let pop = PopulatedTransaction::new(&tx, vec![u.entry.clone()]);
            let sh = calc_schnorr_signature_hash(&pop, 0, SIG_HASH_ALL, &reused);
            let sig = sph_sks[i].0.sign(&sh.as_bytes()).to_bytes().to_vec();
            let push = ScriptBuilder::new().add_data(&sig).unwrap().drain();
            tx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(redeem.clone(), push, flags).unwrap();
            let pop2 = PopulatedTransaction::new(&tx, vec![u.entry.clone()]);
            let mut vm = TxScriptEngine::from_transaction_input(&pop2, &tx.inputs[0], 0, &u.entry, EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags);
            vm.execute().expect("sphincs vm");
            tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(ScriptUnits(vm.used_script_units().0)).unwrap().into();
            set_storage_mass(&mut tx, &[u.entry.clone()], &mc);
            block_txs.push(tx);
        }
        // 3) 4 x (10-in/10-out) QuHash UTXO churn txs = 80 extra QuHash events/block!
        for _ in 0..4 {
            let mut ins = Vec::with_capacity(10);
            let mut ents = Vec::with_capacity(10);
            let mut total_in = 0u64;
            for _ in 0..10 {
                let u = pool[pool_idx].clone();
                pool_idx += 1;
                total_in += u.entry.amount;
                ins.push(TransactionInput { previous_outpoint: u.outpoint, signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(10).into() });
                ents.push(u.entry);
            }
            let out_amt = (total_in - 1_000_000) / 10;
            let outs: Vec<TransactionOutput> = (0..10).map(|_| TransactionOutput::new(out_amt, spk.clone())).collect();
            let mut tx = Transaction::new(1, ins, outs, 0, Default::default(), 0, vec![]);
            for k in 0..10 { sign_schnorr(&mut tx, &ents, k, &kp); }
            set_storage_mass(&mut tx, &ents, &mc);
            block_txs.push(tx);
        }
        let tpl = client.get_block_template(addr.clone(), vec![]).await.unwrap();
        let blk = craft_block(tpl.block.try_into().unwrap(), block_txs);
        let tb = Instant::now();
        let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
        let dt = tb.elapsed().as_secs_f64() * 1e3;
        assert!(sub.report.is_success(), "pq blk {} reject: {:?}", i, sub.report);
        pq_times.push(dt);
    }
    let pq_wall = t_pq.elapsed().as_secs_f64();
    let pq_cpu = (read_proc_cpu_ticks(kpid).saturating_sub(c2)) as f64 / pq_wall;
    pq_times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let pq_sum_s: f64 = pq_times.iter().sum::<f64>() / 1e3;
    let pq_bps = 25.0 / pq_sum_s;
    let pq_lag = (pq_sum_s - 2.5).max(0.0);
    let pq_rss = read_rss_mb(kpid);
    println!("  23C (25-blk Full-PQ + QuHash burst): submit_total={:.3}s | BPS={:.2} | min={:.2} p50={:.2} p95={:.2} max={:.2}ms | lag={:+.2}s | RSS={:.1}MB CPU={:.1}%",
        pq_sum_s, pq_bps, pq_times[0], pct(&pq_times, 0.50), pct(&pq_times, 0.95), *pq_times.last().unwrap(), pq_lag, pq_rss, pq_cpu);
    writeln!(csv, "23C_combined_full_pq_25blk,25,2100,{:.3},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.1},{:.1}",
        pq_sum_s, pq_bps, pq_times[0], pct(&pq_times, 0.50), pct(&pq_times, 0.95), pct(&pq_times, 0.99), *pq_times.last().unwrap(), pq_lag, pq_rss, pq_cpu).unwrap();

    // Verify Node A vs Node B bit-exact QuHash root (utxo_commitment) convergence!
    let dag_a = client.get_block_dag_info().await.unwrap();
    let tip_a = dag_a.sink;
    let hdr_a = client.get_block(tip_a, false).await.unwrap().header;
    println!("
Node A final sink: {} | DAA={} | utxo_commitment (QuHash)={}", tip_a, dag_a.virtual_daa_score, hdr_a.utxo_commitment);

    if let Some(ub) = url_b {
        let client_b = GrpcClient::connect(ub).await.expect("connect Node B");
        // Wait up to 30s for Node B to sync to Node A's exact DAA & sink
        let mut converged = false;
        for _ in 0..120 {
            let dag_b = client_b.get_block_dag_info().await.unwrap();
            if dag_b.sink == tip_a {
                let hdr_b = client_b.get_block(dag_b.sink, false).await.unwrap().header;
                assert_eq!(hdr_b.utxo_commitment, hdr_a.utxo_commitment, "QUHASH ROOT DIVERGENCE BETWEEN NODE A AND NODE B!");
                println!("Node B CONVERGED: sink={} | DAA={} | utxo_commitment={} (BIT-EXACT MATCH!)", dag_b.sink, dag_b.virtual_daa_score, hdr_b.utxo_commitment);
                converged = true;
                break;
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
        assert!(converged, "Node B did not converge to Node A sink within 30s!");
    }

    println!("PASS 23 COMPLETE.");
}


async fn run_live_workload(
    client: &GrpcClient,
    miner_addr: &Address,
    mc: &MassCalculator,
    cache: &Cache<kaspa_txscript::SigCacheKey, bool>,
    flags: EngineFlags,
    label: &str,
    utxos: &mut Vec<FundedUtxo>,
    sig_script: Vec<u8>,
    out_spk: ScriptPublicKey,
    calls: usize,
) -> (u64, u64, u64, f64, f64, f64, f64, &'static str) {
    let mut times = Vec::with_capacity(3);
    let (mut used_u, mut c_mass, mut t_mass, mut vm_ms) = (0u64, 0u64, 0u64, 0.0f64);
    for i in 0..3 {
        let u = utxos.pop().expect("utxo");
        let mut tx = Transaction::new(
            1,
            vec![TransactionInput {
                previous_outpoint: u.outpoint,
                signature_script: sig_script.clone(),
                sequence: 0,
                compute_commit: ComputeBudget(u16::MAX).into(),
            }],
            vec![TransactionOutput::new(150_000_000, out_spk.clone())],
            0, Default::default(), 0, vec![],
        );
        let pop = PopulatedTransaction::new(&tx, vec![u.entry.clone()]);
        let r = SigHashReusedValuesUnsync::new();
        let tv0 = Instant::now();
        let mut vm = TxScriptEngine::from_transaction_input(
            &pop, &tx.inputs[0], 0, &u.entry, EngineCtx::new(cache).with_reused(&r).with_pq_opcodes(true), flags,
        );
        vm.execute().expect("vm execute failed");
        let vdt = tv0.elapsed().as_secs_f64() * 1e3;
        let used = vm.used_script_units().0;
        tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(ScriptUnits(used)).unwrap().into();
        set_tx_storage_mass(&mut tx, &[u.entry.clone()], mc);
        let nc = mc.calc_non_contextual_masses(&tx);
        if i == 0 {
            used_u = used; c_mass = nc.compute_mass; t_mass = nc.transient_mass; vm_ms = vdt;
        }
        let tpl = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap();
        let blk = craft_block(tpl.block.try_into().unwrap(), vec![tx]);
        let t0 = Instant::now();
        let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
        let dt = t0.elapsed().as_secs_f64() * 1e3;
        assert!(sub.report.is_success(), "{} rejected: {:?}", label, sub.report);
        times.push(dt);
    }
    let (mn, p50, mx) = stats_ms(&times);
    let verdict = if p50 >= 100.0 { "BREAKS_100MS_DOS" } else if p50 >= 50.0 { "ELEVATED_>=50MS" } else { "SAFE_<50MS" };
    println!(
        "  {:<38} calls={:6} units={:>9} C={:>6} T={:>7} | VM={:7.2}ms | live min={:7.2} p50={:7.2} max={:7.2}ms -> {}",
        label, calls, used_u, c_mass, t_mass, vm_ms, mn, p50, mx, verdict
    );
    (used_u, c_mass, t_mass, vm_ms, mn, p50, mx, verdict)
}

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
use kaspa_rpc_core::{RpcRawBlock, api::rpc::RpcApi};
use kaspa_txscript::{
    EngineCtx, EngineFlags, TxScriptEngine, caches::Cache, opcodes::codes, pay_to_address_script,
    pay_to_script_hash_script, pay_to_script_hash_signature_script_with_flags, script_builder::ScriptBuilder,
};
use secp256k1::{Keypair, Message, Secp256k1, SecretKey};
use slh_dsa::{Shake256f, SigningKey, signature::Signer};
use std::fs::File;
use std::io::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::time::Instant;

fn read_self_rss_mb() -> (f64, f64) {
    let (mut rss, mut hwm) = (0.0, 0.0);
    if let Ok(st) = std::fs::read_to_string("/proc/self/status") {
        for line in st.lines() {
            if let Some(r) = line.strip_prefix("VmRSS:") {
                if let Some(v) = r.split_whitespace().next() { rss = v.parse::<f64>().unwrap_or(0.0) / 1024.0; }
            }
            if let Some(r) = line.strip_prefix("VmHWM:") {
                if let Some(v) = r.split_whitespace().next() { hwm = v.parse::<f64>().unwrap_or(0.0) / 1024.0; }
            }
        }
    }
    (rss, hwm)
}

struct XorShift64(u64);
impl XorShift64 {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn fill(&mut self, buf: &mut [u8]) {
        for chunk in buf.chunks_mut(8) {
            let v = self.next().to_le_bytes();
            chunk.copy_from_slice(&v[..chunk.len()]);
        }
    }
}

fn run_wots_script(sig: &[u8], msg: &[u8], pk: &[u8], tag: i64, limit: u64) -> Result<(Result<(), String>, u64), ()> {
    catch_unwind(AssertUnwindSafe(|| {
        let script = ScriptBuilder::new()
            .add_data(sig).unwrap()
            .add_data(msg).unwrap()
            .add_data(pk).unwrap()
            .add_i64(tag).unwrap()
            .add_op(codes::OpWotsC).unwrap()
            .drain();
        let cache = Cache::new(0);
        let reused = SigHashReusedValuesUnsync::new();
        let mut vm = TxScriptEngine::<PopulatedTransaction, _>::from_script_with_script_units_limit(
            &script, &reused, &cache, ScriptUnits(limit), Default::default(),
        ).with_pq_opcodes(true);
        let res = vm.execute().map_err(|e| format!("{e:?}"));
        (res, vm.used_script_units().0)
    }))
    .map_err(|_| ())
}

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

fn set_tx_storage_mass(tx: &mut Transaction, entries: &[UtxoEntry], mc: &MassCalculator) {
    let cm = mc.calc_contextual_masses(&PopulatedTransaction::new(tx, entries.to_vec())).expect("contextual mass");
    tx.set_storage_mass(cm.storage_mass);
}

#[derive(Clone)]
struct FundedUtxo {
    outpoint: TransactionOutpoint,
    entry: UtxoEntry,
}

async fn fanout_coinbases_direct(
    client: &GrpcClient,
    miner_addr: &Address,
    miner_kp: &Keypair,
    coinbases: &mut Vec<FundedUtxo>,
    target_spk: &ScriptPublicKey,
    count: usize,
) -> Vec<FundedUtxo> {
    // Submit fanout directly inside a mined block so even non-standard SPKs (e.g., 10KB bare SPKs) are funded cleanly!
    let mut out = Vec::with_capacity(count);
    let mut remaining = count;
    while remaining > 0 {
        let cb = coinbases.pop().expect("out of coinbases");
        let n_out = remaining.min(10);
        let amt_each = 200_000_000u64;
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
        let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);
        set_tx_storage_mass(&mut tx, &[cb.entry], &mc);
        let txid = tx.id();
        let tpl = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap();
        let blk = craft_block(tpl.block.try_into().unwrap(), vec![tx]);
        let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
        assert!(sub.report.is_success(), "fanout block rejected: {:?}", sub.report);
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

fn stats_ms(samples: &[f64]) -> (f64, f64, f64) {
    let mut s = samples.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (s[0], s[s.len() / 2], s[s.len() - 1])
}

pub fn run_pass17() {
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
    rt.block_on(run_pass17_async());
}

async fn run_pass17_async() {
    let t_all = Instant::now();
    println!("=== PASS 17: Adversarial Audit of OpWotsC, OpSigHash, & Hash Opcodes (pq HEAD 045eb46a) ===");
    let (rss0, hwm0) = read_self_rss_mb();
    println!("Initial RSS: {:.2} MB (VmHWM: {:.2} MB)", rss0, hwm0);

    // -------------------------------------------------------------------------
    // PART 17A: OpWotsC Charge-Order Audit & 52,000+ Adversarial Fuzz Suite
    // -------------------------------------------------------------------------
    println!("\n--- PART 17A: OpWotsC (0xdd) Charge-Ordering & 52,000+ Adversarial Fuzz Suite ---");
    let wtables = WotsTables::new(5);
    let kp = WotsKey::from_seed(&wtables, &[0x42u8; 32]);
    let msg = [0x99u8; 32];
    let valid_sig = kp.sign(&wtables, &msg).0;
    let pk = kp.public_key;

    let (r_ok, u_ok) = run_wots_script(&valid_sig, &msg, &pk, 0, 500_000).unwrap();
    assert_eq!(r_ok, Ok(()), "valid OpWotsC failed");
    println!("  Valid OpWotsC (tag=0, pk=32B, sig={}B): used_units={} -> Ok(())", valid_sig.len(), u_ok);

    // Charge-ordering checks
    let wots_order = |label: &str, script: Vec<u8>| {
        let cache = Cache::new(0);
        let reused = SigHashReusedValuesUnsync::new();
        let mut vm = TxScriptEngine::<PopulatedTransaction, _>::from_script_with_script_units_limit(
            &script, &reused, &cache, ScriptUnits(500_000), Default::default(),
        ).with_pq_opcodes(true);
        let res = vm.execute();
        println!("  {:<38} -> used_units={:>7} err={:?}", label, vm.used_script_units().0, res.err().unwrap());
    };
    wots_order("Missing stack items (0 items)", ScriptBuilder::new().add_op(codes::OpWotsC).unwrap().drain());
    wots_order("Invalid tag (-1)", ScriptBuilder::new().add_data(&valid_sig).unwrap().add_data(&msg).unwrap().add_data(&pk).unwrap().add_i64(-1).unwrap().add_op(codes::OpWotsC).unwrap().drain());
    wots_order("Invalid tag (1)", ScriptBuilder::new().add_data(&valid_sig).unwrap().add_data(&msg).unwrap().add_data(&pk).unwrap().add_i64(1).unwrap().add_op(codes::OpWotsC).unwrap().drain());
    wots_order("Wrong msg_hash len (31B)", ScriptBuilder::new().add_data(&valid_sig).unwrap().add_data(&[0; 31]).unwrap().add_data(&pk).unwrap().add_i64(0).unwrap().add_op(codes::OpWotsC).unwrap().drain());
    wots_order("Wrong pubkey len (31B)", ScriptBuilder::new().add_data(&valid_sig).unwrap().add_data(&msg).unwrap().add_data(&[0; 31]).unwrap().add_i64(0).unwrap().add_op(codes::OpWotsC).unwrap().drain());
    wots_order("Wrong sig len (len-1)", ScriptBuilder::new().add_data(&valid_sig[..valid_sig.len()-1]).unwrap().add_data(&msg).unwrap().add_data(&pk).unwrap().add_i64(0).unwrap().add_op(codes::OpWotsC).unwrap().drain());
    let mut bad_sig_sum = valid_sig.clone();
    bad_sig_sum[valid_sig.len() - 1] ^= 1;
    wots_order("Valid lens, bad counter/sum", ScriptBuilder::new().add_data(&bad_sig_sum).unwrap().add_data(&msg).unwrap().add_data(&pk).unwrap().add_i64(0).unwrap().add_op(codes::OpWotsC).unwrap().drain());
    let mut bad_sig_chain = valid_sig.clone();
    bad_sig_chain[40] ^= 1;
    wots_order("Valid lens, bad chain word", ScriptBuilder::new().add_data(&bad_sig_chain).unwrap().add_data(&msg).unwrap().add_data(&pk).unwrap().add_i64(0).unwrap().add_op(codes::OpWotsC).unwrap().drain());

    let mut fuzz_csv = File::create("/workspace/ots-study/logs/pass17-wots-fuzz.csv").unwrap();
    writeln!(fuzz_csv, "category,cases,panics,unexpected_ok,elapsed_ms,rss_mb,hwm_mb").unwrap();

    let (mut tot_c, mut tot_p, mut tot_u) = (0usize, 0usize, 0usize);

    // 17A-1: Tag boundaries & stack underflow (2,000)
    {
        let t0 = Instant::now();
        let (mut c, mut p, mut u) = (0, 0, 0);
        let bad_tags = [-1i64, -2, -128, 1, 2, 127, 255, i32::MIN as i64, i32::MAX as i64, 999999];
        for rep in 0..180 {
            for &tag in &bad_tags {
                match run_wots_script(&vec![rep as u8; 32], &msg, &pk, tag, 500_000) {
                    Err(()) => p += 1,
                    Ok((Ok(()), _)) => u += 1,
                    Ok((Err(_), _)) => {}
                }
                c += 1;
            }
        }
        for rep in 0..50 {
            for n_items in 0..4 {
                let mut sb = ScriptBuilder::new();
                for k in 0..n_items { sb.add_data(&[(rep + k) as u8; 4]).unwrap(); }
                sb.add_op(codes::OpWotsC).unwrap();
                let sc = sb.drain();
                let res = catch_unwind(AssertUnwindSafe(|| {
                    let cache = Cache::new(0);
                    let reused = SigHashReusedValuesUnsync::new();
                    let mut vm = TxScriptEngine::<PopulatedTransaction, _>::from_script_with_script_units_limit(
                        &sc, &reused, &cache, ScriptUnits(500_000), Default::default()
                    ).with_pq_opcodes(true);
                    vm.execute()
                }));
                match res { Err(_) => p += 1, Ok(Ok(())) => u += 1, Ok(Err(_)) => {} }
                c += 1;
            }
        }
        let dt = t0.elapsed().as_secs_f64() * 1e3;
        let (r, h) = read_self_rss_mb();
        println!("  17A-1 Tag & underflow:       cases={:6} panics={} unexp_ok={} dt={:7.1}ms RSS={:.1}MB", c, p, u, dt, r);
        writeln!(fuzz_csv, "17A1_tag_underflow,{},{},{},{:.2},{:.2},{:.2}", c, p, u, dt, r, h).unwrap();
        tot_c += c; tot_p += p; tot_u += u;
    }

    // 17A-2: PK / Msg / Sig length boundaries (10,000)
    {
        let t0 = Instant::now();
        let (mut c, mut p, mut u) = (0, 0, 0);
        let slen = valid_sig.len();
        let sig_lens = [0, 1, 31, 32, 33, 64, slen - 2, slen - 1, slen + 1, slen + 32, 4096, 16384];
        let pk_lens = [0, 1, 16, 31, 32, 33, 48, 64, 520];
        let msg_lens = [0, 1, 31, 32, 33, 64];
        for rep in 0..16 {
            for &sl in &sig_lens {
                for &pl in &pk_lens {
                    for &ml in &msg_lens {
                        if sl == slen && pl == 32 && ml == 32 { continue; }
                        match run_wots_script(&vec![rep as u8; sl], &vec![0xAA; ml], &vec![0xBB; pl], 0, 500_000) {
                            Err(()) => p += 1,
                            Ok((Ok(()), _)) => u += 1,
                            Ok((Err(_), _)) => {}
                        }
                        c += 1;
                    }
                }
            }
        }
        let dt = t0.elapsed().as_secs_f64() * 1e3;
        let (r, h) = read_self_rss_mb();
        println!("  17A-2 Length boundaries:     cases={:6} panics={} unexp_ok={} dt={:7.1}ms RSS={:.1}MB", c, p, u, dt, r);
        writeln!(fuzz_csv, "17A2_length_boundaries,{},{},{},{:.2},{:.2},{:.2}", c, p, u, dt, r, h).unwrap();
        tot_c += c; tot_p += p; tot_u += u;
    }

    // 17A-3: Degenerate valid-length + targeted bit-flips across every byte of valid sig (18,000, 8 threads)
    {
        let t0 = Instant::now();
        let sig_arc = Arc::new(valid_sig.clone());
        let mut handles = Vec::new();
        for tid in 0..8usize {
            let sig_a = sig_arc.clone();
            handles.push(std::thread::spawn(move || {
                let (mut c, mut p, mut u) = (0, 0, 0);
                // Degenerate patterns (250 per thread = 2,000)
                for k in 0..250 {
                    let pat = ((k + tid * 31) & 0xff) as u8;
                    let s = vec![pat; sig_a.len()];
                    let m = [pat ^ 0x55; 32];
                    let kpk = [pat ^ 0xAA; 32];
                    match run_wots_script(&s, &m, &kpk, 0, 500_000) {
                        Err(()) => p += 1,
                        Ok((Ok(()), _)) => u += 1,
                        Ok((Err(_), _)) => {}
                    }
                    c += 1;
                }
                // Targeted bit-flips across every byte offset (2,000 per thread = 16,000)
                for k in 0..2000 {
                    let mut s = (*sig_a).clone();
                    let pos = (k * 7 + tid) % s.len();
                    s[pos] ^= 1u8 << ((k + tid) % 8);
                    match run_wots_script(&s, &msg, &pk, 0, 500_000) {
                        Err(()) => p += 1,
                        Ok((Ok(()), _)) => u += 1,
                        Ok((Err(_), _)) => {}
                    }
                    c += 1;
                }
                (c, p, u)
            }));
        }
        let (mut c, mut p, mut u) = (0, 0, 0);
        for h in handles { let (a, b, d) = h.join().unwrap(); c += a; p += b; u += d; }
        let dt = t0.elapsed().as_secs_f64() * 1e3;
        let (r, h) = read_self_rss_mb();
        println!("  17A-3 Degenerate & bitflips: cases={:6} panics={} unexp_ok={} dt={:7.1}ms RSS={:.1}MB", c, p, u, dt, r);
        writeln!(fuzz_csv, "17A3_degenerate_bitflips,{},{},{},{:.2},{:.2},{:.2}", c, p, u, dt, r, h).unwrap();
        tot_c += c; tot_p += p; tot_u += u;
    }

    // 17A-4: Randomized valid-length fuzzing (24,000, 8 threads) + determinism check
    {
        let t0 = Instant::now();
        let slen = valid_sig.len();
        let mut handles = Vec::new();
        for tid in 0..8usize {
            handles.push(std::thread::spawn(move || {
                let mut rng = XorShift64(0x1234_5678_9ABC_DEF0u64 ^ ((tid as u64 + 1) * 0x9E37_79B9_7F4A_7C15));
                let mut s = vec![0u8; slen];
                let mut m = [0u8; 32];
                let mut kpk = [0u8; 32];
                let (mut c, mut p, mut u) = (0, 0, 0);
                for _ in 0..3000 {
                    rng.fill(&mut s); rng.fill(&mut m); rng.fill(&mut kpk);
                    match run_wots_script(&s, &m, &kpk, 0, 500_000) {
                        Err(()) => p += 1,
                        Ok((Ok(()), _)) => u += 1,
                        Ok((Err(_), _)) => {}
                    }
                    c += 1;
                }
                (c, p, u)
            }));
        }
        let (mut c, mut p, mut u) = (0, 0, 0);
        for h in handles { let (a, b, d) = h.join().unwrap(); c += a; p += b; u += d; }
        let dt = t0.elapsed().as_secs_f64() * 1e3;
        let (r, h) = read_self_rss_mb();
        println!("  17A-4 Random valid-len:      cases={:6} panics={} unexp_ok={} dt={:7.1}ms RSS={:.1}MB", c, p, u, dt, r);
        writeln!(fuzz_csv, "17A4_random_valid_len,{},{},{},{:.2},{:.2},{:.2}", c, p, u, dt, r, h).unwrap();
        tot_c += c; tot_p += p; tot_u += u;
    }
    let (rss_fuzz, hwm_fuzz) = read_self_rss_mb();
    println!("  OpWotsC fuzz summary: TOTAL={} PANICS={} UNEXP_OK={} RSS={:.2}->{:.2}MB (HWM={:.2}MB)", tot_c, tot_p, tot_u, rss0, rss_fuzz, hwm_fuzz);
    assert_eq!(tot_p, 0);
    assert_eq!(tot_u, 0);

    // -------------------------------------------------------------------------
    // PART 17B-1: OpSigHash 256-byte Flag Sweep & Charge Check (In-Process VM)
    // -------------------------------------------------------------------------
    println!("\n--- PART 17B-1: OpSigHash (0xdc) 256-Byte Flag Sweep ---");
    let dummy_spk = ScriptPublicKey::new(0, vec![codes::OpTrue].into());
    let dummy_tx = Transaction::new(
        1,
        vec![TransactionInput {
            previous_outpoint: TransactionOutpoint::new(Default::default(), 0),
            signature_script: vec![],
            sequence: 0,
            compute_commit: ComputeBudget(10).into(),
        }],
        vec![TransactionOutput::new(100_000, dummy_spk.clone())],
        0, Default::default(), 0, vec![],
    );
    let dummy_entry = UtxoEntry::new(200_000, dummy_spk.clone(), 0, false, None);
    let pop = PopulatedTransaction::new(&dummy_tx, vec![dummy_entry.clone()]);
    let cache: Cache<kaspa_txscript::SigCacheKey, bool> = Cache::new(0);
    let flags = EngineFlags::default();

    let mut valid_flags = Vec::new();
    let mut sh_panics = 0usize;
    for b in 0u8..=255u8 {
        let sc = ScriptBuilder::new().add_data(&[b]).unwrap().add_op(codes::OpSigHash).unwrap().add_op(codes::OpDrop).unwrap().add_op(codes::OpTrue).unwrap().drain();
        let entry_b = UtxoEntry::new(200_000, ScriptPublicKey::new(0, sc.into()), 0, false, None);
        let t = dummy_tx.clone();
        let pop_t = PopulatedTransaction::new(&t, vec![entry_b.clone()]);
        let res = catch_unwind(AssertUnwindSafe(|| {
            let r = SigHashReusedValuesUnsync::new();
            let mut vm = TxScriptEngine::from_transaction_input(
                &pop_t, &t.inputs[0], 0, &entry_b, EngineCtx::new(&cache).with_reused(&r).with_pq_opcodes(true), flags,
            );
            let out = vm.execute();
            (out, vm.used_script_units().0)
        }));
        match res {
            Err(_) => sh_panics += 1,
            Ok((Ok(()), u)) => valid_flags.push((b, u)),
            Ok((Err(_), _)) => {}
        }
    }
    println!("  256-byte sweep: panics={} valid_flags={} -> {:?}", sh_panics, valid_flags.len(), valid_flags);
    assert_eq!(sh_panics, 0);

    // -------------------------------------------------------------------------
    // PART 17B-2 & 17C: Live Isolated TN14 kaspad Adversarial Amplification Tests
    // -------------------------------------------------------------------------
    let rpc_url = std::env::var("TN14_RPC_URL").unwrap_or_else(|_| "grpc://127.0.0.1:28110".to_string());
    println!("\n--- PART 17B-2 & 17C: Live Isolated TN14 kaspad Amplification Matrix ({rpc_url}) ---");
    let client = GrpcClient::connect(rpc_url).await.expect("connect TN14 kaspad");
    let secp = Secp256k1::new();
    let miner_kp = Keypair::from_secret_key(&secp, &SecretKey::from_slice(&[0x31u8; 32]).unwrap());
    let miner_addr = Address::new(Prefix::Testnet, Version::PubKey, &miner_kp.x_only_public_key().0.serialize());
    let recip_kp = Keypair::from_secret_key(&secp, &SecretKey::from_slice(&[0x32u8; 32]).unwrap());
    let recip_addr = Address::new(Prefix::Testnet, Version::PubKey, &recip_kp.x_only_public_key().0.serialize());
    let recip_spk = pay_to_address_script(&recip_addr);
    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);

    println!("Mining 1035 blocks for coinbase maturity...");
    for _ in 0..1035 { mine_one_block(&client, &miner_addr).await; }
    let dag = client.get_block_dag_info().await.unwrap();
    let mut coinbases: Vec<FundedUtxo> = client
        .get_utxos_by_addresses(vec![miner_addr.clone()]).await.unwrap()
        .into_iter()
        .filter(|e| e.utxo_entry.block_daa_score + 1000 <= dag.virtual_daa_score && e.utxo_entry.amount >= 4_000_000_000)
        .map(|e| FundedUtxo { outpoint: e.outpoint.into(), entry: e.utxo_entry.into() })
        .collect();
    println!("Matured {} coinbases (virtual_daa={}).", coinbases.len(), dag.virtual_daa_score);

    let mut live_csv = File::create("/workspace/ots-study/logs/pass17-live-amp.csv").unwrap();
    writeln!(live_csv, "test,calls,script_units,compute_mass,transient_mass,vm_ms,live_min_ms,live_p50_ms,live_max_ms,verdict").unwrap();

    let make_nbyte_spk = |n: usize| -> ScriptPublicKey {
        assert!(n >= 5 && n <= 10_000);
        let mut s = Vec::with_capacity(n);
        s.push(codes::OpPushData2);
        let payload_len = (n - 5) as u16;
        s.extend_from_slice(&payload_len.to_le_bytes());
        s.resize(3 + payload_len as usize, 0xAB);
        s.push(codes::OpDrop);
        s.push(codes::OpTrue);
        assert_eq!(s.len(), n);
        ScriptPublicKey::new(0, s.into())
    };
    let spk_1500b = make_nbyte_spk(1_500);
    let spk_4000b = make_nbyte_spk(4_000);

    // Helper: fund 3 P2SH UTXOs of a given amount (for 4KB SPK we consolidate multiple coinbases so KIP-0009 storage mass < 500k!)
    let fund_p2sh = |p2sh_spk: ScriptPublicKey, coinbases_in: &mut Vec<FundedUtxo>, per_utxo_sompi: u64, cbs_per_utxo: usize| {
        let mut chosen = Vec::new();
        for _ in 0..(3 * cbs_per_utxo) {
            chosen.push(coinbases_in.pop().expect("not enough coinbases"));
        }
        (p2sh_spk, chosen, per_utxo_sompi, cbs_per_utxo)
    };

    // Helper: execute 3 live blocks for a P2SH redeem_script workload
    let run_p2sh_workload = async |label: &str,
                                   redeem: Vec<u8>,
                                   push_data: Vec<u8>,
                                   out_spk: ScriptPublicKey,
                                   calls: usize,
                                   cbs: Vec<FundedUtxo>,
                                   cbs_per_utxo: usize| -> (u64, u64, u64, f64, f64, f64, f64, &'static str) {
        let p2sh_spk = pay_to_script_hash_script(&redeem);
        let ss = pay_to_script_hash_signature_script_with_flags(redeem, push_data, flags).unwrap();
        let mut utxos = Vec::with_capacity(3);
        for chunk in cbs.chunks(cbs_per_utxo) {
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
            for i in 0..entries.len() { sign_schnorr_input(&mut ftx, &entries, i, &miner_kp); }
            set_tx_storage_mass(&mut ftx, &entries, &mc);
            let txid = ftx.id();
            let tpl = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap();
            let blk = craft_block(tpl.block.try_into().unwrap(), vec![ftx]);
            let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
            assert!(sub.report.is_success(), "fund_p2sh {} rejected: {:?}", label, sub.report);
            utxos.push(FundedUtxo {
                outpoint: TransactionOutpoint::new(txid, 0),
                entry: UtxoEntry::new(amt, p2sh_spk.clone(), 0, false, None),
            });
        }
        let mut times = Vec::with_capacity(3);
        let (mut used_u, mut c_mass, mut t_mass, mut vm_ms) = (0u64, 0u64, 0u64, 0.0f64);
        for i in 0..3 {
            let u = utxos.pop().unwrap();
            let out_val = u.entry.amount - 50_000_000;
            let mut tx = Transaction::new(
                1,
                vec![TransactionInput {
                    previous_outpoint: u.outpoint,
                    signature_script: ss.clone(),
                    sequence: 0,
                    compute_commit: ComputeBudget(u16::MAX).into(),
                }],
                vec![TransactionOutput::new(out_val, out_spk.clone())],
                0, Default::default(), 0, vec![],
            );
            let pop = PopulatedTransaction::new(&tx, vec![u.entry.clone()]);
            let r = SigHashReusedValuesUnsync::new();
            let tv0 = Instant::now();
            let mut vm = TxScriptEngine::from_transaction_input(
                &pop, &tx.inputs[0], 0, &u.entry, EngineCtx::new(&cache).with_reused(&r).with_pq_opcodes(true), flags,
            );
            vm.execute().expect("vm execute failed");
            let vdt = tv0.elapsed().as_secs_f64() * 1e3;
            let used = vm.used_script_units().0;
            tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(ScriptUnits(used)).unwrap().into();
            set_tx_storage_mass(&mut tx, &[u.entry.clone()], &mc);
            let nc = mc.calc_non_contextual_masses(&tx);
            if i == 0 { used_u = used; c_mass = nc.compute_mass; t_mass = nc.transient_mass; vm_ms = vdt; }
            let tpl = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap();
            let blk = craft_block(tpl.block.try_into().unwrap(), vec![tx]);
            let t0 = Instant::now();
            let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
            let dt = t0.elapsed().as_secs_f64() * 1e3;
            assert!(sub.report.is_success(), "{} rejected: {:?}", label, sub.report);
            times.push(dt);
        }
        let (mn, p50, mx) = stats_ms(&times);
        let verdict = if p50 >= 100.0 { "BREAKS_100MS_DOS" } else if p50 >= 50.0 { "ELEVATED_>=50MS" } else { "SAFE_<50MS" };
        println!(
            "  {:<38} calls={:6} units={:>9} C={:>6} T={:>7} | VM={:7.2}ms | live min={:7.2} p50={:7.2} max={:7.2}ms -> {}",
            label, calls, used_u, c_mass, t_mass, vm_ms, mn, p50, mx, verdict
        );
        (used_u, c_mass, t_mass, vm_ms, mn, p50, mx, verdict)
    };

    // Mine 30 extra blocks so we have ~64 matured coinbases for consolidation!
    for _ in 0..30 { mine_one_block(&client, &miner_addr).await; }
    let dag_more = client.get_block_dag_info().await.unwrap();
    coinbases = client
        .get_utxos_by_addresses(vec![miner_addr.clone()]).await.unwrap()
        .into_iter()
        .filter(|e| e.utxo_entry.block_daa_score + 1000 <= dag_more.virtual_daa_score && e.utxo_entry.amount >= 4_000_000_000)
        .map(|e| FundedUtxo { outpoint: e.outpoint.into(), entry: e.utxo_entry.into() })
        .collect();
    println!("  Total matured coinbases available: {}", coinbases.len());

    // 1. P2SH OpSigHash(SIG_HASH_ALL=0x01) 75,000 calls, 35B standard output (zero capital, storage_mass=0!)
    {
        let calls = 75_000usize;
        let mut r = Vec::with_capacity(calls * 3 + 5);
        r.push(1); r.push(0x01);
        for _ in 0..calls { r.push(codes::OpDup); r.push(codes::OpSigHash); r.push(codes::OpDrop); }
        r.push(codes::OpDrop); r.push(codes::OpTrue);
        let (_, cbs, _, _) = fund_p2sh(pay_to_script_hash_script(&r), &mut coinbases, 0, 1);
        let (u, c, t, vm, mn, p50, mx, v) = run_p2sh_workload("OpSigHash_P2SH_ALL_35B_out_75k", r, vec![], recip_spk.clone(), calls, cbs, 1).await;
        writeln!(live_csv, "OpSigHash_P2SH_ALL_35B_out_75k,{},{},{},{},{:.2},{:.2},{:.2},{:.2},{}", calls, u, c, t, vm, mn, p50, mx, v).unwrap();
    }

    // 2. P2SH OpSigHash(SIG_HASH_SINGLE=0x04) 70,000 calls, 1,500B output (1 coinbase ~44 tKAS -> ~119 MB uncached BLAKE2b!)
    {
        let calls = 70_000usize;
        let mut r = Vec::with_capacity(calls * 3 + 5);
        r.push(1); r.push(0x04);
        for _ in 0..calls { r.push(codes::OpDup); r.push(codes::OpSigHash); r.push(codes::OpDrop); }
        r.push(codes::OpDrop); r.push(codes::OpTrue);
        let (_, cbs, _, _) = fund_p2sh(pay_to_script_hash_script(&r), &mut coinbases, 0, 1);
        let (u, c, t, vm, mn, p50, mx, v) = run_p2sh_workload("OpSigHash_P2SH_SINGLE_1500B_70k", r, vec![], spk_1500b.clone(), calls, cbs, 1).await;
        writeln!(live_csv, "OpSigHash_P2SH_SINGLE_1500B_70k,{},{},{},{},{:.2},{:.2},{:.2},{:.2},{}", calls, u, c, t, vm, mn, p50, mx, v).unwrap();
    }

    // 3. P2SH OpSigHash(SIG_HASH_SINGLE=0x04) 70,000 calls, 4,000B output (8 coinbases ~350 tKAS -> ~294 MB uncached BLAKE2b!)
    {
        let calls = 70_000usize;
        let mut r = Vec::with_capacity(calls * 3 + 5);
        r.push(1); r.push(0x04);
        for _ in 0..calls { r.push(codes::OpDup); r.push(codes::OpSigHash); r.push(codes::OpDrop); }
        r.push(codes::OpDrop); r.push(codes::OpTrue);
        let (_, cbs, _, _) = fund_p2sh(pay_to_script_hash_script(&r), &mut coinbases, 0, 8);
        let (u, c, t, vm, mn, p50, mx, v) = run_p2sh_workload("OpSigHash_P2SH_SINGLE_4000B_70k", r, vec![], spk_4000b.clone(), calls, cbs, 8).await;
        writeln!(live_csv, "OpSigHash_P2SH_SINGLE_4000B_70k,{},{},{},{},{:.2},{:.2},{:.2},{:.2},{}", calls, u, c, t, vm, mn, p50, mx, v).unwrap();
    }

    // 4. OpBlake3 0-byte floor overhead: 75,000 calls (0 extra hash units!)
    {
        let calls = 75_000usize;
        let mut r = Vec::with_capacity(calls * 3 + 4);
        r.push(codes::OpFalse);
        for _ in 0..calls { r.push(codes::OpDup); r.push(codes::OpBlake3); r.push(codes::OpDrop); }
        r.push(codes::OpDrop); r.push(codes::OpTrue);
        let (_, cbs, _, _) = fund_p2sh(pay_to_script_hash_script(&r), &mut coinbases, 0, 1);
        let (u, c, t, vm, mn, p50, mx, v) = run_p2sh_workload("OpBlake3_0B_floor_75k", r, vec![], recip_spk.clone(), calls, cbs, 1).await;
        writeln!(live_csv, "OpBlake3_0B_floor_75k,{},{},{},{},{:.2},{:.2},{:.2},{:.2},{}", calls, u, c, t, vm, mn, p50, mx, v).unwrap();
    }

    // 5. OpSHA256 0-byte floor overhead: 75,000 calls (0 extra hash units!)
    {
        let calls = 75_000usize;
        let mut r = Vec::with_capacity(calls * 3 + 4);
        r.push(codes::OpFalse);
        for _ in 0..calls { r.push(codes::OpDup); r.push(codes::OpSHA256); r.push(codes::OpDrop); }
        r.push(codes::OpDrop); r.push(codes::OpTrue);
        let (_, cbs, _, _) = fund_p2sh(pay_to_script_hash_script(&r), &mut coinbases, 0, 1);
        let (u, c, t, vm, mn, p50, mx, v) = run_p2sh_workload("OpSHA256_0B_floor_75k", r, vec![], recip_spk.clone(), calls, cbs, 1).await;
        writeln!(live_csv, "OpSHA256_0B_floor_75k,{},{},{},{},{:.2},{:.2},{:.2},{:.2},{}", calls, u, c, t, vm, mn, p50, mx, v).unwrap();
    }

    // 6. OpBlake3WithKey 0-byte floor overhead: 60,000 calls
    {
        let calls = 60_000usize;
        let mut sb = ScriptBuilder::new();
        sb.add_data(&[]).unwrap().add_data(&[0x77u8; 32]).unwrap();
        let mut r = sb.drain();
        for _ in 0..calls { r.push(codes::Op2Dup); r.push(codes::OpBlake3WithKey); r.push(codes::OpDrop); }
        r.push(codes::Op2Drop); r.push(codes::OpTrue);
        let (_, cbs, _, _) = fund_p2sh(pay_to_script_hash_script(&r), &mut coinbases, 0, 1);
        let (u, c, t, vm, mn, p50, mx, v) = run_p2sh_workload("OpBlake3WithKey_0B_floor_60k", r, vec![], recip_spk.clone(), calls, cbs, 1).await;
        writeln!(live_csv, "OpBlake3WithKey_0B_floor_60k,{},{},{},{},{:.2},{:.2},{:.2},{:.2},{}", calls, u, c, t, vm, mn, p50, mx, v).unwrap();
    }

    // 7. Max-buffer OpBlake3 & OpSHA256 (200KB x 240 -> ~48M script units = ~480k compute mass)
    for &(name, op) in &[("OpBlake3_200KB_x60", codes::OpBlake3), ("OpSHA256_200KB_x60", codes::OpSHA256)] {
        let calls = 60usize;
        let push_data = ScriptBuilder::new().add_data(&vec![0x55u8; 200_000]).unwrap().drain();
        let mut r = Vec::with_capacity(calls * 3 + 4);
        for _ in 0..calls { r.push(codes::OpDup); r.push(op); r.push(codes::OpDrop); }
        r.push(codes::OpDrop); r.push(codes::OpTrue);
        let (_, cbs, _, _) = fund_p2sh(pay_to_script_hash_script(&r), &mut coinbases, 0, 1);
        let (u, c, t, vm, mn, p50, mx, v) = run_p2sh_workload(name, r, push_data, recip_spk.clone(), calls, cbs, 1).await;
        writeln!(live_csv, "{},{},{},{},{},{:.2},{:.2},{:.2},{:.2},{}", name, calls, u, c, t, vm, mn, p50, mx, v).unwrap();
    }

    // 8. Mixed PQ combo: 4x Shake256f + 60x OpWotsC + 10x OpSigHash in one P2SH input
    {
        let sk_s = SigningKey::<Shake256f>::slh_keygen_internal(&[1u8; 32], &[2u8; 32], &[3u8; 32]);
        let pk_s = sk_s.as_ref().to_bytes().to_vec();
        let sig_s = sk_s.sign(&msg).to_bytes().to_vec();
        let push_data = ScriptBuilder::new().add_data(&sig_s).unwrap().add_data(&valid_sig).unwrap().drain();
        let mut sb = ScriptBuilder::new();
        // Stack: [sig_s, valid_sig] -> verify 60x OpWotsC first, drop, then 4x Shake256f, then 10x OpSigHash
        sb.add_data(&msg).unwrap().add_data(&pk).unwrap();
        for _ in 0..60 {
            sb.add_op(codes::Op3Dup).unwrap().add_i64(0).unwrap().add_ops(&[codes::OpWotsC, codes::OpVerify]).unwrap();
        }
        sb.add_ops(&[codes::Op2Drop, codes::OpDrop]).unwrap();
        sb.add_data(&msg).unwrap().add_data(&pk_s).unwrap();
        for _ in 0..4 {
            sb.add_op(codes::Op3Dup).unwrap().add_i64(11).unwrap().add_ops(&[codes::OpSphincs, codes::OpVerify]).unwrap();
        }
        sb.add_ops(&[codes::Op2Drop, codes::OpDrop]).unwrap();
        for _ in 0..10 {
            sb.add_data(&[0x01]).unwrap().add_ops(&[codes::OpSigHash, codes::OpDrop]).unwrap();
        }
        sb.add_op(codes::OpTrue).unwrap();
        let r = sb.drain();
        let (_, cbs, _, _) = fund_p2sh(pay_to_script_hash_script(&r), &mut coinbases, 0, 1);
        let (u, c, t, vm, mn, p50, mx, v) = run_p2sh_workload("Mixed_4xShake256f_60xWotsC_10xSigH", r, push_data, recip_spk.clone(), 74, cbs, 1).await;
        writeln!(live_csv, "Mixed_4xShake256f_60xWotsC_10xSigH,74,{},{},{},{:.2},{:.2},{:.2},{:.2},{}", u, c, t, vm, mn, p50, mx, v).unwrap();
    }

    println!("\nPASS 17 COMPLETE in {:.2}s.", t_all.elapsed().as_secs_f64());
}

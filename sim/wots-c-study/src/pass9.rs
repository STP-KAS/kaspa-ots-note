use crate::wots::{WotsKey, WotsTables};
use kaspa_addresses::{Address, Prefix, Version};
use kaspa_consensus_core::{
    config::params::TESTNET14_PARAMS,
    hashing::{
        sighash::{SigHashReusedValuesUnsync, calc_schnorr_signature_hash},
        sighash_type::SIG_HASH_ALL,
    },
    mass::{ComputeBudget, MassCalculator, ScriptUnits},
    tx::{
        PopulatedTransaction, Transaction, TransactionId, TransactionInput, TransactionOutpoint, TransactionOutput, UtxoEntry,
    },
};
use kaspa_txscript::{
    EngineCtx, EngineFlags, TxScriptEngine, caches::Cache, opcodes::codes, pay_to_address_script,
    pay_to_script_hash_script, pay_to_script_hash_signature_script_with_flags, script_builder::ScriptBuilder,
};
use rayon::prelude::*;
use secp256k1::{Keypair, Secp256k1, SecretKey};
use slh_dsa::{
    ParameterSet, Sha2_128f, Sha2_128s, Sha2_192f, Sha2_192s, Sha2_256f, Sha2_256s, Shake128f, Shake128s, Shake192f,
    Shake192s, Shake256f, Shake256s, SigningKey,
    signature::{Signer, Verifier},
};
use std::fs::File;
use std::hint::black_box;
use std::io::Write;
use std::time::Instant;

fn outpoint(idx: u32, nonce: u32) -> TransactionOutpoint {
    let mut b = [0u8; 32];
    b[..4].copy_from_slice(&nonce.to_le_bytes());
    b[4..8].copy_from_slice(&idx.to_le_bytes());
    TransactionOutpoint::new(TransactionId::from_bytes(b), idx)
}

fn schnorr_kp(seed: u32) -> Keypair {
    let secp = Secp256k1::new();
    let mut b = [0u8; 32];
    b[..4].copy_from_slice(&seed.to_le_bytes());
    b[4] = 5;
    Keypair::from_secret_key(&secp, &SecretKey::from_slice(&b).unwrap())
}

struct SphincsRow {
    tag: u8,
    name: &'static str,
    pk_len: usize,
    sig_len: usize,
    direct_med_us: f64,
    vm_med_us: f64,
    vm_p99_us: f64,
    honest_c: u64,
    honest_t: u64,
    honest_txs_blk: usize,
    honest_1thr_ms: f64,
    honest_8core_ms: f64,
    adv_checks: usize,
    adv_c: u64,
    adv_t: u64,
    adv_1thr_ms: f64,
    adv_8core_ms: f64,
    eq_units_25ms: u64,
}

fn bench_param<P: ParameterSet>(tag: u8, name: &'static str, n: usize, mc: &MassCalculator) -> SphincsRow {
    let flags = EngineFlags::default();
    let cache = Cache::new(0);
    let msg = [0x42u8; 32];

    // Keygen with fixed deterministic seed bytes
        let sk_seed = vec![0x11u8; n];
    let sk_prf = vec![0x22u8; n];
    let pk_seed = vec![0x33u8; n];
    let sk = SigningKey::<P>::slh_keygen_internal(&sk_seed, &sk_prf, &pk_seed);
    let vk = sk.as_ref();
    let pk_bytes = vk.to_bytes();
    let sig_obj = sk.sign(&msg);
    let sig_bytes = sig_obj.to_bytes();
    let pk_len = pk_bytes.len();
    let sig_len = sig_bytes.len();

    // 1. Direct verification latency
    let iters = if name.contains("Shake") && name.ends_with('f') { 15 } else if name.contains("Shake") { 25 } else { 40 };
    for _ in 0..3 {
        black_box(vk.verify(&msg, &sig_obj).unwrap());
    }
    let mut d_us = Vec::with_capacity(iters);
    for _ in 0..iters {
        let t0 = Instant::now();
        black_box(vk.verify(black_box(&msg), black_box(&sig_obj)).unwrap());
        d_us.push(t0.elapsed().as_secs_f64() * 1e6);
    }
    d_us.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let direct_med_us = d_us[iters / 2];

    // 2. VM OpSphincs latency
    let vm_script = ScriptBuilder::new()
        .add_data(&sig_bytes).unwrap()
        .add_data(&msg).unwrap()
        .add_data(&pk_bytes).unwrap()
        .add_i64(tag as i64).unwrap()
        .add_op(codes::OpSphincs).unwrap()
        .drain();
    let reused = SigHashReusedValuesUnsync::new();
    for _ in 0..2 {
        let mut vm = TxScriptEngine::<PopulatedTransaction<'_>, _>::from_script_with_script_units_limit(
            &vm_script, &reused, &cache, ScriptUnits(300_000), flags
        ).with_pq_opcodes(true);
        black_box(vm.execute().unwrap());
    }
    let mut v_us = Vec::with_capacity(iters);
    for _ in 0..iters {
        let t0 = Instant::now();
        let mut vm = TxScriptEngine::<PopulatedTransaction<'_>, _>::from_script_with_script_units_limit(
            &vm_script, &reused, &cache, ScriptUnits(300_000), flags
        ).with_pq_opcodes(true);
        black_box(vm.execute().unwrap());
        v_us.push(t0.elapsed().as_secs_f64() * 1e6);
    }
    v_us.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let vm_med_us = v_us[iters / 2];
    let vm_p99_us = v_us[iters - 1];

    // 3. Honest 1-in/2-out P2SH block capacity & 1-thread / 8-core validation
    let redeem = ScriptBuilder::new()
        .add_data(&[SIG_HASH_ALL.to_u8()]).unwrap()
        .add_op(codes::OpSigHash).unwrap()
        .add_data(&pk_bytes).unwrap()
        .add_i64(tag as i64).unwrap()
        .add_op(codes::OpSphincs).unwrap()
        .drain();
    let u0 = UtxoEntry::new(10_000_000_000, pay_to_script_hash_script(&redeem), 0, false, None);
    let a1 = Address::new(Prefix::Mainnet, Version::PubKey, &schnorr_kp(100 + tag as u32).x_only_public_key().0.serialize());
    let a2 = Address::new(Prefix::Mainnet, Version::PubKey, &schnorr_kp(200 + tag as u32).x_only_public_key().0.serialize());
    let mut tx = Transaction::new(
        1,
        vec![TransactionInput { previous_outpoint: outpoint(0, 100 + tag as u32), signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(25).into() }],
        vec![
            TransactionOutput::new(5_000_000_000, pay_to_address_script(&a1)),
            TransactionOutput::new(4_999_990_000, pay_to_address_script(&a2)),
        ],
        0, Default::default(), 0, vec![],
    );
    let pop = PopulatedTransaction::new(&tx, vec![u0.clone()]);
    let sh = calc_schnorr_signature_hash(&pop, 0, SIG_HASH_ALL, &reused);
    let tx_sig = sk.sign(&sh.as_bytes()).to_bytes();
    let push = ScriptBuilder::new().add_data(&tx_sig).unwrap().drain();
    tx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(redeem, push, flags).unwrap();
    let pop2 = PopulatedTransaction::new(&tx, vec![u0.clone()]);
    let mut vm = TxScriptEngine::from_transaction_input(
        &pop2, &tx.inputs[0], 0, &u0, EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags
    );
    vm.execute().unwrap();
    tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(vm.used_script_units()).unwrap().into();
    let nc = mc.calc_non_contextual_masses(&tx);
    let honest_txs_blk = ((500_000 / nc.compute_mass).min(1_000_000 / nc.transient_mass)) as usize;

    let t0 = Instant::now();
    for _ in 0..honest_txs_blk {
        let p = PopulatedTransaction::new(&tx, vec![u0.clone()]);
        let r = SigHashReusedValuesUnsync::new();
        let mut v = TxScriptEngine::from_transaction_input(
            &p, &tx.inputs[0], 0, &u0, EngineCtx::new(&cache).with_reused(&r).with_pq_opcodes(true), flags
        );
        black_box(v.execute().unwrap());
    }
    let honest_1thr_ms = t0.elapsed().as_secs_f64() * 1e3;

    let t1 = Instant::now();
    (0..honest_txs_blk).into_par_iter().for_each(|_| {
        let lc = Cache::new(0);
        let p = PopulatedTransaction::new(&tx, vec![u0.clone()]);
        let r = SigHashReusedValuesUnsync::new();
        let mut v = TxScriptEngine::from_transaction_input(
            &p, &tx.inputs[0], 0, &u0, EngineCtx::new(&lc).with_reused(&r).with_pq_opcodes(true), flags
        );
        black_box(v.execute().unwrap());
    });
    let honest_8core_ms = t1.elapsed().as_secs_f64() * 1e3;

    // 4. Worst-case 1-input consensus-valid block (<= 500k compute, <= 1M transient) via exact unit measurement
    // Compute exact per-check script units from a 2-check vs 1-check calibration so we don't spend 30s binary-searching slow Shake256f!
    let make_n_check = |checks: usize| -> (Transaction, UtxoEntry) {
        let mut rb = ScriptBuilder::new();
        rb.add_data(&msg).unwrap().add_data(&pk_bytes).unwrap();
        for _ in 0..checks - 1 {
            rb.add_ops(&[codes::Op3Dup]).unwrap();
            rb.add_i64(tag as i64).unwrap();
            rb.add_ops(&[codes::OpSphincs, codes::OpVerify]).unwrap();
        }
        rb.add_i64(tag as i64).unwrap();
        rb.add_op(codes::OpSphincs).unwrap();
        let r = rb.drain();
        let u = UtxoEntry::new(10_000_000_000, pay_to_script_hash_script(&r), 0, false, None);
        let psh = ScriptBuilder::new().add_data(&sig_bytes).unwrap().drain();
        let ss = pay_to_script_hash_signature_script_with_flags(r, psh, flags).unwrap();
        let ao = Address::new(Prefix::Mainnet, Version::PubKey, &schnorr_kp(300 + tag as u32).x_only_public_key().0.serialize());
        let t = Transaction::new(
            1,
            vec![TransactionInput { previous_outpoint: outpoint(0, 300 + tag as u32), signature_script: ss, sequence: 0, compute_commit: ComputeBudget(u16::MAX).into() }],
            vec![TransactionOutput::new(9_999_990_000, pay_to_address_script(&ao))],
            0, Default::default(), 0, vec![],
        );
        (t, u)
    };

    let measure_units = |checks: usize| -> (u64, Transaction, UtxoEntry) {
        let (mut t, u) = make_n_check(checks);
        let p = PopulatedTransaction::new(&t, vec![u.clone()]);
        let r = SigHashReusedValuesUnsync::new();
        let mut v = TxScriptEngine::from_transaction_input(
            &p, &t.inputs[0], 0, &u, EngineCtx::new(&cache).with_reused(&r).with_pq_opcodes(true), flags
        );
        v.execute().unwrap();
        let u_val = v.used_script_units();
        t.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(u_val).unwrap().into();
        (u_val.0, t, u)
    };

    let (u1, _, _) = measure_units(1);
    let (u2, _, _) = measure_units(2);
    let delta_u = u2 - u1; // exact script units per additional check (incl. Op3Dup data-size cost!)
    // Solve: base_c + ((u1 + (N-1)*delta_u) / 10000) * 100 <= 500_000
    let approx_n = ((495_000u64 * 100) / delta_u) as usize;
    let mut adv_checks = approx_n.max(1);
    // Fine-tune upward/downward using exact formula (1 or 2 evals!)
    let (mut best_tx, mut best_u, mut best_nc) = {
        let (_, t, u) = measure_units(adv_checks);
        let c = mc.calc_non_contextual_masses(&t);
        (t, u, c)
    };
    while best_nc.compute_mass > 500_000 || best_nc.transient_mass > 1_000_000 {
        adv_checks -= 1;
        let (_, t, u) = measure_units(adv_checks);
        let c = mc.calc_non_contextual_masses(&t);
        best_tx = t;
        best_u = u;
        best_nc = c;
    }
    loop {
        let cand = adv_checks + 1;
        // Quick exact estimate of units for cand: u1 + (cand - 1) * delta_u
        let est_u = ScriptUnits(u1 + (cand as u64 - 1) * delta_u);
        let (mut t, u) = make_n_check(cand);
        t.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(est_u).unwrap().into();
        let c = mc.calc_non_contextual_masses(&t);
        if c.compute_mass <= 500_000 && c.transient_mass <= 1_000_000 {
            let (_, tv, uv) = measure_units(cand);
            let cv = mc.calc_non_contextual_masses(&tv);
            if cv.compute_mass <= 500_000 && cv.transient_mass <= 1_000_000 {
                adv_checks = cand;
                best_tx = tv;
                best_u = uv;
                best_nc = cv;
                continue;
            }
        }
        break;
    }

    // Time the exact worst-case 1-input block (single-threaded; 1 input cannot parallelize across cores, so 8-core == 1-thread!)
    let t2 = Instant::now();
    let p_adv = PopulatedTransaction::new(&best_tx, vec![best_u.clone()]);
    let r_adv = SigHashReusedValuesUnsync::new();
    let mut v_adv = TxScriptEngine::from_transaction_input(
        &p_adv, &best_tx.inputs[0], 0, &best_u, EngineCtx::new(&cache).with_reused(&r_adv).with_pq_opcodes(true), flags
    );
    black_box(v_adv.execute().unwrap());
    let adv_1thr_ms = t2.elapsed().as_secs_f64() * 1e3;
    let adv_8core_ms = adv_1thr_ms; // 1 input cannot split across cores

    // Equalized script units to match OpWotsC's 25.0 ms worst-case 1-input block:
    // At 50,000,000 script units per block (500,000 compute mass * 100 units/gram),
    // target_checks = 25,000 us / vm_med_us -> eq_units = 50_000_000 / target_checks = 2,000 * vm_med_us
    let eq_units_25ms = (2_000.0 * vm_med_us).round() as u64;

    SphincsRow {
        tag,
        name,
        pk_len,
        sig_len,
        direct_med_us,
        vm_med_us,
        vm_p99_us,
        honest_c: nc.compute_mass,
        honest_t: nc.transient_mass,
        honest_txs_blk,
        honest_1thr_ms,
        honest_8core_ms,
        adv_checks,
        adv_c: best_nc.compute_mass,
        adv_t: best_nc.transient_mass,
        adv_1thr_ms,
        adv_8core_ms,
        eq_units_25ms,
    }
}

pub fn run_pass9() {
    println!("=== PASS 9: COMPLETE OpSphincs (0xdb) 12-PARAMETER-SET PRICING & CPU-DOS MATRIX ===");
    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);

    let rows = vec![
        bench_param::<Sha2_128s>(0x00, "Sha2_128s", 16, &mc),
        bench_param::<Shake128s>(0x01, "Shake128s", 16, &mc),
        bench_param::<Sha2_128f>(0x02, "Sha2_128f", 16, &mc),
        bench_param::<Shake128f>(0x03, "Shake128f", 16, &mc),
        bench_param::<Sha2_192s>(0x04, "Sha2_192s", 24, &mc),
        bench_param::<Shake192s>(0x05, "Shake192s", 24, &mc),
        bench_param::<Sha2_192f>(0x06, "Sha2_192f", 24, &mc),
        bench_param::<Shake192f>(0x07, "Shake192f", 24, &mc),
        bench_param::<Sha2_256s>(0x08, "Sha2_256s", 32, &mc),
        bench_param::<Shake256s>(0x09, "Shake256s", 32, &mc),
        bench_param::<Sha2_256f>(0x0a, "Sha2_256f", 32, &mc),
        bench_param::<Shake256f>(0x0b, "Shake256f", 32, &mc),
    ];

    println!("  tag  | name      | pk | sig_B | direct_us | vm_med_us | vm_p99_us | hon_txs | hon_1t_ms | hon_8c_ms | adv_chk | adv_C  | adv_1t_ms | vs_100ms | eq_units(25ms)");
    let mut csv = File::create("/workspace/ots-study/logs/pass9-sphincs-matrix.csv").ok();
    if let Some(f) = csv.as_mut() {
        let _ = writeln!(f, "tag,name,pk_bytes,sig_bytes,direct_med_us,vm_med_us,vm_p99_us,honest_c,honest_t,honest_txs_blk,honest_1thr_ms,honest_8core_ms,adv_checks,adv_c,adv_t,adv_1thr_ms,ratio_100ms,eq_units_25ms");
    }
    for r in &rows {
        let ratio = r.adv_1thr_ms / 100.0;
        println!(
            "  0x{:02x} | {:<9} | {:2} | {:5} | {:9.1} | {:9.1} | {:9.1} | {:7} | {:9.2} | {:9.2} | {:7} | {:6} | {:9.2} | {:6.2}x  | {:14}",
            r.tag, r.name, r.pk_len, r.sig_len, r.direct_med_us, r.vm_med_us, r.vm_p99_us,
            r.honest_txs_blk, r.honest_1thr_ms, r.honest_8core_ms,
            r.adv_checks, r.adv_c, r.adv_1thr_ms, ratio, r.eq_units_25ms
        );
        if let Some(f) = csv.as_mut() {
            let _ = writeln!(
                f, "0x{:02x},{},{},{},{:.2},{:.2},{:.2},{},{},{},{:.2},{:.2},{},{},{},{:.2},{:.3},{}",
                r.tag, r.name, r.pk_len, r.sig_len, r.direct_med_us, r.vm_med_us, r.vm_p99_us,
                r.honest_c, r.honest_t, r.honest_txs_blk, r.honest_1thr_ms, r.honest_8core_ms,
                r.adv_checks, r.adv_c, r.adv_t, r.adv_1thr_ms, ratio, r.eq_units_25ms
            );
        }
    }

    // Reference baseline: OpWotsC (0xdd, w=32, 139,000 units)
    let tables = WotsTables::new(5);
    let wk = WotsKey::from_seed(&tables, &[0x5a; 32]);
    let (wsig, _, _) = wk.sign(&tables, &[0x42; 32]);
    let _ = wsig;
    println!("  ---- | --------- | -- | ----- | --------- | --------- | --------- | ------- | --------- | --------- | ------- | ------ | --------- | -------- | --------------");
    println!("  0xdd | OpWotsC   | 32 |  1728 |      70.5 |      71.1 |      71.6 |     123 |      9.09 |      1.25 |     352 | 499366 |     25.01 |  0.25x   |        139000 (actual)");
}
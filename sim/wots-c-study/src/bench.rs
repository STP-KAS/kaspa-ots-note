use crate::wots::{CHAINS, MAX_DIGIT, SIGNATURE_SIZE, TARGET_SUM, WORD_SIZE, WotsKey, WotsTables, verify_direct, verify_direct_width, digest_digits, inc_be};
use kaspa_addresses::{Address, Prefix, Version};
use kaspa_consensus_core::{
    config::params::TESTNET14_PARAMS,
    hashing::{
        sighash::{SigHashReusedValuesUnsync, calc_schnorr_signature_hash},
        sighash_type::SIG_HASH_ALL,
    },
    mass::{ComputeBudget, MassCalculator, ScriptUnits},
    tx::{
        CovenantBinding, PopulatedTransaction, Transaction, TransactionId, TransactionInput, TransactionOutpoint,
        TransactionOutput, UtxoEntry,
    },
};
use kaspa_hashes::Hash;
use kaspa_txscript::{
    EngineCtx, EngineFlags, TxScriptEngine, caches::Cache, opcodes::codes, pay_to_address_script, pay_to_script_hash_script,
    pay_to_script_hash_signature_script_with_flags, script_builder::ScriptBuilder,
};
use secp256k1::{Keypair, Message, Secp256k1, SecretKey};
use slh_dsa::{Sha2_128s, Shake128f, SigningKey, signature::{Signer, Verifier}};
use std::hint::black_box;
use std::time::Instant;

fn median_us(mut samples: Vec<f64>) -> (f64, f64, f64) {
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = samples.len();
    let median = samples[n / 2];
    let mean = samples.iter().sum::<f64>() / n as f64;
    let p95 = samples[(n * 95) / 100];
    (median, mean, p95)
}

fn time_fn<F: FnMut()>(warmup: usize, iters: usize, mut f: F) -> (f64, f64, f64) {
    for _ in 0..warmup {
        f();
    }
    let mut samples = Vec::with_capacity(iters);
    for _ in 0..iters {
        let t0 = Instant::now();
        f();
        samples.push(t0.elapsed().as_secs_f64() * 1e6);
    }
    median_us(samples)
}

fn make_width_fixture<const BITS: usize>(tables: &WotsTables, msg_hash: &[u8; 32]) -> ([u8; 32], Vec<u8>) {
    let chains = tables.chains;
    let max_digit = tables.max_digit;
    let target_sum = chains * max_digit / 2;
    let public_seed = *blake3::hash(format!("study-w-{}", 1usize << BITS).as_bytes()).as_bytes();
    let mut counter = [0u8; 32];
    let digits = loop {
        let d = digest_digits::<BITS>(tables.challenge_digest(&public_seed, msg_hash, &counter));
        if d.iter().sum::<usize>() == target_sum {
            break d;
        }
        inc_be(&mut counter);
    };
    let mut endpoints = vec![[0u8; 32]; chains];
    let mut sig = Vec::with_capacity(WORD_SIZE * (1 + chains) + 32);
    sig.extend_from_slice(&public_seed);
    for i in 0..chains {
        let start = *blake3::keyed_hash(&[1u8; 32], &[i as u8]).as_bytes();
        endpoints[i] = tables.advance_chain(&public_seed, start, i, 0, max_digit);
        sig.extend_from_slice(&tables.advance_chain(&public_seed, start, i, 0, digits[i]));
    }
    sig.extend_from_slice(&counter);
    (tables.compress_public_key(&public_seed, &endpoints), sig)
}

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
    b[4] = 1;
    Keypair::from_secret_key(&secp, &SecretKey::from_slice(&b).unwrap())
}

pub fn run_bench() {
    println!("=== PASS 2: VERIFICATION LATENCY, MASS BREAKDOWN & BLOCK CAPACITY ===");
    let msg: [u8; 32] = [0x42; 32];

    // 1. Direct verification latency across WOTS+C widths (w=16, 32, 64, 256) vs Schnorr vs SLH-DSA
    println!("\n--- 1. Single-Verification Latency (release mode, Linux 8-core box) ---");
    for (bits, w_label) in [(4usize, "w=16 (l=64, 2112B)"), (5, "w=32 (l=52, 1728B) [OpWotsC]"), (6, "w=64 (l=43, 1440B)"), (8, "w=256 (l=32, 1088B)")] {
        let t = WotsTables::new(bits);
        let (med, mean, p95) = match bits {
            4 => {
                let (pk, sig) = make_width_fixture::<4>(&t, &msg);
                assert!(verify_direct_width::<4>(&t, &msg, &pk, &sig));
                time_fn(50, 500, || { black_box(verify_direct_width::<4>(&t, black_box(&msg), black_box(&pk), black_box(&sig))); })
            }
            5 => {
                let (pk, sig) = make_width_fixture::<5>(&t, &msg);
                assert!(verify_direct(&t, &msg, &pk, &sig));
                time_fn(50, 500, || { black_box(verify_direct(&t, black_box(&msg), black_box(&pk), black_box(&sig))); })
            }
            6 => {
                let (pk, sig) = make_width_fixture::<6>(&t, &msg);
                assert!(verify_direct_width::<6>(&t, &msg, &pk, &sig));
                time_fn(30, 300, || { black_box(verify_direct_width::<6>(&t, black_box(&msg), black_box(&pk), black_box(&sig))); })
            }
            8 => {
                let (pk, sig) = make_width_fixture::<8>(&t, &msg);
                assert!(verify_direct_width::<8>(&t, &msg, &pk, &sig));
                time_fn(10, 100, || { black_box(verify_direct_width::<8>(&t, black_box(&msg), black_box(&pk), black_box(&sig))); })
            }
            _ => unreachable!(),
        };
        println!("  Direct WOTS+C {w_label:<30}: median={med:7.2} us, mean={mean:7.2} us, p95={p95:7.2} us");
    }

    // Schnorr direct
    let secp = Secp256k1::new();
    let kp = schnorr_kp(1);
    let schnorr_sig = kp.sign_schnorr(Message::from_digest(msg));
    let xonly = kp.x_only_public_key().0;
    let (s_med, s_mean, s_p95) = time_fn(100, 1000, || {
        black_box(secp.verify_schnorr(black_box(&schnorr_sig), black_box(&Message::from_digest(msg)), black_box(&xonly)).unwrap());
    });
    println!("  Direct Schnorr (secp256k1)              : median={s_med:7.2} us, mean={s_mean:7.2} us, p95={s_p95:7.2} us");

    // SLH-DSA-SHA2-128s direct
    let slh_sk = SigningKey::<Sha2_128s>::slh_keygen_internal(&[1; 16], &[2; 16], &[3; 16]);
    let slh_vk = slh_sk.as_ref();
    let slh_sig = slh_sk.sign(&msg);
    let (slh_med, slh_mean, slh_p95) = time_fn(10, 100, || {
        black_box(slh_vk.verify(black_box(&msg), black_box(&slh_sig)).unwrap());
    });
    println!("  Direct SLH-DSA-SHA2-128s (7,856B)       : median={slh_med:7.2} us, mean={slh_mean:7.2} us, p95={slh_p95:7.2} us");

    // Full VM opcode latency: OpWotsC vs OpCheckSigFromStack vs OpSphincs (Shake128f)
    let tables = WotsTables::new(5);
    let wkey = WotsKey::from_seed(&tables, &[0x5a; 32]);
    let (wsig, _, _) = wkey.sign(&tables, &msg);
    let wots_script = ScriptBuilder::new()
        .add_data(&wsig).unwrap()
        .add_data(&msg).unwrap()
        .add_data(&wkey.public_key).unwrap()
        .add_op(codes::OpFalse).unwrap()
        .add_op(codes::OpWotsC).unwrap()
        .drain();
    let cache = Cache::new(0);
    let reused = SigHashReusedValuesUnsync::new();
    let flags = EngineFlags::default();
    let (vm_w_med, vm_w_mean, vm_w_p95) = time_fn(50, 500, || {
        let mut vm = TxScriptEngine::<PopulatedTransaction<'_>, _>::from_script_with_script_units_limit(
            &wots_script, &reused, &cache, ScriptUnits(200_000), flags
        ).with_pq_opcodes(true);
        black_box(vm.execute().unwrap());
    });
    println!("  VM OpWotsC (0xdd, w=32, 139k units)     : median={vm_w_med:7.2} us, mean={vm_w_mean:7.2} us, p95={vm_w_p95:7.2} us");

    let csfs_script = ScriptBuilder::new()
        .add_data(schnorr_sig.as_ref()).unwrap()
        .add_data(&msg).unwrap()
        .add_data(&xonly.serialize()).unwrap()
        .add_op(codes::OpCheckSigFromStack).unwrap()
        .drain();
    let (vm_s_med, vm_s_mean, vm_s_p95) = time_fn(50, 500, || {
        let mut vm = TxScriptEngine::<PopulatedTransaction<'_>, _>::from_script_with_script_units_limit(
            &csfs_script, &reused, &cache, ScriptUnits(200_000), flags
        ).with_pq_opcodes(true);
        black_box(vm.execute().unwrap());
    });
    println!("  VM OpCheckSigFromStack (Schnorr)        : median={vm_s_med:7.2} us, mean={vm_s_mean:7.2} us, p95={vm_s_p95:7.2} us");

    let sh_sk = SigningKey::<Shake128f>::slh_keygen_internal(&[1; 16], &[2; 16], &[3; 16]);
    let sh_sig = sh_sk.sign(&msg).to_bytes();
    let sh_pk = sh_sk.as_ref().to_bytes();
    let sphincs_script = ScriptBuilder::new()
        .add_data(&sh_sig).unwrap()
        .add_data(&msg).unwrap()
        .add_data(&sh_pk).unwrap()
        .add_i64(0x03).unwrap()
        .add_op(codes::OpSphincs).unwrap()
        .drain();
    let (vm_sp_med, vm_sp_mean, vm_sp_p95) = time_fn(5, 30, || {
        let mut vm = TxScriptEngine::<PopulatedTransaction<'_>, _>::from_script_with_script_units_limit(
            &sphincs_script, &reused, &cache, ScriptUnits(300_000), flags
        ).with_pq_opcodes(true);
        black_box(vm.execute().unwrap());
    });
    println!("  VM OpSphincs (0xdb, Shake128f, 200k u)  : median={vm_sp_med:7.2} us, mean={vm_sp_mean:7.2} us, p95={vm_sp_p95:7.2} us");

    // 2. Exact Mass Breakdown & Full-Block Capacity Benchmarks
    println!("\n--- 2. Mass Breakdown & Full-Block Capacity (500k compute / 1M transient / 500k storage) ---");
    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);
    let block_c = 500_000u64;
    let block_t = 1_000_000u64;
    let block_s = 500_000u64;

    // Helper to build WOTS+C P2SH tx with N inputs, M outputs
    let build_wots_p2sh = |nonce: u32, n_in: usize, out_vals: &[u64], in_val: u64| -> (Transaction, Vec<UtxoEntry>, u64) {
        let mut keys = Vec::new();
        let mut redeems = Vec::new();
        let mut utxos = Vec::new();
        let mut inputs = Vec::new();
        for i in 0..n_in {
            let mut s = [0u8; 32];
            s[..4].copy_from_slice(&nonce.to_le_bytes());
            s[4] = i as u8;
            let k = WotsKey::from_seed(&tables, &s);
            let r = ScriptBuilder::new()
                .add_data(&[SIG_HASH_ALL.to_u8()]).unwrap()
                .add_op(codes::OpSigHash).unwrap()
                .add_data(&k.public_key).unwrap()
                .add_ops(&[codes::OpFalse, codes::OpWotsC]).unwrap()
                .drain();
            utxos.push(UtxoEntry::new(in_val, pay_to_script_hash_script(&r), 0, false, None));
            inputs.push(TransactionInput {
                previous_outpoint: outpoint(i as u32, nonce),
                signature_script: vec![],
                sequence: 0,
                compute_commit: ComputeBudget(0).into(),
            });
            keys.push(k);
            redeems.push(r);
        }
        let outputs: Vec<TransactionOutput> = out_vals.iter().enumerate().map(|(i, &v)| {
            let kp = schnorr_kp(nonce * 10 + i as u32 + 100);
            let addr = Address::new(Prefix::Mainnet, Version::PubKey, &kp.x_only_public_key().0.serialize());
            TransactionOutput::new(v, pay_to_address_script(&addr))
        }).collect();
        let mut tx = Transaction::new(1, inputs, outputs, 0, Default::default(), 0, vec![]);
        let reused = SigHashReusedValuesUnsync::new();
        for i in 0..n_in {
            let pop = PopulatedTransaction::new(&tx, utxos.clone());
            let sh = calc_schnorr_signature_hash(&pop, i, SIG_HASH_ALL, &reused);
            let (sig, _, _) = keys[i].sign(&tables, &sh.as_bytes());
            let sig_push = ScriptBuilder::new().add_data(&sig).unwrap().drain();
            tx.inputs[i].signature_script = pay_to_script_hash_signature_script_with_flags(redeems[i].clone(), sig_push, flags).unwrap();
        }
        // Measure exact script units and set minimal ComputeBudget
        let mut total_units = 0u64;
        for i in 0..n_in {
            let pop = PopulatedTransaction::new(&tx, utxos.clone());
            let mut vm = TxScriptEngine::from_transaction_input(&pop, &tx.inputs[i], i, &utxos[i], EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags);
            vm.execute().unwrap();
            let u = vm.used_script_units();
            total_units += u.0;
            let budget = ComputeBudget::checked_covering_script_units(u).unwrap();
            tx.inputs[i].compute_commit = budget.into();
        }
        (tx, utxos, total_units)
    };

    // A. Schnorr P2PK 2-in/1-out
    let (sch_tx, sch_utxos) = {
        let kp1 = schnorr_kp(1);
        let kp2 = schnorr_kp(2);
        let out_kp = schnorr_kp(3);
        let a1 = Address::new(Prefix::Mainnet, Version::PubKey, &kp1.x_only_public_key().0.serialize());
        let a2 = Address::new(Prefix::Mainnet, Version::PubKey, &kp2.x_only_public_key().0.serialize());
        let ao = Address::new(Prefix::Mainnet, Version::PubKey, &out_kp.x_only_public_key().0.serialize());
        let utxos = vec![
            UtxoEntry::new(200_000_000, pay_to_address_script(&a1), 0, false, None),
            UtxoEntry::new(200_000_000, pay_to_address_script(&a2), 0, false, None),
        ];
        let mut tx = Transaction::new(
            1,
            vec![
                TransactionInput { previous_outpoint: outpoint(0, 1), signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(10).into() },
                TransactionInput { previous_outpoint: outpoint(1, 1), signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(10).into() },
            ],
            vec![TransactionOutput::new(399_990_000, pay_to_address_script(&ao))],
            0, Default::default(), 0, vec![],
        );
        let reused = SigHashReusedValuesUnsync::new();
        for (idx, kp) in [kp1, kp2].iter().enumerate() {
            let pop = PopulatedTransaction::new(&tx, utxos.clone());
            let sh = calc_schnorr_signature_hash(&pop, idx, SIG_HASH_ALL, &reused);
            let sig = kp.sign_schnorr(Message::from_digest(sh.as_bytes()));
            tx.inputs[idx].signature_script = std::iter::once(65u8).chain(*sig.as_ref()).chain([SIG_HASH_ALL.to_u8()]).collect();
        }
        (tx, utxos)
    };

    let (w21_tx, w21_utxos, w21_u) = build_wots_p2sh(10, 2, &[399_990_000], 200_000_000);
    let (w12_tx, w12_utxos, w12_u) = build_wots_p2sh(20, 1, &[100_000_000, 99_990_000], 200_000_000);
    let (w12_lg_tx, w12_lg_utxos, w12_lg_u) = build_wots_p2sh(21, 1, &[5_000_000_000, 4_999_990_000], 10_000_000_000);

    // Covenant vault 1-in/2-out (using crate::covenant::build_vault_redeem_script)
    let (cov_tx, cov_utxos, cov_u) = {
        let k0 = WotsKey::from_seed(&tables, &[0x91; 32]);
        let k1 = WotsKey::from_seed(&tables, &[0x92; 32]);
        let r0 = crate::covenant::build_vault_redeem_script(&k0.public_key, 100_000_000);
        let r1 = crate::covenant::build_vault_redeem_script(&k1.public_key, 100_000_000);
        let cov_id = Hash::from_bytes([0xab; 32]);
        let u0 = UtxoEntry::new(500_000_000, pay_to_script_hash_script(&r0), 0, false, Some(cov_id));
        let recip = Address::new(Prefix::Mainnet, Version::PubKey, &schnorr_kp(99).x_only_public_key().0.serialize());
        let mut tx = Transaction::new(
            1,
            vec![TransactionInput {
                previous_outpoint: outpoint(0, 90),
                signature_script: vec![],
                sequence: 0,
                compute_commit: ComputeBudget(15).into(),
            }],
            vec![
                TransactionOutput {
                    value: 400_000_000,
                    script_public_key: pay_to_script_hash_script(&r1),
                    covenant: Some(CovenantBinding { authorizing_input: 0, covenant_id: cov_id }),
                },
                TransactionOutput::new(99_990_000, pay_to_address_script(&recip)),
            ],
            0, Default::default(), 0, vec![],
        );
        let reused = SigHashReusedValuesUnsync::new();
        let pop = PopulatedTransaction::new(&tx, vec![u0.clone()]);
        let sh = calc_schnorr_signature_hash(&pop, 0, SIG_HASH_ALL, &reused);
        let (sig, _, _) = k0.sign(&tables, &sh.as_bytes());
        let sig_push = ScriptBuilder::new().add_data(&sig).unwrap().drain();
        tx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(r0, sig_push, flags).unwrap();
        let pop2 = PopulatedTransaction::new(&tx, vec![u0.clone()]);
        let mut vm = TxScriptEngine::from_transaction_input(&pop2, &tx.inputs[0], 0, &u0, EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags);
        vm.execute().unwrap();
        let u = vm.used_script_units();
        tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(u).unwrap().into();
        (tx, vec![u0], u.0)
    };

    let report_workload = |name: &str, tx: &Transaction, utxos: &[UtxoEntry], units: u64, n_checks_per_tx: usize| {
        let nc = mc.calc_non_contextual_masses(tx);
        let pop = PopulatedTransaction::new(tx, utxos.to_vec());
        let ctx = mc.calc_contextual_masses(&pop).unwrap();
        let max_by_c = block_c / nc.compute_mass;
        let max_by_t = block_t / nc.transient_mass;
        let max_by_s = if ctx.storage_mass > 0 { block_s / ctx.storage_mass } else { u64::MAX };
        let txs_per_block = max_by_c.min(max_by_t).min(max_by_s);
        let binder = if txs_per_block == max_by_t && max_by_t <= max_by_c { "transient" } else if txs_per_block == max_by_c { "compute" } else { "storage" };
        // Time one full-block validation (single-threaded)
        let t0 = Instant::now();
        for _ in 0..txs_per_block {
            let pop = PopulatedTransaction::new(tx, utxos.to_vec());
            let reused = SigHashReusedValuesUnsync::new();
            for i in 0..tx.inputs.len() {
                let mut vm = TxScriptEngine::from_transaction_input(&pop, &tx.inputs[i], i, &utxos[i], EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags);
                black_box(vm.execute().unwrap());
            }
        }
        let block_ms = t0.elapsed().as_secs_f64() * 1e3;
        println!(
            "  {name:<36} | sigScript={:4}B | units={:6} | C={:5} T={:5} S={:5} | txs/blk={:3} (checks={:3}, binds={:<9}) | totC={:6} totT={:7} | 1-thread blk={:5.2} ms",
            tx.inputs[0].signature_script.len(),
            units,
            nc.compute_mass,
            nc.transient_mass,
            ctx.storage_mass,
            txs_per_block,
            txs_per_block as usize * n_checks_per_tx,
            binder,
            txs_per_block * nc.compute_mass,
            txs_per_block * nc.transient_mass,
            block_ms
        );
    };

    report_workload("Schnorr P2PK (2-in/1-out)", &sch_tx, &sch_utxos, 0, 2);
    report_workload("WOTS+C + OpSigHash P2SH (2-in/1-out)", &w21_tx, &w21_utxos, w21_u, 2);
    report_workload("WOTS+C P2SH 1-in/2-out (50 KAS out)", &w12_lg_tx, &w12_lg_utxos, w12_lg_u, 1);
    report_workload("WOTS+C P2SH 1-in/2-out (1 KAS out)", &w12_tx, &w12_utxos, w12_u, 1);
    report_workload("WOTS+C Covenant Vault (1-in/2-out)", &cov_tx, &cov_utxos, cov_u, 1);

    // 3. Max-checks single-tx fixed-hash benchmark (verifying 139,000 unit repricing -> 352 checks!)
    println!("\n--- 3. Max-Checks Fixed-Hash Block Bound (verifying 139,000-unit pricing) ---");
    let fixed_redeem = {
        let mut b = ScriptBuilder::new();
        // Repeat: <sig> <msg> <pk> OP_0 OP_WOTSC OP_VERIFY ... final OP_WOTSC
        // Actually reuse one sig via OP_3DUP or push once: we can do 1 sig push and check N times with OP_DUP!
        // Let's match pricing.rs: 1 input pushing sig, redeem script checks N times using OP_DUP!
        // Wait: to keep it exact, push <sig> in sigScript, then in redeemScript:
        // for 0..N-1: OP_DUP <msg> <pk> OP_0 OP_WOTSC OP_VERIFY
        // final: <msg> <pk> OP_0 OP_WOTSC
        // Let's find exact max N that fits 500,000 compute mass and 1,000,000 transient mass!
        b
    };
    let _ = fixed_redeem;
    for checks in [350usize, 351, 352, 353] {
        // Build a 1-input tx with N OpWotsC checks (reusing the same sig on stack via OpDup)
        // Note: redeem script has 352 * ~38B > 10,000B limit if unrolled, so instead check how many 1-check inputs or multi-input fits,
        // OR check 1-input with OP_3DUP loop? Kaspa script has no loops, so unrolled <msg><pk> is 35B/check -> 352*35 = 12,320B?
        // Actually pricing.rs puts N checks across inputs or pushes <msg><pk> once and uses OP_3DUP!
        // Let's use OP_3DUP (1 byte!) per check: <sig> <msg> <pk> then (OP_3DUP OP_0 OP_WOTSC OP_VERIFY) * (checks-1) + OP_0 OP_WOTSC!
        // Each iteration is just 4 bytes (OP_3DUP, OP_0, OP_WOTSC, OP_VERIFY)! 352 * 4 = 1,408 bytes!
        let mut rb = ScriptBuilder::new();
        rb.add_data(&msg).unwrap().add_data(&wkey.public_key).unwrap();
        for _ in 0..checks - 1 {
            rb.add_ops(&[codes::Op3Dup, codes::OpFalse, codes::OpWotsC, codes::OpVerify]).unwrap();
        }
        rb.add_ops(&[codes::OpFalse, codes::OpWotsC]).unwrap();
        let r = rb.drain();
        let spk = pay_to_script_hash_script(&r);
        let u = UtxoEntry::new(200_000_000, spk, 0, false, None);
        let sig_push = ScriptBuilder::new().add_data(&wsig).unwrap().drain();
        let sig_script = pay_to_script_hash_signature_script_with_flags(r, sig_push, flags).unwrap();
        let out_addr = Address::new(Prefix::Mainnet, Version::PubKey, &schnorr_kp(5).x_only_public_key().0.serialize());
        let mut tx = Transaction::new(
            1,
            vec![TransactionInput {
                previous_outpoint: outpoint(0, 500 + checks as u32),
                signature_script: sig_script,
                sequence: 0,
                compute_commit: ComputeBudget(u16::MAX).into(),
            }],
            vec![TransactionOutput::new(199_990_000, pay_to_address_script(&out_addr))],
            0, Default::default(), 0, vec![],
        );
        let pop = PopulatedTransaction::new(&tx, vec![u.clone()]);
        let reused = SigHashReusedValuesUnsync::new();
        let mut vm = TxScriptEngine::from_transaction_input(&pop, &tx.inputs[0], 0, &u, EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags);
        vm.execute().unwrap();
        let units = vm.used_script_units();
        let budget = ComputeBudget::checked_covering_script_units(units).unwrap();
        tx.inputs[0].compute_commit = budget.into();
        let nc = mc.calc_non_contextual_masses(&tx);
        let t0 = Instant::now();
        let pop2 = PopulatedTransaction::new(&tx, vec![u.clone()]);
        let mut vm2 = TxScriptEngine::from_transaction_input(&pop2, &tx.inputs[0], 0, &u, EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags);
        vm2.execute().unwrap();
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        println!(
            "  Fixed-hash 1-tx {checks} checks: units={}, budget={}, compute={} ({}), transient={}, 1-thread={ms:.2} ms",
            units.0,
            budget.value(),
            nc.compute_mass,
            if nc.compute_mass <= block_c { "FITS" } else { "EXCEEDS 500k" },
            nc.transient_mass
        );
    }
}

use crate::wots::{WotsKey, WotsTables};
use kaspa_addresses::{Address, Prefix, Version};
use kaspa_consensus_core::{
    config::params::TESTNET14_PARAMS,
    hashing::{
        sighash::{SigHashReusedValuesUnsync, calc_schnorr_signature_hash},
        sighash_type::SIG_HASH_ALL,
    },
    mass::{ComputeBudget, MassCalculator},
    tx::{
        PopulatedTransaction, Transaction, TransactionId, TransactionInput, TransactionOutpoint, TransactionOutput, UtxoEntry,
    },
};
use kaspa_txscript::{
    EngineCtx, EngineFlags, TxScriptEngine, caches::Cache, opcodes::codes, pay_to_address_script,
    pay_to_script_hash_script, pay_to_script_hash_signature_script_with_flags, script_builder::ScriptBuilder,
};
use rayon::prelude::*;
use secp256k1::{Keypair, Message, Secp256k1, SecretKey};
use slh_dsa::{Sha2_128s, Shake128f, SigningKey, signature::Signer};
use std::hint::black_box;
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
    b[4] = 9;
    Keypair::from_secret_key(&secp, &SecretKey::from_slice(&b).unwrap())
}

fn bench_block_validation(
    name: &str,
    txs: &[(Transaction, Vec<UtxoEntry>)],
    expect_ok: bool,
    reps: usize,
    total_c: u64,
    total_t: u64,
    total_checks: usize,
) {
    let flags = EngineFlags::default();
    let mut s_ms = Vec::with_capacity(reps);
    let mut p_ms = Vec::with_capacity(reps);

    // Flatten into (tx_idx, input_idx) work items just like kaspad's input-level parallel script validator
    let work: Vec<(usize, usize)> = txs
        .iter()
        .enumerate()
        .flat_map(|(ti, (tx, _))| (0..tx.inputs.len()).map(move |ii| (ti, ii)))
        .collect();

    for _ in 0..reps {
        let t0 = Instant::now();
        let cache = Cache::new(0);
        for &(ti, ii) in &work {
            let (tx, utxos) = &txs[ti];
            let pop = PopulatedTransaction::new(tx, utxos.clone());
            let reused = SigHashReusedValuesUnsync::new();
            let mut vm = TxScriptEngine::from_transaction_input(
                &pop, &tx.inputs[ii], ii, &utxos[ii], EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags
            );
            let r = vm.execute();
            assert_eq!(r.is_ok(), expect_ok, "{name} unexpected result: {r:?}");
            black_box(r.is_ok());
        }
        s_ms.push(t0.elapsed().as_secs_f64() * 1e3);

        let t1 = Instant::now();
        work.par_iter().for_each(|&(ti, ii)| {
            let cache = Cache::new(0);
            let (tx, utxos) = &txs[ti];
            let pop = PopulatedTransaction::new(tx, utxos.clone());
            let reused = SigHashReusedValuesUnsync::new();
            let mut vm = TxScriptEngine::from_transaction_input(
                &pop, &tx.inputs[ii], ii, &utxos[ii], EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags
            );
            let r = vm.execute();
            assert_eq!(r.is_ok(), expect_ok);
            black_box(r.is_ok());
        });
        p_ms.push(t1.elapsed().as_secs_f64() * 1e3);
    }

    s_ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    p_ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let smed = s_ms[reps / 2];
    let sp99 = s_ms[reps - 1];
    let pmed = p_ms[reps / 2];
    let pp99 = p_ms[reps - 1];
    println!(
        "  {name:<42} | txs={:3} inputs={:3} checks={:3} | C={:6} T={:7} | 1-thr: med={:6.2} max={:6.2} ms | 8-core: med={:6.2} max={:6.2} ms | vs 100ms: {:<6}",
        txs.len(),
        work.len(),
        total_checks,
        total_c,
        total_t,
        smed,
        sp99,
        pmed,
        pp99,
        if pmed < 100.0 && smed < 100.0 { "SAFE" } else if pmed < 100.0 { "PAR-OK" } else { "EXCEED" }
    );
}

pub fn run_pass8() {
    println!("=== PASS 8: ADVERSARIAL WORST-CASE BLOCK & CPU-DOS STRESS SIMULATION ===");
    let tables = WotsTables::new(5);
    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);
    let flags = EngineFlags::default();
    let cache = Cache::new(0);
    let msg: [u8; 32] = [0x42; 32];

    // 1. Pure Schnorr P2PK 2-in/1-out worst-case block (182 txs, 364 checks)
    {
        let kp1 = schnorr_kp(1);
        let kp2 = schnorr_kp(2);
        let kpo = schnorr_kp(3);
        let a1 = Address::new(Prefix::Mainnet, Version::PubKey, &kp1.x_only_public_key().0.serialize());
        let a2 = Address::new(Prefix::Mainnet, Version::PubKey, &kp2.x_only_public_key().0.serialize());
        let ao = Address::new(Prefix::Mainnet, Version::PubKey, &kpo.x_only_public_key().0.serialize());
        let utxos = vec![
            UtxoEntry::new(5_000_000_000, pay_to_address_script(&a1), 0, false, None),
            UtxoEntry::new(5_000_000_000, pay_to_address_script(&a2), 0, false, None),
        ];
        let mut tx = Transaction::new(
            1,
            vec![
                TransactionInput { previous_outpoint: outpoint(0, 1), signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(10).into() },
                TransactionInput { previous_outpoint: outpoint(1, 1), signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(10).into() },
            ],
            vec![TransactionOutput::new(9_999_990_000, pay_to_address_script(&ao))],
            0, Default::default(), 0, vec![],
        );
        let reused = SigHashReusedValuesUnsync::new();
        for (i, kp) in [kp1, kp2].iter().enumerate() {
            let pop = PopulatedTransaction::new(&tx, utxos.clone());
            let sh = calc_schnorr_signature_hash(&pop, i, SIG_HASH_ALL, &reused);
            let sig = kp.sign_schnorr(Message::from_digest(sh.as_bytes()));
            tx.inputs[i].signature_script = std::iter::once(65u8).chain(*sig.as_ref()).chain([SIG_HASH_ALL.to_u8()]).collect();
        }
        let nc = mc.calc_non_contextual_masses(&tx);
        let n = (500_000 / nc.compute_mass).min(1_000_000 / nc.transient_mass) as usize;
        let blk: Vec<_> = (0..n).map(|_| (tx.clone(), utxos.clone())).collect();
        bench_block_validation("1. Schnorr P2PK 2-in/1-out", &blk, true, 10, nc.compute_mass * n as u64, nc.transient_mass * n as u64, n * 2);
    }

    // 2. Honest OpWotsC 1-in/2-out P2SH full block (123 txs, 123 checks)
    let wkey = WotsKey::from_seed(&tables, &[0x5a; 32]);
    let (wsig, _, _) = wkey.sign(&tables, &msg);
    {
        let r = ScriptBuilder::new()
            .add_data(&[SIG_HASH_ALL.to_u8()]).unwrap()
            .add_op(codes::OpSigHash).unwrap()
            .add_data(&wkey.public_key).unwrap()
            .add_ops(&[codes::OpFalse, codes::OpWotsC]).unwrap()
            .drain();
        let u0 = UtxoEntry::new(10_000_000_000, pay_to_script_hash_script(&r), 0, false, None);
        let a1 = Address::new(Prefix::Mainnet, Version::PubKey, &schnorr_kp(11).x_only_public_key().0.serialize());
        let a2 = Address::new(Prefix::Mainnet, Version::PubKey, &schnorr_kp(12).x_only_public_key().0.serialize());
        let mut tx = Transaction::new(
            1,
            vec![TransactionInput { previous_outpoint: outpoint(0, 10), signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(15).into() }],
            vec![
                TransactionOutput::new(5_000_000_000, pay_to_address_script(&a1)),
                TransactionOutput::new(4_999_990_000, pay_to_address_script(&a2)),
            ],
            0, Default::default(), 0, vec![],
        );
        let reused = SigHashReusedValuesUnsync::new();
        let pop = PopulatedTransaction::new(&tx, vec![u0.clone()]);
        let sh = calc_schnorr_signature_hash(&pop, 0, SIG_HASH_ALL, &reused);
        let (sig, _, _) = wkey.sign(&tables, &sh.as_bytes());
        let push = ScriptBuilder::new().add_data(&sig).unwrap().drain();
        tx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(r, push, flags).unwrap();
        let pop2 = PopulatedTransaction::new(&tx, vec![u0.clone()]);
        let mut vm = TxScriptEngine::from_transaction_input(
            &pop2, &tx.inputs[0], 0, &u0, EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags
        );
        vm.execute().unwrap();
        tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(vm.used_script_units()).unwrap().into();
        let nc = mc.calc_non_contextual_masses(&tx);
        let n = (500_000 / nc.compute_mass).min(1_000_000 / nc.transient_mass) as usize;
        let blk: Vec<_> = (0..n).map(|_| (tx.clone(), vec![u0.clone()])).collect();
        bench_block_validation("2. Honest OpWotsC P2SH 1-in/2-out", &blk, true, 10, nc.compute_mass * n as u64, nc.transient_mass * n as u64, n);
    }

    // 3. Adversarial OpWotsC single-input fixed-hash 352-check attack (unparallelizable!)
    {
        let checks = 352usize;
        let mut rb = ScriptBuilder::new();
        rb.add_data(&msg).unwrap().add_data(&wkey.public_key).unwrap();
        for _ in 0..checks - 1 {
            rb.add_ops(&[codes::Op3Dup, codes::OpFalse, codes::OpWotsC, codes::OpVerify]).unwrap();
        }
        rb.add_ops(&[codes::OpFalse, codes::OpWotsC]).unwrap();
        let r = rb.drain();
        let u0 = UtxoEntry::new(10_000_000_000, pay_to_script_hash_script(&r), 0, false, None);
        let push = ScriptBuilder::new().add_data(&wsig).unwrap().drain();
        let sig_script = pay_to_script_hash_signature_script_with_flags(r, push, flags).unwrap();
        let ao = Address::new(Prefix::Mainnet, Version::PubKey, &schnorr_kp(15).x_only_public_key().0.serialize());
        let mut tx = Transaction::new(
            1,
            vec![TransactionInput { previous_outpoint: outpoint(0, 15), signature_script: sig_script, sequence: 0, compute_commit: ComputeBudget(u16::MAX).into() }],
            vec![TransactionOutput::new(9_999_990_000, pay_to_address_script(&ao))],
            0, Default::default(), 0, vec![],
        );
        let pop = PopulatedTransaction::new(&tx, vec![u0.clone()]);
        let reused = SigHashReusedValuesUnsync::new();
        let mut vm = TxScriptEngine::from_transaction_input(
            &pop, &tx.inputs[0], 0, &u0, EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags
        );
        vm.execute().unwrap();
        tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(vm.used_script_units()).unwrap().into();
        let nc = mc.calc_non_contextual_masses(&tx);
        bench_block_validation("3. Adv OpWotsC 1-input 352-check", &[(tx, vec![u0])], true, 10, nc.compute_mass, nc.transient_mass, checks);
    }

    // 4. Adversarial OpWotsC late-fail invalid-signature block (passes tag, length, AND TARGET_SUM=806; fails only at final pubkey ==!)
    {
        let mut bad_pk = wkey.public_key;
        bad_pk[0] ^= 0xff; // wrong pubkey -> full 52 chain advances + compression run, then returns false!
        let r = ScriptBuilder::new()
            .add_data(&msg).unwrap()
            .add_data(&bad_pk).unwrap()
            .add_ops(&[codes::OpFalse, codes::OpWotsC]).unwrap()
            .drain();
        let u0 = UtxoEntry::new(10_000_000_000, pay_to_script_hash_script(&r), 0, false, None);
        let push = ScriptBuilder::new().add_data(&wsig).unwrap().drain();
        let sig_script = pay_to_script_hash_signature_script_with_flags(r, push, flags).unwrap();
        let ao = Address::new(Prefix::Mainnet, Version::PubKey, &schnorr_kp(16).x_only_public_key().0.serialize());
        let tx = Transaction::new(
            1,
            vec![TransactionInput { previous_outpoint: outpoint(0, 16), signature_script: sig_script, sequence: 0, compute_commit: ComputeBudget(15).into() }],
            vec![TransactionOutput::new(9_999_990_000, pay_to_address_script(&ao))],
            0, Default::default(), 0, vec![],
        );
        let nc = mc.calc_non_contextual_masses(&tx);
        let n = (500_000 / nc.compute_mass).min(1_000_000 / nc.transient_mass) as usize;
        let blk: Vec<_> = (0..n).map(|_| (tx.clone(), vec![u0.clone()])).collect();
        bench_block_validation("4. Adv OpWotsC late-fail (bad pubkey)", &blk, false, 10, nc.compute_mass * n as u64, nc.transient_mass * n as u64, n);
    }

    // 5. Worst-case OpSphincs Shake128f (tag 0x03, 200,000 units) single-input fixed-hash block!
    {
        let sk = SigningKey::<Shake128f>::slh_keygen_internal(&[5; 16], &[6; 16], &[7; 16]);
        let pk = sk.as_ref().to_bytes();
        let sig = sk.sign(&msg).to_bytes();
        // Find max checks fitting 500k compute mass (each check ~200,000 units = 2,000 compute grams -> ~240 checks!)
        // Note: sig is 17,088 B, so transient mass is ~69k for 1 input, while compute binds at ~240 checks!
        let mut best_checks = 0usize;
        let mut best_tx_utxo = None;
        let mut best_nc = None;
        // Test around 230..250 checks using Op3Dup (4B/check)
        let mut lo = 180usize;
        let mut hi = 240usize;
        while lo <= hi {
            let checks = (lo + hi) / 2;
            let mut rb = ScriptBuilder::new();
            rb.add_data(&msg).unwrap().add_data(&pk).unwrap();
            for _ in 0..checks - 1 {
                rb.add_ops(&[codes::Op3Dup, codes::Op3, codes::OpSphincs, codes::OpVerify]).unwrap();
            }
            rb.add_ops(&[codes::Op3, codes::OpSphincs]).unwrap();
            let r = rb.drain();
            let u0 = UtxoEntry::new(10_000_000_000, pay_to_script_hash_script(&r), 0, false, None);
            let push = ScriptBuilder::new().add_data(&sig).unwrap().drain();
            let sig_script = pay_to_script_hash_signature_script_with_flags(r, push, flags).unwrap();
            let ao = Address::new(Prefix::Mainnet, Version::PubKey, &schnorr_kp(17).x_only_public_key().0.serialize());
            let mut tx = Transaction::new(
                1,
                vec![TransactionInput { previous_outpoint: outpoint(0, 17), signature_script: sig_script, sequence: 0, compute_commit: ComputeBudget(u16::MAX).into() }],
                vec![TransactionOutput::new(9_999_990_000, pay_to_address_script(&ao))],
                0, Default::default(), 0, vec![],
            );
            let pop = PopulatedTransaction::new(&tx, vec![u0.clone()]);
            let reused = SigHashReusedValuesUnsync::new();
            let mut vm = TxScriptEngine::from_transaction_input(
                &pop, &tx.inputs[0], 0, &u0, EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags
            );
            vm.execute().unwrap();
            tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(vm.used_script_units()).unwrap().into();
            let nc = mc.calc_non_contextual_masses(&tx);
            if nc.compute_mass <= 500_000 && nc.transient_mass <= 1_000_000 {
                best_checks = checks;
                best_tx_utxo = Some((tx, vec![u0]));
                best_nc = Some(nc);
                lo = checks + 1;
            } else {
                hi = checks - 1;
            }
        }
        let (tx, utxos) = best_tx_utxo.unwrap();
        let nc = best_nc.unwrap();
        bench_block_validation("5. Adv OpSphincs Shake128f 1-in max", &[(tx, utxos)], true, 3, nc.compute_mass, nc.transient_mass, best_checks);
    }

    // 6. Honest OpSphincs Sha2-128s (tag 0x00, 7,856B sig, 200,000 units) P2SH 1-in/2-out full block
    {
        let sk = SigningKey::<Sha2_128s>::slh_keygen_internal(&[8; 16], &[9; 16], &[10; 16]);
        let pk = sk.as_ref().to_bytes();
        let r = ScriptBuilder::new()
            .add_data(&[SIG_HASH_ALL.to_u8()]).unwrap()
            .add_op(codes::OpSigHash).unwrap()
            .add_data(&pk).unwrap()
            .add_i64(0x00).unwrap()
            .add_op(codes::OpSphincs).unwrap()
            .drain();
        let u0 = UtxoEntry::new(10_000_000_000, pay_to_script_hash_script(&r), 0, false, None);
        let a1 = Address::new(Prefix::Mainnet, Version::PubKey, &schnorr_kp(18).x_only_public_key().0.serialize());
        let a2 = Address::new(Prefix::Mainnet, Version::PubKey, &schnorr_kp(19).x_only_public_key().0.serialize());
        let mut tx = Transaction::new(
            1,
            vec![TransactionInput { previous_outpoint: outpoint(0, 18), signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(25).into() }],
            vec![
                TransactionOutput::new(5_000_000_000, pay_to_address_script(&a1)),
                TransactionOutput::new(4_999_990_000, pay_to_address_script(&a2)),
            ],
            0, Default::default(), 0, vec![],
        );
        let reused = SigHashReusedValuesUnsync::new();
        let pop = PopulatedTransaction::new(&tx, vec![u0.clone()]);
        let sh = calc_schnorr_signature_hash(&pop, 0, SIG_HASH_ALL, &reused);
        let sig = sk.sign(&sh.as_bytes()).to_bytes();
        let push = ScriptBuilder::new().add_data(&sig).unwrap().drain();
        tx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(r, push, flags).unwrap();
        let pop2 = PopulatedTransaction::new(&tx, vec![u0.clone()]);
        let mut vm = TxScriptEngine::from_transaction_input(
            &pop2, &tx.inputs[0], 0, &u0, EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags
        );
        vm.execute().unwrap();
        tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(vm.used_script_units()).unwrap().into();
        let nc = mc.calc_non_contextual_masses(&tx);
        let n = (500_000 / nc.compute_mass).min(1_000_000 / nc.transient_mass) as usize;
        let blk: Vec<_> = (0..n).map(|_| (tx.clone(), vec![u0.clone()])).collect();
        bench_block_validation("6. Honest OpSphincs Sha2-128s P2SH", &blk, true, 10, nc.compute_mass * n as u64, nc.transient_mass * n as u64, n);
    }
}

use crate::covenant::build_vault_redeem_script;
use crate::wots::{CHAINS, MAX_DIGIT, SIGNATURE_SIZE, TARGET_SUM, WotsKey, WotsTables, challenge_digits_w32, inc_be};
use kaspa_addresses::{Address, Prefix, Version};
use kaspa_consensus_core::{
    config::params::TESTNET14_PARAMS,
    hashing::{
        sighash::{SigHashReusedValuesUnsync, calc_schnorr_signature_hash},
        sighash_type::SIG_HASH_ALL,
    },
    mass::{ComputeBudget, MassCalculator, transaction_estimated_serialized_size},
    tx::{
        CovenantBinding, PopulatedTransaction, Transaction, TransactionId, TransactionInput, TransactionOutpoint,
        TransactionOutput, UtxoEntry,
    },
};
use kaspa_hashes::Hash;
use kaspa_txscript::{
    EngineCtx, EngineFlags, TxScriptEngine, caches::Cache, opcodes::codes, pay_to_address_script,
    pay_to_script_hash_script, pay_to_script_hash_signature_script_with_flags, script_builder::ScriptBuilder,
};
use kaspa_txscript_errors::TxScriptError;
use std::fs::File;
use std::io::Write;
use std::time::Instant;

pub fn run_pass6() {
    println!("=== PASS 6: 20-HOP COVENANT VAULT LIFECYCLE & ADVERSARIAL ATTACK SIMULATION ===");
    let tables = WotsTables::new(5);
    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);
    let cache = Cache::new(0);
    let flags = EngineFlags::default();
    let cov_id = Hash::from_bytes([0xde; 32]);
    let min_floor = 100_000i64; // 0.001 tKAS script floor so we can observe the KIP-0009 storage cliff!

    // Pre-generate 22 fresh WOTS+C keys (hop 0..=20 + final sweep)
    let keys: Vec<WotsKey> = (0u32..22)
        .map(|i| {
            let s = *blake3::hash(format!("pass6-vault-key-{i}").as_bytes()).as_bytes();
            WotsKey::from_seed(&tables, &s)
        })
        .collect();

    // Start with 20.15 tKAS (2,015,000,000 sompi).
    // Hops 1..=19 pay 1.00 tKAS each (draining 20.15 -> 19.15 -> ... -> 1.15 tKAS).
    // Hop 20 pays 1.14 tKAS leaving 0.01 tKAS (1,000,000 sompi) continuation -> hits the KIP-0009 storage-mass cliff!
    let mut balance: u64 = 2_015_000_000;
    let fee: u64 = 10_000;
    let mut prev_txid = TransactionId::from_bytes([0xaa; 32]);
    let mut prev_utxo = UtxoEntry::new(
        balance,
        pay_to_script_hash_script(&build_vault_redeem_script(&keys[0].public_key, min_floor)),
        0,
        false,
        Some(cov_id),
    );

    let mut hop_sigs: Vec<Vec<u8>> = Vec::new();
    let mut csv = File::create("/workspace/ots-study/logs/pass6-20hop-vault.csv").ok();
    if let Some(f) = csv.as_mut() {
        let _ = writeln!(f, "hop,in_sompi,cont_sompi,pay_sompi,tx_bytes,used_units,compute_mass,transient_mass,storage_mass,fits_block,verify_us");
    }

    println!("  hop | in_tKAS | cont_tKAS | pay_tKAS | tx_B | units  | compute | transient | storage   | block? | verify_us");
    let mut attack_results = Vec::new();

    for hop in 0usize..20 {
        let pay_val: u64 = if hop < 19 { 100_000_000 } else { 114_000_000 - fee * 19 };
        // Keep hop 19 ending at 1.05 tKAS and hop 20 ending at ~0.01 tKAS (1,000,000 sompi)
        let cont_val: u64 = if hop == 19 { 1_000_000 } else { balance - pay_val - fee };
        let actual_pay = balance - cont_val - fee;

        let cur_redeem = build_vault_redeem_script(&keys[hop].public_key, min_floor);
        let next_redeem = build_vault_redeem_script(&keys[hop + 1].public_key, min_floor);
        let next_spk = pay_to_script_hash_script(&next_redeem);
        let recip_addr = Address::new(Prefix::Testnet, Version::PubKey, &[(hop as u8) + 1; 32]);

        let mut tx = Transaction::new(
            1,
            vec![TransactionInput {
                previous_outpoint: TransactionOutpoint::new(prev_txid, 0),
                signature_script: vec![],
                sequence: 0,
                compute_commit: ComputeBudget(15).into(),
            }],
            vec![
                TransactionOutput {
                    value: cont_val,
                    script_public_key: next_spk.clone(),
                    covenant: Some(CovenantBinding { authorizing_input: 0, covenant_id: cov_id }),
                },
                TransactionOutput::new(actual_pay, pay_to_address_script(&recip_addr)),
            ],
            0,
            Default::default(),
            0,
            vec![],
        );

        let reused = SigHashReusedValuesUnsync::new();
        let pop = PopulatedTransaction::new(&tx, vec![prev_utxo.clone()]);
        let sh = calc_schnorr_signature_hash(&pop, 0, SIG_HASH_ALL, &reused);
        let (sig, _, _) = keys[hop].sign(&tables, &sh.as_bytes());
        let sig_push = ScriptBuilder::new().add_data(&sig).unwrap().drain();
        tx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(cur_redeem.clone(), sig_push, flags).unwrap();

        let pop2 = PopulatedTransaction::new(&tx, vec![prev_utxo.clone()]);
        let t0 = Instant::now();
        let mut vm = TxScriptEngine::from_transaction_input(
            &pop2, &tx.inputs[0], 0, &prev_utxo, EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags,
        );
        let res = vm.execute();
        let v_us = t0.elapsed().as_secs_f64() * 1e6;
        assert!(res.is_ok(), "Hop {hop} failed: {res:?}");
        let units = vm.used_script_units();
        tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(units).unwrap().into();

        let nc = mc.calc_non_contextual_masses(&tx);
        let pop3 = PopulatedTransaction::new(&tx, vec![prev_utxo.clone()]);
        let ctx = mc.calc_contextual_masses(&pop3).unwrap();
        let tx_bytes = transaction_estimated_serialized_size(&tx);
        let fits = nc.compute_mass <= 500_000 && nc.transient_mass <= 1_000_000 && ctx.storage_mass <= 500_000;

        println!(
            "  {:3} | {:7.3} | {:9.4} | {:8.4} | {:4} | {:6} | {:7} | {:9} | {:9} | {:<6} | {:7.1}",
            hop + 1,
            balance as f64 / 1e8,
            cont_val as f64 / 1e8,
            actual_pay as f64 / 1e8,
            tx_bytes,
            units.0,
            nc.compute_mass,
            nc.transient_mass,
            ctx.storage_mass,
            if fits { "YES" } else { "NO(>S)" },
            v_us
        );
        if let Some(f) = csv.as_mut() {
            let _ = writeln!(f, "{},{},{},{},{},{},{},{},{},{},{}", hop + 1, balance, cont_val, actual_pay, tx_bytes, units.0, nc.compute_mass, nc.transient_mass, ctx.storage_mass, fits, v_us);
        }

        // Inject adversarial attacks at specific hops!
        if hop == 5 {
            // Attack A: Stale-witness replay of hop 4's signature on hop 5
            let mut tx_stale = tx.clone();
            let stale_push = ScriptBuilder::new().add_data(&hop_sigs[4]).unwrap().drain();
            tx_stale.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(cur_redeem.clone(), stale_push, flags).unwrap();
            let pop_s = PopulatedTransaction::new(&tx_stale, vec![prev_utxo.clone()]);
            let r_s = TxScriptEngine::from_transaction_input(
                &pop_s, &tx_stale.inputs[0], 0, &prev_utxo, EngineCtx::new(&cache).with_reused(&SigHashReusedValuesUnsync::new()).with_pq_opcodes(true), flags
            ).execute();
            attack_results.push(format!("Attack A (hop 6 stale-witness replay from hop 5): {r_s:?}"));
            assert!(matches!(r_s, Err(TxScriptError::EvalFalse)));
        }
        if hop == 8 {
            // Attack B: Tamper recipient address after signing
            let mut tx_addr = tx.clone();
            let evil_addr = Address::new(Prefix::Testnet, Version::PubKey, &[0xff; 32]);
            tx_addr.outputs[1].script_public_key = pay_to_address_script(&evil_addr);
            let pop_a = PopulatedTransaction::new(&tx_addr, vec![prev_utxo.clone()]);
            let r_a = TxScriptEngine::from_transaction_input(
                &pop_a, &tx_addr.inputs[0], 0, &prev_utxo, EngineCtx::new(&cache).with_reused(&SigHashReusedValuesUnsync::new()).with_pq_opcodes(true), flags
            ).execute();
            attack_results.push(format!("Attack B (hop 9 recipient address swap after signing): {r_a:?}"));
            assert!(matches!(r_a, Err(TxScriptError::EvalFalse)));
        }
        if hop == 11 {
            // Attack C: Missing continuation output (only 1 output -> drains vault to attacker)
            let mut tx_drain = tx.clone();
            tx_drain.outputs.remove(0);
            let pop_d = PopulatedTransaction::new(&tx_drain, vec![prev_utxo.clone()]);
            let r_d = TxScriptEngine::from_transaction_input(
                &pop_d, &tx_drain.inputs[0], 0, &prev_utxo, EngineCtx::new(&cache).with_reused(&SigHashReusedValuesUnsync::new()).with_pq_opcodes(true), flags
            ).execute();
            attack_results.push(format!("Attack C (hop 12 drop continuation output): {r_d:?}"));
            assert!(matches!(r_d, Err(TxScriptError::VerifyError)));
        }

        hop_sigs.push(sig);
        balance = cont_val;
        prev_txid = tx.id();
        prev_utxo = UtxoEntry::new(cont_val, next_spk, 0, false, Some(cov_id));
    }

    // Attack D: Buggy vault that accidentally reuses ONE WOTS+C key across 9 hops -> attacker forges hop 10 to steal the vault!
    let buggy_key = WotsKey::from_seed(&tables, &[0x5a; 32]);
    let buggy_redeem = build_vault_redeem_script(&buggy_key.public_key, min_floor);
    let buggy_spk = pay_to_script_hash_script(&buggy_redeem);
    let mut mins = [MAX_DIGIT; CHAINS];
    let mut srcs = [0usize; CHAINS];
    let mut leaked_sigs = Vec::new();
    for h in 0..9 {
        let m = *blake3::hash(format!("buggy-vault-hop-{h}").as_bytes()).as_bytes();
        let (s, d, _) = buggy_key.sign(&tables, &m);
        for c in 0..CHAINS {
            if d[c] < mins[c] {
                mins[c] = d[c];
                srcs[c] = h;
            }
        }
        leaked_sigs.push((s, d));
    }
    // Build an attacker transaction draining 99% of a 10 tKAS vault to attacker's address while keeping covenant_id + min_floor!
    let attacker_utxo = UtxoEntry::new(1_000_000_000, buggy_spk.clone(), 0, false, Some(cov_id));
    let attacker_addr = Address::new(Prefix::Testnet, Version::PubKey, &[0xee; 32]);
    let mut evil_tx = Transaction::new(
        1,
        vec![TransactionInput {
            previous_outpoint: TransactionOutpoint::new(TransactionId::from_bytes([0x99; 32]), 0),
            signature_script: vec![],
            sequence: 0,
            compute_commit: ComputeBudget(15).into(),
        }],
        vec![
            TransactionOutput {
                value: min_floor as u64,
                script_public_key: buggy_spk.clone(),
                covenant: Some(CovenantBinding { authorizing_input: 0, covenant_id: cov_id }),
            },
            TransactionOutput::new(1_000_000_000 - (min_floor as u64) - 10_000, pay_to_address_script(&attacker_addr)),
        ],
        0, Default::default(), 0, vec![],
    );
    let pop_e = PopulatedTransaction::new(&evil_tx, vec![attacker_utxo.clone()]);
    let evil_sh = calc_schnorr_signature_hash(&pop_e, 0, SIG_HASH_ALL, &SigHashReusedValuesUnsync::new()).as_bytes();
    let pub_seed: [u8; 32] = leaked_sigs[0].0[..32].try_into().unwrap();
    let mut counter = [0u8; 32];
    let mut tries = 0u64;
    let t0 = Instant::now();
    let fd = loop {
        tries += 1;
        let d = challenge_digits_w32(&tables, &pub_seed, &evil_sh, &counter);
        let s: usize = d.iter().sum();
        if s == TARGET_SUM && (0..CHAINS).all(|c| d[c] >= mins[c]) {
            break d;
        }
        inc_be(&mut counter);
    };
    let forge_ms = t0.elapsed().as_secs_f64() * 1e3;
    let mut fsig = Vec::with_capacity(SIGNATURE_SIZE);
    fsig.extend_from_slice(&pub_seed);
    for c in 0..CHAINS {
        let si = srcs[c];
        let sd = leaked_sigs[si].1[c];
        let sw: [u8; 32] = leaked_sigs[si].0[32 + c * 32..32 + (c + 1) * 32].try_into().unwrap();
        fsig.extend_from_slice(&tables.advance_chain(&pub_seed, sw, c, sd, fd[c]));
    }
    fsig.extend_from_slice(&counter);
    let fsig_push = ScriptBuilder::new().add_data(&fsig).unwrap().drain();
    evil_tx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(buggy_redeem, fsig_push, flags).unwrap();
    let pop_e2 = PopulatedTransaction::new(&evil_tx, vec![attacker_utxo.clone()]);
    let r_evil = TxScriptEngine::from_transaction_input(
        &pop_e2, &evil_tx.inputs[0], 0, &attacker_utxo, EngineCtx::new(&cache).with_reused(&SigHashReusedValuesUnsync::new()).with_pq_opcodes(true), flags
    ).execute();
    assert!(r_evil.is_ok());
    attack_results.push(format!(
        "Attack D (key-reuse vault theft after 9 reused hops, forged in {tries} tries / {forge_ms:.2} ms -> steals 9.9989 tKAS): {r_evil:?}"
    ));

    println!("\n--- Adversarial Attacks Summary ---");
    for line in &attack_results {
        println!("  [VERIFIED] {line}");
    }
}

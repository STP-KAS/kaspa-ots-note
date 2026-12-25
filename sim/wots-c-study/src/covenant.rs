use crate::wots::{WotsKey, WotsTables};
use kaspa_addresses::{Address, Prefix, Version};
use kaspa_consensus_core::{
    hashing::{
        sighash::{SigHashReusedValuesUnsync, calc_schnorr_signature_hash},
        sighash_type::SIG_HASH_ALL,
    },
    mass::{ComputeBudget, MassCalculator},
    config::params::TESTNET14_PARAMS,
    tx::{
        CovenantBinding, PopulatedTransaction, Transaction, TransactionId, TransactionInput,
        TransactionOutpoint, TransactionOutput, UtxoEntry,
    },
};
use kaspa_txscript::{
    EngineCtx, EngineFlags, TxScriptEngine, caches::Cache, opcodes::codes, pay_to_address_script, pay_to_script_hash_script,
    pay_to_script_hash_signature_script_with_flags, script_builder::ScriptBuilder,
};
use kaspa_txscript_errors::TxScriptError;
use kaspa_hashes::Hash;

/// Builds a covenant-style vault redeem script using native OpSigHash + OpWotsC:
///   1. Checks output count == 2 (continuation + payment)
///   2. Checks output 0 carries the same covenant_id as input 0 (vault continuation guard)
///   3. Checks output 0 value >= min_continuation_value (vault floor)
///   4. Computes sighash via OpSigHash(SIG_HASH_ALL) and verifies WOTS+C signature against next_pk
///
/// Stack supplied by signature script: <wots_c_signature>
pub fn build_vault_redeem_script(pk: &[u8; 32], min_continuation: i64) -> Vec<u8> {
    ScriptBuilder::new()
        // 1. Require 2 outputs
        .add_op(codes::OpTxOutputCount).unwrap()
        .add_i64(2).unwrap()
        .add_op(codes::OpNumEqualVerify).unwrap()
        // 2. Require output 0 value >= min_continuation
        .add_i64(0).unwrap()
        .add_op(codes::OpTxOutputAmount).unwrap()
        .add_i64(min_continuation).unwrap()
        .add_op(codes::OpGreaterThanOrEqual).unwrap()
        .add_op(codes::OpVerify).unwrap()
        // 3. Require output 0 covenant id == input 0 covenant id
        .add_i64(0).unwrap()
        .add_op(codes::OpOutputCovenantId).unwrap()
        .add_i64(0).unwrap()
        .add_op(codes::OpInputCovenantId).unwrap()
        .add_op(codes::OpEqualVerify).unwrap()
        // 4. Verify WOTS+C over SIG_HASH_ALL
        .add_data(&[SIG_HASH_ALL.to_u8()]).unwrap()
        .add_op(codes::OpSigHash).unwrap()
        .add_data(pk).unwrap()
        .add_ops(&[codes::OpFalse, codes::OpWotsC]).unwrap()
        .drain()
}

pub fn run_covenant() {
    println!("=== PASS 4: NATIVE OpWotsC + OpSigHash COVENANT VAULT COMPOSITION ===");
    let tables = WotsTables::new(5);
    let key0 = WotsKey::from_seed(&tables, &[0x11u8; 32]);
    let key1 = WotsKey::from_seed(&tables, &[0x22u8; 32]);

    let min_cont = 100_000_000i64; // 1 tKAS floor
    let redeem0 = build_vault_redeem_script(&key0.public_key, min_cont);
    let redeem1 = build_vault_redeem_script(&key1.public_key, min_cont);
    let spk0 = pay_to_script_hash_script(&redeem0);
    let spk1 = pay_to_script_hash_script(&redeem1);

    let cov_id = Hash::from_bytes([0xabu8; 32]);
    let utxo0 = UtxoEntry::new(500_000_000, spk0.clone(), 0, false, Some(cov_id));
    let recipient_addr = Address::new(Prefix::Testnet, Version::PubKey, &[0x33u8; 32]);

    let mut tx = Transaction::new(
        1,
        vec![TransactionInput {
            previous_outpoint: TransactionOutpoint::new(TransactionId::from_bytes([0x44; 32]), 0),
            signature_script: vec![],
            sequence: 0,
            compute_commit: ComputeBudget(15).into(),
        }],
        vec![
            // Output 0: vault continuation locked to fresh key1 with same covenant_id
            TransactionOutput {
                value: 400_000_000,
                script_public_key: spk1.clone(),
                covenant: Some(CovenantBinding { authorizing_input: 0, covenant_id: cov_id }),
            },
            // Output 1: payment to recipient
            TransactionOutput::new(99_990_000, pay_to_address_script(&recipient_addr)),
        ],
        0,
        Default::default(),
        0,
        vec![],
    );

    let reused = SigHashReusedValuesUnsync::new();
    let sighash = calc_schnorr_signature_hash(&PopulatedTransaction::new(&tx, vec![utxo0.clone()]), 0, SIG_HASH_ALL, &reused);
    let (sig, _, tries) = key0.sign(&tables, &sighash.as_bytes());
    let sig_push = ScriptBuilder::new().add_data(&sig).unwrap().drain();
    let flags = EngineFlags::default();
    tx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(redeem0.clone(), sig_push, flags).unwrap();

    // Execute valid covenant vault spend
    let cache = Cache::new(0);
    let pop = PopulatedTransaction::new(&tx, vec![utxo0.clone()]);
    let mut vm = TxScriptEngine::from_transaction_input(&pop, &tx.inputs[0], 0, &utxo0, EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags);
    let res_ok = vm.execute();
    let used_units = vm.used_script_units();

    // Measure exact masses with TESTNET14_PARAMS
    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);
    let non_ctx = mc.calc_non_contextual_masses(&tx);
    let ctx = mc.calc_contextual_masses(&pop).unwrap();

    println!("Vault redeem script size: {} bytes (vs 7,073 bytes script-level KOC2, 38 bytes bare P2SH)", redeem0.len());
    println!("Vault signature script size: {} bytes", tx.inputs[0].signature_script.len());
    println!("Valid spend execution: {res_ok:?} (used_script_units={}, sign_tries={tries})", used_units.0);
    println!(
        "Masses (5 tKAS -> 4 tKAS cov-cont + 1 tKAS pay): compute={}, transient={}, storage={}",
        non_ctx.compute_mass, non_ctx.transient_mass, ctx.storage_mass
    );
    assert!(res_ok.is_ok());

    // Negative test 1: drop covenant_id on output 0 (breaks covenant continuity)
    let mut tx_nocov = tx.clone();
    tx_nocov.outputs[0].covenant = Some(CovenantBinding { authorizing_input: 0, covenant_id: Hash::from_bytes([0xcd; 32]) });
    let pop_nc = PopulatedTransaction::new(&tx_nocov, vec![utxo0.clone()]);
    let reused_nc = SigHashReusedValuesUnsync::new();
    let r_nc = TxScriptEngine::from_transaction_input(
        &pop_nc, &tx_nocov.inputs[0], 0, &utxo0, EngineCtx::new(&cache).with_reused(&reused_nc).with_pq_opcodes(true), flags,
    ).execute();
    println!("Negative 1 (wrong covenant_id on output 0): {r_nc:?}");
    assert!(matches!(r_nc, Err(TxScriptError::VerifyError)));

    // Negative test 2: drop continuation below floor
    let mut tx_low = tx.clone();
    tx_low.outputs[0].value = 50_000_000;
    let pop_low = PopulatedTransaction::new(&tx_low, vec![utxo0.clone()]);
    let reused_low = SigHashReusedValuesUnsync::new();
    let r_low = TxScriptEngine::from_transaction_input(
        &pop_low, &tx_low.inputs[0], 0, &utxo0, EngineCtx::new(&cache).with_reused(&reused_low).with_pq_opcodes(true), flags,
    ).execute();
    println!("Negative 2 (continuation below 1 tKAS floor): {r_low:?}");
    assert!(matches!(r_low, Err(TxScriptError::VerifyError)));

    // Negative test 3: keep covenant_id and floor valid, but tamper recipient payment amount by 1 sompi
    let mut tx_tamper = tx.clone();
    tx_tamper.outputs[1].value -= 1;
    let pop_t = PopulatedTransaction::new(&tx_tamper, vec![utxo0.clone()]);
    let reused_t = SigHashReusedValuesUnsync::new();
    let r_t = TxScriptEngine::from_transaction_input(
        &pop_t, &tx_tamper.inputs[0], 0, &utxo0, EngineCtx::new(&cache).with_reused(&reused_t).with_pq_opcodes(true), flags,
    ).execute();
    println!("Negative 3 (recipient amount tampered by 1 sompi -> OpSigHash mismatch): {r_t:?}");
    assert!(matches!(r_t, Err(TxScriptError::EvalFalse)));

    // Negative test 4: run on TN10 / mainnet flags (pq_opcodes_enabled = false)
    let reused_tn10 = SigHashReusedValuesUnsync::new();
    let r_tn10 = TxScriptEngine::from_transaction_input(
        &pop, &tx.inputs[0], 0, &utxo0, EngineCtx::new(&cache).with_reused(&reused_tn10).with_pq_opcodes(false), flags,
    ).execute();
    println!("Negative 4 (pq_opcodes_enabled=false, i.e. TN10/mainnet): {r_tn10:?}");
    assert!(matches!(r_tn10, Err(TxScriptError::InvalidOpcode(_))));

    // Storage mass sweep across continuation values (comparing directly with kaspa-ots-note Dec 3 & Dec 15!)
    println!("\n--- Covenant Vault Storage Mass Sweep (1-in/2-out, covenant output plurality=2) ---");
    for &(in_val, cont_val, pay_val, label) in &[
        (500_000_000u64, 400_000_000u64, 99_990_000u64, "5 tKAS -> 4 tKAS cov + 1 tKAS pay"),
        (200_000_000u64, 100_000_000u64, 99_990_000u64, "2 tKAS -> 1 tKAS cov + 1 tKAS pay"),
        (101_000_000u64, 1_000_000u64, 99_990_000u64, "1.01 tKAS -> 0.01 tKAS (1M sompi) cov + 1 tKAS pay"),
        (110_000_000u64, 10_000_000u64, 99_990_000u64, "1.1 tKAS -> 0.1 tKAS (10M sompi) cov + 1 tKAS pay"),
        (10_000_000_000u64, 9_000_000_000u64, 999_990_000u64, "100 tKAS -> 90 tKAS cov + 10 tKAS pay"),
    ] {
        let mut t = tx.clone();
        t.outputs[0].value = cont_val;
        t.outputs[1].value = pay_val;
        let u = UtxoEntry::new(in_val, spk0.clone(), 0, false, Some(cov_id));
        let p = PopulatedTransaction::new(&t, vec![u]);
        let nc = mc.calc_non_contextual_masses(&t);
        let c = mc.calc_contextual_masses(&p).unwrap();
        let norm_max = nc.compute_mass.max((nc.transient_mass + 1) / 2).max(c.storage_mass);
        let block_fit = (500_000 / nc.compute_mass)
            .min(1_000_000 / nc.transient_mass)
            .min(if c.storage_mass > 0 { 500_000 / c.storage_mass } else { u64::MAX });
        println!(
            "  {label}: compute={}, transient={}, storage={}, norm_max={norm_max}, block_fit={block_fit}",
            nc.compute_mass, nc.transient_mass, c.storage_mass
        );
    }
}

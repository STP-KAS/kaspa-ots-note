use crate::wots::{CHAINS, SIGNATURE_SIZE, TARGET_SUM, WotsKey, WotsTables, challenge_digits_w32, inc_be};
use kaspa_addresses::{Address, Prefix, Version};
use kaspa_consensus_core::{
    hashing::{
        sighash::{SigHashReusedValuesUnsync, calc_schnorr_signature_hash},
        sighash_type::SIG_HASH_ALL,
    },
    mass::{ComputeBudget, ScriptUnits},
    tx::{
        PopulatedTransaction, Transaction, TransactionId, TransactionInput, TransactionOutpoint, TransactionOutput, UtxoEntry,
            },
};
use kaspa_txscript::{
    EngineCtx, EngineFlags, TxScriptEngine, caches::Cache, opcodes::codes, p2sh_sig_scanner, pay_to_address_script,
    pay_to_script_hash_script, pay_to_script_hash_signature_script_with_flags, script_builder::ScriptBuilder,
};
use kaspa_txscript_errors::TxScriptError;

fn run_raw_wots(
    script: &[u8],
    pq_enabled: bool,
    limit: ScriptUnits,
) -> (Result<(), TxScriptError>, ScriptUnits, u16) {
    let cache = Cache::new(0);
    let reused = SigHashReusedValuesUnsync::new();
    let mut vm = TxScriptEngine::<PopulatedTransaction<'_>, _>::from_script_with_script_units_limit(
        script,
        &reused,
        &cache,
        limit,
        EngineFlags::default(),
    )
    .with_pq_opcodes(pq_enabled);
    let res = vm.execute();
    let used_units = vm.used_script_units();
    let used_sigops = vm.used_sig_ops();
    (res, used_units, used_sigops)
}

fn build_wots_script(sig: &[u8], msg: &[u8], pk: &[u8], tag: Option<i64>) -> Vec<u8> {
    let mut b = ScriptBuilder::new();
    b.add_data(sig).unwrap().add_data(msg).unwrap().add_data(pk).unwrap();
    if let Some(t) = tag {
        b.add_i64(t).unwrap();
    }
    b.add_op(codes::OpWotsC).unwrap().drain()
}

pub fn run_audit() {
    println!("=== PASS 1: OpWotsC (0xdd) CORRECTNESS, SEMANTICS & EDGE-CASE AUDIT ===");
    let tables = WotsTables::new(5);
    let seed = [0x5au8; 32];
    let key = WotsKey::from_seed(&tables, &seed);
    let msg: [u8; 32] = *blake3::hash(b"kaspa-ots-note-pr1201-audit-msg-0").as_bytes();
    let (sig, digits, tries) = key.sign(&tables, &msg);
    assert_eq!(sig.len(), SIGNATURE_SIZE);
    let sum: usize = digits.iter().sum();
    assert_eq!(sum, TARGET_SUM);

    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut check = |name: &str, ok: bool, detail: String| {
        if ok {
            passed += 1;
            println!("[PASS] {name}: {detail}");
        } else {
            failed += 1;
            println!("[FAIL] {name}: {detail}");
        }
    };

    // 1. Valid verification & exact script-unit accounting
    let s_valid = build_wots_script(&sig, &msg, &key.public_key, Some(0));
    let (res, units, sigops) = run_raw_wots(&s_valid, true, ScriptUnits(200_000));
    check(
        "valid_wots_c_verify",
        res.is_ok() && sigops == 0,
        format!("res={res:?}, used_script_units={}, used_sig_ops={sigops}, sign_tries={tries}", units.0),
    );

    // 2. Exact script-unit boundary (units.0 passes, units.0 - 1 fails)
    let (res_exact, _, _) = run_raw_wots(&s_valid, true, units);
    let (res_minus1, _, _) = run_raw_wots(&s_valid, true, ScriptUnits(units.0 - 1));
    check(
        "exact_script_unit_boundary",
        res_exact.is_ok() && matches!(res_minus1, Err(TxScriptError::ExceededCommittedScriptUnits { .. })),
        format!("limit={} -> {res_exact:?}; limit={} -> {res_minus1:?}", units.0, units.0 - 1),
    );

    // 3. PQ activation gating (pq_opcodes_enabled = false -> InvalidOpcode)
    let (res_disabled, u_dis, _) = run_raw_wots(&s_valid, false, ScriptUnits(200_000));
    check(
        "pq_activation_gating",
        matches!(res_disabled, Err(TxScriptError::InvalidOpcode(_))),
        format!("pq_enabled=false -> {res_disabled:?}, used_units={}", u_dis.0),
    );

    // 4. Parameter-set tags
    let bad_tags = [-1i64, 1, 2, 127, -128, 256, i64::MAX, -i64::MAX];
    let mut all_tags_ok = true;
    for &t in &bad_tags {
        let s = build_wots_script(&sig, &msg, &key.public_key, Some(t));
        let (r, u, _) = run_raw_wots(&s, true, ScriptUnits(10_000)); // intentionally < 139,000!
        if !matches!(r, Err(TxScriptError::InvalidWotsCParameterSet(x)) if x == t) || u.0 >= 139_000 {
            all_tags_ok = false;
            println!("  tag {t} unexpected: r={r:?}, u={}", u.0);
        }
    }
    check(
        "parameter_set_tag_validation_before_charge",
        all_tags_ok,
        format!("all {} non-zero tags rejected with InvalidWotsCParameterSet before 139,000-unit charge", bad_tags.len()),
    );

    // 5. Missing tag (pubkey 32B interpreted as i64 -> NumberTooBig)
    let s_notag = build_wots_script(&sig, &msg, &key.public_key, None);
    let (r_notag, _, _) = run_raw_wots(&s_notag, true, ScriptUnits(10_000));
    check(
        "missing_tag_rejected",
        matches!(r_notag, Err(TxScriptError::NumberTooBig(_))),
        format!("missing tag -> {r_notag:?}"),
    );

    // 6. Stack underflow (0, 1, 2, 3 items before OpWotsC)
    let mut underflow_ok = true;
    for n in 0..4 {
        let mut b = ScriptBuilder::new();
        for _ in 0..n {
            b.add_i64(0).unwrap();
        }
        let s = b.add_op(codes::OpWotsC).unwrap().drain();
        let (r, _, _) = run_raw_wots(&s, true, ScriptUnits(10_000));
        if !matches!(r, Err(TxScriptError::InvalidStackOperation(_, _))) {
            underflow_ok = false;
            println!("  underflow n={n} unexpected: {r:?}");
        }
    }
    check("stack_underflow_0_to_3_items", underflow_ok, "n=0 -> InvalidStackOperation(1,0); n=1,2,3 -> InvalidStackOperation(3,0/1/2)".into());

    // 7. Malformed lengths (checked before 139,000-unit charge!)
    let mut len_ok = true;
    for bad_sig_len in [0usize, 1, 1727, 1729] {
        let bad_sig = vec![0u8; bad_sig_len];
        let s = build_wots_script(&bad_sig, &msg, &key.public_key, Some(0));
        let (r, u, _) = run_raw_wots(&s, true, ScriptUnits(10_000));
        if !matches!(r, Err(TxScriptError::InvalidWotsCSignatureLength(l)) if l == bad_sig_len) || u.0 >= 139_000 {
            len_ok = false;
            println!("  bad_sig_len={bad_sig_len} unexpected: {r:?}, u={}", u.0);
        }
    }
    for bad_pk_len in [0usize, 31, 33] {
        let bad_pk = vec![0u8; bad_pk_len];
        let s = build_wots_script(&sig, &msg, &bad_pk, Some(0));
        let (r, u, _) = run_raw_wots(&s, true, ScriptUnits(10_000));
        if !matches!(r, Err(TxScriptError::InvalidWotsCPublicKeyLength(l)) if l == bad_pk_len) || u.0 >= 139_000 {
            len_ok = false;
            println!("  bad_pk_len={bad_pk_len} unexpected: {r:?}, u={}", u.0);
        }
    }
    for bad_msg_len in [0usize, 31, 33] {
        let bad_msg = vec![0u8; bad_msg_len];
        let s = build_wots_script(&sig, &bad_msg, &key.public_key, Some(0));
        let (r, u, _) = run_raw_wots(&s, true, ScriptUnits(10_000));
        if !matches!(r, Err(TxScriptError::InvalidState(_))) || u.0 >= 139_000 {
            len_ok = false;
            println!("  bad_msg_len={bad_msg_len} unexpected: {r:?}, u={}", u.0);
        }
    }
    check(
        "malformed_lengths_rejected_before_charge",
        len_ok,
        "sig(0,1,1727,1729), pk(0,31,33), msg(0,31,33) all rejected before 139,000-unit charge".into(),
    );

    // 8. Off-by-one digit sums (805 and 807) with valid chain values that DO reconstruct real endpoints!
    let (sig_805, d805, _) = key.sign_with_target_sum(&tables, &msg, TARGET_SUM - 1);
    let (sig_807, d807, _) = key.sign_with_target_sum(&tables, &msg, TARGET_SUM + 1);
    assert_eq!(d805.iter().sum::<usize>(), 805);
    assert_eq!(d807.iter().sum::<usize>(), 807);
    let (r_805, u_805, _) = run_raw_wots(&build_wots_script(&sig_805, &msg, &key.public_key, Some(0)), true, ScriptUnits(200_000));
    let (r_807, u_807, _) = run_raw_wots(&build_wots_script(&sig_807, &msg, &key.public_key, Some(0)), true, ScriptUnits(200_000));
    check(
        "off_by_one_digit_sums_rejected",
        matches!(r_805, Err(TxScriptError::EvalFalse)) && matches!(r_807, Err(TxScriptError::EvalFalse)),
        format!("sum=805 -> {r_805:?} (u={}), sum=807 -> {r_807:?} (u={})", u_805.0, u_807.0),
    );

    // 9. Chain 51 domain & empirical challenge sum distribution (100,000 samples)
    let mut counter = [0u8; 32];
    let mut sum_total: u64 = 0;
    let mut hits_806: u64 = 0;
    let mut c51_zero: u64 = 0;
    let mut c51_sixteen: u64 = 0;
    let mut c51_other: u64 = 0;
    let n_samples: u64 = 100_000;
    for _ in 0..n_samples {
        let d = challenge_digits_w32(&tables, &key.public_seed, &msg, &counter);
        let s: usize = d.iter().sum();
        sum_total += s as u64;
        if s == TARGET_SUM {
            hits_806 += 1;
        }
        match d[CHAINS - 1] {
            0 => c51_zero += 1,
            16 => c51_sixteen += 1,
            _ => c51_other += 1,
        }
        inc_be(&mut counter);
    }
    let mean_sum = sum_total as f64 / n_samples as f64;
    let p_806 = hits_806 as f64 / n_samples as f64;
    check(
        "chain_51_domain_and_sum_distribution",
        c51_other == 0 && c51_zero > 45_000 && c51_sixteen > 45_000,
        format!(
            "100k samples: chain[51] in {{0: {c51_zero}, 16: {c51_sixteen}, other: {c51_other}}}; mean_sum={mean_sum:.3} (theory 798.500); hits(806)={hits_806} (p={p_806:.5}, avg_tries={:.1})",
            1.0 / p_806
        ),
    );

    // 10. Non-empty stack underneath OpWotsC (e.g., covenant script leaves items below, consumes OpWotsC bool via OpVerify)
    let mut b_under = ScriptBuilder::new();
    b_under
        .add_i64(42).unwrap()
        .add_data(&sig).unwrap()
        .add_data(&msg).unwrap()
        .add_data(&key.public_key).unwrap()
        .add_op(codes::OpFalse).unwrap()
        .add_op(codes::OpWotsC).unwrap()
        .add_op(codes::OpVerify).unwrap()
        .add_i64(42).unwrap()
        .add_op(codes::OpNumEqual).unwrap();
    let (r_under, _, _) = run_raw_wots(&b_under.drain(), true, ScriptUnits(200_000));
    check("stack_preservation_underneath_opwotsc", r_under.is_ok(), format!("res={r_under:?}"));

    // 11. Real P2SH + OpSigHash spend + tamper rejection + p2sh_sig_scanner count
    let redeem = ScriptBuilder::new()
        .add_data(&[SIG_HASH_ALL.to_u8()]).unwrap()
        .add_op(codes::OpSigHash).unwrap()
        .add_data(&key.public_key).unwrap()
        .add_ops(&[codes::OpFalse, codes::OpWotsC]).unwrap()
        .drain();
    let spk = pay_to_script_hash_script(&redeem);
    let utxo = UtxoEntry::new(100_000_000, spk.clone(), 0, false, None);
    let out_addr = Address::new(Prefix::Testnet, Version::PubKey, &[0x11u8; 32]);
    let mut tx = Transaction::new(
        1,
        vec![TransactionInput {
            previous_outpoint: TransactionOutpoint::new(TransactionId::from_bytes([0x22; 32]), 0),
            signature_script: vec![],
            sequence: 0,
            compute_commit: ComputeBudget(15).into(),
        }],
        vec![TransactionOutput::new(99_990_000, pay_to_address_script(&out_addr))],
        0,
        Default::default(),
        0,
        vec![],
    );
    let reused = SigHashReusedValuesUnsync::new();
    let sighash = calc_schnorr_signature_hash(&PopulatedTransaction::new(&tx, vec![utxo.clone()]), 0, SIG_HASH_ALL, &reused);
    let (p2sh_sig, _, _) = key.sign(&tables, &sighash.as_bytes());
    let sig_push = ScriptBuilder::new().add_data(&p2sh_sig).unwrap().drain();
    let flags = EngineFlags::default();
    tx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(redeem.clone(), sig_push, flags).unwrap();

    // Check p2sh_sig_scanner counts OpWotsC as 1 sigop for mempool standardness
    let scanned_sigops = p2sh_sig_scanner(&tx.inputs[0].signature_script, &spk);

    let cache = Cache::new(0);
    let populated = PopulatedTransaction::new(&tx, vec![utxo.clone()]);
    let mut vm_p2sh = TxScriptEngine::from_transaction_input(
        &populated,
        &tx.inputs[0],
        0,
        &utxo,
        EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true),
        flags,
    );
    let r_p2sh = vm_p2sh.execute();
    let u_p2sh = vm_p2sh.used_script_units();

    // Tamper output value by 1 sompi -> OpSigHash changes -> OpWotsC must reject
    let mut tx_tampered = tx.clone();
    tx_tampered.outputs[0].value -= 1;
    let pop_t = PopulatedTransaction::new(&tx_tampered, vec![utxo.clone()]);
    let reused_t = SigHashReusedValuesUnsync::new();
    let mut vm_t = TxScriptEngine::from_transaction_input(
        &pop_t,
        &tx_tampered.inputs[0],
        0,
        &utxo,
        EngineCtx::new(&cache).with_reused(&reused_t).with_pq_opcodes(true),
        flags,
    );
    let r_tamper = vm_t.execute();

    check(
        "p2sh_opsighash_opwotsc_and_tamper_reject",
        r_p2sh.is_ok() && matches!(r_tamper, Err(TxScriptError::EvalFalse)) && scanned_sigops == 1,
        format!(
            "redeem_len={} B, sig_script_len={} B, used_units={}, p2sh_sig_scanner_count={scanned_sigops}, valid={r_p2sh:?}, tampered={r_tamper:?}",
            redeem.len(),
            tx.inputs[0].signature_script.len(),
            u_p2sh.0
        ),
    );

    // 12. Statelessness check: identical (sig, msg, pk) verifies twice in one script
    let mut b_twice = ScriptBuilder::new();
    for _ in 0..2 {
        b_twice
            .add_data(&sig).unwrap()
            .add_data(&msg).unwrap()
            .add_data(&key.public_key).unwrap()
            .add_op(codes::OpFalse).unwrap()
            .add_op(codes::OpWotsC).unwrap()
            .add_op(codes::OpVerify).unwrap();
    }
    b_twice.add_op(codes::OpTrue).unwrap();
    let (r_twice, u_twice, _) = run_raw_wots(&b_twice.drain(), true, ScriptUnits(400_000));
    check(
        "stateless_opcode_accepts_replay",
        r_twice.is_ok(),
        format!("two identical OpWotsC calls in one script -> {r_twice:?}, used_units={} (one-time discipline remains at UTXO/covenant layer)", u_twice.0),
    );

    println!("=== PASS 1 SUMMARY: {passed} passed, {failed} failed ===");
    assert_eq!(failed, 0, "Pass 1 had failures!");
}

use crate::wots::{WotsKey, WotsTables};
use kaspa_addresses::{Address, Prefix, Version};
use kaspa_consensus_core::{
    block::Block,
    config::params::TESTNET14_PARAMS,
    hashing::{
        covenant_id::covenant_id,
        sighash::{SigHashReusedValuesUnsync, calc_schnorr_signature_hash},
        sighash_type::SIG_HASH_ALL,
    },
    mass::{ComputeBudget, MassCalculator},
    tx::{
        CovenantBinding, PopulatedTransaction, Transaction, TransactionInput, TransactionOutpoint, TransactionOutput,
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
use slh_dsa::{Sha2_128s, SigningKey, signature::Signer};
use std::fs::File;
use std::io::Write;
use std::sync::Arc;
use std::time::Instant;

/// Two-branch Hybrid PQ Covenant Vault redeem script:
///   OP_IF (Branch 1 - Fast Path: OpWotsC covenant continuation)
///     OP_TXOUTPUTCOUNT 2 OP_NUMEQUALVERIFY
///     0 OP_TXOUTPUTAMOUNT <min_continuation> OP_GREATERTHANOREQUAL OP_VERIFY
///     0 OP_OUTPUTCOVENANTID 0 OP_INPUTCOVENANTID OP_EQUALVERIFY
///     <SIG_HASH_ALL> OP_SIGHASH <wots_pk> OP_FALSE OP_WOTSC
///   OP_ELSE (Branch 2 - Stateless Recovery / DAG-Conflict Escape: OpSphincs Sha2_128s)
///     <SIG_HASH_ALL> OP_SIGHASH <sphincs_pk> OP_FALSE OP_SPHINCS
///   OP_ENDIF
pub fn build_hybrid_vault_redeem_script(wots_pk: &[u8; 32], sphincs_pk: &[u8], min_continuation: i64) -> Vec<u8> {
    ScriptBuilder::new()
        .add_op(codes::OpIf).unwrap()
            .add_op(codes::OpTxOutputCount).unwrap()
            .add_i64(2).unwrap()
            .add_op(codes::OpNumEqualVerify).unwrap()
            .add_i64(0).unwrap()
            .add_op(codes::OpTxOutputAmount).unwrap()
            .add_i64(min_continuation).unwrap()
            .add_op(codes::OpGreaterThanOrEqual).unwrap()
            .add_op(codes::OpVerify).unwrap()
            .add_i64(0).unwrap()
            .add_op(codes::OpOutputCovenantId).unwrap()
            .add_i64(0).unwrap()
            .add_op(codes::OpInputCovenantId).unwrap()
            .add_op(codes::OpEqualVerify).unwrap()
            .add_data(&[SIG_HASH_ALL.to_u8()]).unwrap()
            .add_op(codes::OpSigHash).unwrap()
            .add_data(wots_pk).unwrap()
            .add_ops(&[codes::OpFalse, codes::OpWotsC]).unwrap()
        .add_op(codes::OpElse).unwrap()
            .add_data(&[SIG_HASH_ALL.to_u8()]).unwrap()
            .add_op(codes::OpSigHash).unwrap()
            .add_data(sphincs_pk).unwrap()
            .add_ops(&[codes::OpFalse, codes::OpSphincs]).unwrap()
        .add_op(codes::OpEndIf).unwrap()
        .drain()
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

pub fn run_pass14() {
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
    rt.block_on(async_pass14());
}

async fn async_pass14() {
    println!("=== PASS 14: HYBRID PQ COVENANT VAULT (OpWotsC FAST-PATH + OpSphincs Sha2_128s RECOVERY-PATH) ON STOCK TN14 kaspad ===");
    let client = GrpcClient::connect("grpc://127.0.0.1:28110".to_string()).await.expect("connect stock TN14 kaspad");
    let dag = client.get_block_dag_info().await.unwrap();
    println!("Connected to stock TN14 kaspad: network={}, virtual_daa={}", dag.network, dag.virtual_daa_score);

    let secp = Secp256k1::new();
    let miner_kp = Keypair::from_secret_key(&secp, &SecretKey::from_slice(&[0x42u8; 32]).unwrap());
    let miner_addr = Address::new(Prefix::Testnet, Version::PubKey, &miner_kp.x_only_public_key().0.serialize());
    let recip_kp = Keypair::from_secret_key(&secp, &SecretKey::from_slice(&[0x77u8; 32]).unwrap());
    let recip_addr = Address::new(Prefix::Testnet, Version::PubKey, &recip_kp.x_only_public_key().0.serialize());
    let recovery_kp = Keypair::from_secret_key(&secp, &SecretKey::from_slice(&[0x88u8; 32]).unwrap());
    let recovery_addr = Address::new(Prefix::Testnet, Version::PubKey, &recovery_kp.x_only_public_key().0.serialize());

    // Bootstrap 1,015 blocks -> matured coinbases
    let t_b = Instant::now();
    for i in 1..=1015 {
        mine_one_block(&client, &miner_addr).await;
        if i % 250 == 0 {
            println!("  Bootstrap mined {i}/1015 blocks ({:.2} s)...", t_b.elapsed().as_secs_f64());
        }
    }
    let dag2 = client.get_block_dag_info().await.unwrap();
    println!("[PASS] Mined 1015 real PoW blocks in {:.2} s (virtual_daa={})", t_b.elapsed().as_secs_f64(), dag2.virtual_daa_score);

    let mature: Vec<_> = client
        .get_utxos_by_addresses(vec![miner_addr.clone()]).await.unwrap()
        .into_iter()
        .filter(|e| e.utxo_entry.block_daa_score + 1000 <= dag2.virtual_daa_score)
        .collect();
    assert!(!mature.is_empty());

    let tables = WotsTables::new(5);
    let flags = EngineFlags::default();
    let cache = Cache::new(0);
    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);

    // Keys: 4 fresh WOTS+C keys (hops 0..3) + 1 stateless OpSphincs Sha2_128s recovery key + 1 attacker recovery key
    let wkeys: Vec<WotsKey> = (0u8..4).map(|i| WotsKey::from_seed(&tables, &[0x20 + i; 32])).collect();
    let rec_sk = SigningKey::<Sha2_128s>::slh_keygen_internal(&[0xaa; 16], &[0xbb; 16], &[0xcc; 16]);
    let rec_pk = rec_sk.as_ref().to_bytes();
    let bad_rec_sk = SigningKey::<Sha2_128s>::slh_keygen_internal(&[0xdd; 16], &[0xee; 16], &[0xff; 16]);

    let min_cont = 100_000_000i64; // 1.0 tKAS floor
    let redeem0 = build_hybrid_vault_redeem_script(&wkeys[0].public_key, &rec_pk, min_cont);
    let spk0 = pay_to_script_hash_script(&redeem0);
    println!("  Hybrid Vault Redeem Script Size: {} bytes (vs KOC2 7,073 B = {:.1}x smaller; vs pure OpWotsC 54 B = +{} B for stateless recovery!)",
        redeem0.len(), 7073.0 / redeem0.len() as f64, redeem0.len() - 54);

    // Step 1: Fund Hybrid Vault Genesis (20.0 tKAS)
    let m0 = &mature[0];
    let m0_op: TransactionOutpoint = m0.outpoint.into();
    let m0_utxo: UtxoEntry = m0.utxo_entry.clone().into();
    let vault_start = 2_000_000_000u64; // 20.0 tKAS
    let genesis_out0 = TransactionOutput {
        value: vault_start,
        script_public_key: spk0.clone(),
        covenant: Some(CovenantBinding { authorizing_input: 0, covenant_id: kaspa_hashes::Hash::default() }),
    };
    let cov_id = covenant_id(m0_op, std::iter::once((0u32, &genesis_out0)));
    let mut gen_tx = Transaction::new(
        1,
        vec![TransactionInput { previous_outpoint: m0_op, signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(10).into() }],
        vec![
            TransactionOutput { value: vault_start, script_public_key: spk0.clone(), covenant: Some(CovenantBinding { authorizing_input: 0, covenant_id: cov_id }) },
            TransactionOutput::new(m0_utxo.amount.checked_sub(vault_start + 500_000).unwrap(), pay_to_address_script(&miner_addr)),
        ],
        0, Default::default(), 0, vec![],
    );
    sign_schnorr_input(&mut gen_tx, &[m0_utxo], 0, &miner_kp);
    let gen_id = client.submit_transaction(RpcTransaction::from(&gen_tx), false).await.expect("submit hybrid genesis");
    let (gen_blk, gen_cnt, _) = mine_one_block(&client, &miner_addr).await;
    assert!(gen_cnt >= 2);
    println!("[PASS] Hybrid Vault Genesis confirmed: txid={gen_id}, cov_id={cov_id}, val=20.00 tKAS, block={gen_blk}");

    let mut csv = File::create("/workspace/ots-study/logs/pass14-hybrid-vault.csv").unwrap();
    writeln!(csv, "step,branch,tx_bytes,script_units,compute_mass,transient_mass,storage_mass,vm_us,live_block_ms,max_honest_txs_per_blk,status").unwrap();

    // Step 2: Execute 3 consecutive Fast-Path OpWotsC covenant hops (20 -> 14.98 -> 9.96 -> 4.94 tKAS)
    let mut cur_op = TransactionOutpoint::new(gen_id, 0);
    let mut cur_val = vault_start;
    let mut cur_spk = spk0;
    let mut prev_wots_sig: Option<Vec<u8>> = None;

    for hop in 0..3usize {
        let cur_redeem = build_hybrid_vault_redeem_script(&wkeys[hop].public_key, &rec_pk, min_cont);
        let next_redeem = build_hybrid_vault_redeem_script(&wkeys[hop + 1].public_key, &rec_pk, min_cont);
        let next_spk = pay_to_script_hash_script(&next_redeem);
        let pay_amt = 500_000_000u64; // 5.0 tKAS
        let hop_fee = 2_000_000u64;   // 0.02 tKAS
        let cont_val = cur_val - pay_amt - hop_fee;
        let cur_utxo = UtxoEntry::new(cur_val, cur_spk.clone(), 0, false, Some(cov_id));

        let mut htx = Transaction::new(
            1,
            vec![TransactionInput { previous_outpoint: cur_op, signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(15).into() }],
            vec![
                TransactionOutput { value: cont_val, script_public_key: next_spk.clone(), covenant: Some(CovenantBinding { authorizing_input: 0, covenant_id: cov_id }) },
                TransactionOutput::new(pay_amt, pay_to_address_script(&recip_addr)),
            ],
            0, Default::default(), 0, vec![],
        );

        let hr = SigHashReusedValuesUnsync::new();
        let hsh = calc_schnorr_signature_hash(&PopulatedTransaction::new(&htx, vec![cur_utxo.clone()]), 0, SIG_HASH_ALL, &hr);
        let (hsig, _, _) = wkeys[hop].sign(&tables, &hsh.as_bytes());
        // Branch 1 push: <wots_sig> <OP_TRUE>
        let hpush = ScriptBuilder::new().add_data(&hsig).unwrap().add_op(codes::OpTrue).unwrap().drain();
        htx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(cur_redeem.clone(), hpush, flags).unwrap();

        let (hunits, vm_us) = {
            let pop = PopulatedTransaction::new(&htx, vec![cur_utxo.clone()]);
            let t0 = Instant::now();
            let mut vm = TxScriptEngine::from_transaction_input(
                &pop, &htx.inputs[0], 0, &cur_utxo, EngineCtx::new(&cache).with_reused(&hr).with_pq_opcodes(true), flags,
            );
            vm.execute().unwrap();
            (vm.used_script_units(), t0.elapsed().as_secs_f64() * 1e6)
        };
        htx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(hunits).unwrap().into();

        // Adversarial check (a) on hop 0: tampered fast-path spend (1 sompi altered) -> MUST be rejected by live mempool
        if hop == 0 {
            let mut bad = htx.clone();
            bad.outputs[1].value -= 1;
            let res = client.submit_transaction(RpcTransaction::from(&bad), false).await;
            println!("  [PASS] Live mempool REJECTED tampered fast-path OpWotsC spend: {res:?}");
            assert!(res.is_err());
        }
        // Adversarial check (b) on hop 1: stale-witness replay from hop 0 -> MUST be rejected by live mempool
        if let Some(ref stale) = prev_wots_sig {
            if hop == 1 {
                let mut replay = htx.clone();
                let spush = ScriptBuilder::new().add_data(stale).unwrap().add_op(codes::OpTrue).unwrap().drain();
                replay.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(cur_redeem.clone(), spush, flags).unwrap();
                let res = client.submit_transaction(RpcTransaction::from(&replay), false).await;
                println!("  [PASS] Live mempool REJECTED stale-witness fast-path replay on hop 2: {res:?}");
                assert!(res.is_err());
            }
        }

        let nc = mc.calc_non_contextual_masses(&htx);
        let sm = mc.calc_contextual_masses(&PopulatedTransaction::new(&htx, vec![cur_utxo.clone()])).unwrap().storage_mass;
        let tx_bytes = kaspa_consensus_core::mass::transaction_estimated_serialized_size(&htx);
        let max_txs = (500_000 / nc.compute_mass).min(1_000_000 / nc.transient_mass);

        let hid = client.submit_transaction(RpcTransaction::from(&htx), false).await.expect("submit fast-path hop");
        let (hblk, hcnt, hdt) = mine_one_block(&client, &miner_addr).await;
        assert!(hcnt >= 2);
        println!(
            "  [PASS] Fast-Path Hop {} confirmed: txid={hid}, cont={:.2} tKAS, bytes={tx_bytes}, units={}, C={}, T={}, S={sm}, vm={vm_us:.1}us, blk={hdt:.2}ms, max_hon={max_txs}/blk, block={hblk}",
            hop + 1, cont_val as f64 / 1e8, hunits.0, nc.compute_mass, nc.transient_mass
        );
        writeln!(csv, "hop_{},fast_OpWotsC,{},{},{},{},{},{:.1},{:.2},{},CONFIRMED",
            hop + 1, tx_bytes, hunits.0, nc.compute_mass, nc.transient_mass, sm, vm_us, hdt, max_txs).unwrap();

        prev_wots_sig = Some(hsig);
        cur_op = TransactionOutpoint::new(hid, 0);
        cur_val = cont_val;
        cur_spk = next_spk;
    }

    // Step 3: Simulate 10-BPS DAG-conflict / lost-WOTS-state event at Hop 4 -> Execute Branch 2 (OpSphincs Sha2_128s Recovery Sweep!)
    println!("
--- Hop 4: Simulated DAG-Conflict / Lost-WOTS-State Event -> Branch 2 (OpSphincs Sha2_128s) Emergency Recovery ---");
    let rec_redeem = build_hybrid_vault_redeem_script(&wkeys[3].public_key, &rec_pk, min_cont);
    let rec_utxo = UtxoEntry::new(cur_val, cur_spk.clone(), 0, false, Some(cov_id));
    let rec_fee = 5_000_000u64; // 0.05 tKAS
    let swept_val = cur_val - rec_fee;

    let mut rec_tx = Transaction::new(
        1,
        vec![TransactionInput { previous_outpoint: cur_op, signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(25).into() }],
        vec![TransactionOutput::new(swept_val, pay_to_address_script(&recovery_addr))],
        0, Default::default(), 0, vec![],
    );
    let rr = SigHashReusedValuesUnsync::new();
    let rsh = calc_schnorr_signature_hash(&PopulatedTransaction::new(&rec_tx, vec![rec_utxo.clone()]), 0, SIG_HASH_ALL, &rr);
    let rsig = rec_sk.sign(&rsh.as_bytes()).to_bytes();
    // Branch 2 push: <sphincs_sig> <OP_FALSE>
    let rpush = ScriptBuilder::new().add_data(&rsig).unwrap().add_op(codes::OpFalse).unwrap().drain();
    rec_tx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(rec_redeem.clone(), rpush, flags).unwrap();

    let (runits, rvm_us) = {
        let pop = PopulatedTransaction::new(&rec_tx, vec![rec_utxo.clone()]);
        let t0 = Instant::now();
        let mut vm = TxScriptEngine::from_transaction_input(
            &pop, &rec_tx.inputs[0], 0, &rec_utxo, EngineCtx::new(&cache).with_reused(&rr).with_pq_opcodes(true), flags,
        );
        vm.execute().unwrap();
        (vm.used_script_units(), t0.elapsed().as_secs_f64() * 1e6)
    };
    rec_tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(runits).unwrap().into();

    // Adversarial check (c): tampered recovery-path OpSphincs spend (1 sompi altered)
    let mut bad_rec = rec_tx.clone();
    bad_rec.outputs[0].value -= 1;
    let res_c = client.submit_transaction(RpcTransaction::from(&bad_rec), false).await;
    println!("  [PASS] Live mempool REJECTED tampered recovery-path OpSphincs spend: {res_c:?}");
    assert!(res_c.is_err());

    // Adversarial check (d): wrong-key recovery attempt (attacker's Sha2_128s key)
    let mut wrong_key_tx = rec_tx.clone();
    let bad_sig = bad_rec_sk.sign(&rsh.as_bytes()).to_bytes();
    let wk_push = ScriptBuilder::new().add_data(&bad_sig).unwrap().add_op(codes::OpFalse).unwrap().drain();
    wrong_key_tx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(rec_redeem.clone(), wk_push, flags).unwrap();
    let res_d = client.submit_transaction(RpcTransaction::from(&wrong_key_tx), false).await;
    println!("  [PASS] Live mempool REJECTED wrong-key recovery-path attempt: {res_d:?}");
    assert!(res_d.is_err());

    // Execute valid Branch 2 recovery sweep!
    let rnc = mc.calc_non_contextual_masses(&rec_tx);
    let rsm = mc.calc_contextual_masses(&PopulatedTransaction::new(&rec_tx, vec![rec_utxo.clone()])).unwrap().storage_mass;
    let r_bytes = kaspa_consensus_core::mass::transaction_estimated_serialized_size(&rec_tx);
    let r_max_txs = (500_000 / rnc.compute_mass).min(1_000_000 / rnc.transient_mass);

    let rid = client.submit_transaction(RpcTransaction::from(&rec_tx), false).await.expect("submit recovery sweep");
    let (rblk, rcnt, rdt) = mine_one_block(&client, &miner_addr).await;
    assert!(rcnt >= 2);
    println!(
        "  [PASS] Recovery-Path Branch 2 (OpSphincs Sha2_128s) CONFIRMED: txid={rid}, swept={:.2} tKAS, bytes={r_bytes}, units={}, C={}, T={}, S={rsm}, vm={rvm_us:.1}us, blk={rdt:.2}ms, max_hon={r_max_txs}/blk, block={rblk}",
        swept_val as f64 / 1e8, runits.0, rnc.compute_mass, rnc.transient_mass
    );
    writeln!(csv, "hop_4_recovery,recovery_OpSphincs_Sha2_128s,{},{},{},{},{},{:.1},{:.2},{},CONFIRMED",
        r_bytes, runits.0, rnc.compute_mass, rnc.transient_mass, rsm, rvm_us, rdt, r_max_txs).unwrap();

    // Verify recovery address received exact swept_val AND subsequent fast-path spend of cur_op is rejected!
    let rec_utxos = client.get_utxos_by_addresses(vec![recovery_addr.clone()]).await.unwrap();
    let rec_bal: u64 = rec_utxos.iter().map(|e| e.utxo_entry.amount).sum();
    assert_eq!(rec_bal, swept_val, "Recovery address balance mismatch!");
    println!("  [PASS] Verified recovery address balance on-chain: {:.2} tKAS ({rec_bal} sompi)", rec_bal as f64 / 1e8);

    // Attempt stale fast-path spend of already-swept UTXO -> MUST fail
    let mut late_fast = Transaction::new(
        1,
        vec![TransactionInput { previous_outpoint: cur_op, signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(15).into() }],
        vec![
            TransactionOutput { value: cur_val - 502_000_000, script_public_key: cur_spk.clone(), covenant: Some(CovenantBinding { authorizing_input: 0, covenant_id: cov_id }) },
            TransactionOutput::new(500_000_000, pay_to_address_script(&recip_addr)),
        ],
        0, Default::default(), 0, vec![],
    );
    let lr = SigHashReusedValuesUnsync::new();
    let lsh = calc_schnorr_signature_hash(&PopulatedTransaction::new(&late_fast, vec![rec_utxo.clone()]), 0, SIG_HASH_ALL, &lr);
    let (lsig, _, _) = wkeys[3].sign(&tables, &lsh.as_bytes());
    let lpush = ScriptBuilder::new().add_data(&lsig).unwrap().add_op(codes::OpTrue).unwrap().drain();
    late_fast.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(rec_redeem, lpush, flags).unwrap();
    let late_res = client.submit_transaction(RpcTransaction::from(&late_fast), false).await;
    println!("  [PASS] Post-recovery fast-path spend of swept UTXO REJECTED: {late_res:?}");
    assert!(late_res.is_err());

    let final_dag = client.get_block_dag_info().await.unwrap();
    println!("
=== PASS 14 COMPLETE (final virtual_daa={}) ===", final_dag.virtual_daa_score);
}

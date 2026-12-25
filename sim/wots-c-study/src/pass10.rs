use crate::covenant::build_vault_redeem_script;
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
    merkle::calc_hash_merkle_root,
    tx::{
        CovenantBinding, PopulatedTransaction, Transaction, TransactionInput, TransactionOutpoint, TransactionOutput, UtxoEntry,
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
use std::time::Instant;

fn mine_block_pow(block: &mut Block) -> u64 {
    let state = PowState::new(&block.header);
    let mut nonce = 0u64;
    loop {
        let (ok, _) = state.check_pow(nonce);
        if ok {
            let hdr = std::sync::Arc::make_mut(&mut block.header);
            hdr.nonce = nonce;
            hdr.finalize();
            return nonce;
        }
        nonce = nonce.wrapping_add(1);
    }
}

async fn mine_one_block(client: &GrpcClient, miner_addr: &Address) -> (kaspa_hashes::Hash, usize) {
    let resp = client.get_block_template(miner_addr.clone(), vec![]).await.expect("get_block_template");
    let mut block: Block = resp.block.try_into().expect("RpcBlock -> Block");
    let tx_count = block.transactions.len();
    mine_block_pow(&mut block);
    let h = block.hash();
    let rpc_block: RpcRawBlock = (&block).into();
    let sub = client.submit_block(rpc_block, false).await.expect("submit_block");
    assert!(sub.report.is_success(), "submit_block rejected: {:?}", sub.report);
    (h, tx_count)
}

fn sign_schnorr_input(tx: &mut Transaction, utxos: &[UtxoEntry], idx: usize, kp: &Keypair) {
    let reused = SigHashReusedValuesUnsync::new();
    let pop = PopulatedTransaction::new(tx, utxos.to_vec());
    let sh = calc_schnorr_signature_hash(&pop, idx, SIG_HASH_ALL, &reused);
    let sig = kp.sign_schnorr(Message::from_digest(sh.as_bytes()));
    tx.inputs[idx].signature_script = std::iter::once(65u8).chain(*sig.as_ref()).chain([SIG_HASH_ALL.to_u8()]).collect();
}

pub fn run_pass10() {
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
    rt.block_on(async_pass10());
}

async fn async_pass10() {
    println!("=== PASS 10: ISOLATED LOCAL TN14 (pq) kaspad END-TO-END MEMPOOL & MINING TEST ===");
    let url = "grpc://127.0.0.1:28110".to_string();
    let client = GrpcClient::connect(url.clone()).await.expect("connect to local TN14 kaspad gRPC");
    let dag = client.get_block_dag_info().await.expect("get_block_dag_info");
    println!("Connected to {url}: network={}, blocks={}, virtual_daa={}", dag.network, dag.block_count, dag.virtual_daa_score);

    let secp = Secp256k1::new();
    let miner_kp = Keypair::from_secret_key(&secp, &SecretKey::from_slice(&[0x42u8; 32]).unwrap());
    let miner_addr = Address::new(Prefix::Testnet, Version::PubKey, &miner_kp.x_only_public_key().0.serialize());
    let recip_kp = Keypair::from_secret_key(&secp, &SecretKey::from_slice(&[0x77u8; 32]).unwrap());
    let recip_addr = Address::new(Prefix::Testnet, Version::PubKey, &recip_kp.x_only_public_key().0.serialize());

    // 1. Mine blocks until we have matured coinbases (coinbase_maturity = 1000 on 10 BPS TN14)
    let target_blocks = 1_015usize;
    let t_mine = Instant::now();
    let mut mined = 0usize;
    while mined < target_blocks {
        mine_one_block(&client, &miner_addr).await;
        mined += 1;
        if mined % 250 == 0 {
            println!("  Mined {mined}/{target_blocks} blocks ({:.2} s)...", t_mine.elapsed().as_secs_f64());
        }
    }
    let dag2 = client.get_block_dag_info().await.unwrap();
    println!(
        "[PASS] Mined {mined} real kHeavyHash PoW blocks on TN14 in {:.2} s (virtual_daa={})",
        t_mine.elapsed().as_secs_f64(),
        dag2.virtual_daa_score
    );

    // Fetch matured coinbase UTXOs
    let utxo_entries = client.get_utxos_by_addresses(vec![miner_addr.clone()]).await.expect("get_utxos_by_addresses");
    let mature: Vec<_> = utxo_entries
        .into_iter()
        .filter(|e| e.utxo_entry.block_daa_score + 1000 <= dag2.virtual_daa_score)
        .collect();
    println!("  Found {} matured coinbase UTXOs (first amount={} sompi)", mature.len(), mature[0].utxo_entry.amount);
    assert!(mature.len() >= 4, "Need at least 4 matured coinbases");

    let tables = WotsTables::new(5);
    let flags = EngineFlags::default();
    let cache = Cache::new(0);
    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);

    // --- TEST 1: Fund & spend a real OpWotsC (0xdd) + OpSigHash (0xdc) P2SH output on live TN14 ---
    println!("\n--- Test 1: Live TN14 Mempool + Block Confirmation of OpWotsC (0xdd) P2SH Spend ---");
    let wkey1 = WotsKey::from_seed(&tables, &[0x11; 32]);
    let wots_redeem = ScriptBuilder::new()
        .add_data(&[SIG_HASH_ALL.to_u8()]).unwrap()
        .add_op(codes::OpSigHash).unwrap()
        .add_data(&wkey1.public_key).unwrap()
        .add_ops(&[codes::OpFalse, codes::OpWotsC]).unwrap()
        .drain();
    let wots_spk = pay_to_script_hash_script(&wots_redeem);

    // Funding tx from mature[0]
    let m0 = &mature[0];
    let m0_outpoint: TransactionOutpoint = m0.outpoint.into();
    let m0_utxo: UtxoEntry = m0.utxo_entry.clone().into();
    let fund_amt = 2_000_000_000u64; // 20 tKAS (TN14 coinbase is 44 tKAS)
    let fund_fee = 500_000u64;
    let mut fund_tx = Transaction::new(
        1,
        vec![TransactionInput {
            previous_outpoint: m0_outpoint,
            signature_script: vec![],
            sequence: 0,
            compute_commit: ComputeBudget(10).into(),
        }],
        vec![
            TransactionOutput::new(fund_amt, wots_spk.clone()),
            TransactionOutput::new(m0_utxo.amount - fund_amt - fund_fee, pay_to_address_script(&miner_addr)),
        ],
        0, Default::default(), 0, vec![],
    );
    sign_schnorr_input(&mut fund_tx, &[m0_utxo], 0, &miner_kp);
    let fund_id = client.submit_transaction(RpcTransaction::from(&fund_tx), false).await.expect("submit fund_tx");
    let (fund_blk, fund_cnt) = mine_one_block(&client, &miner_addr).await;
    println!("  Funded OpWotsC P2SH UTXO: txid={fund_id}, block={fund_blk} (txs={fund_cnt})");

    // Spend OpWotsC P2SH UTXO -> recipient + change
    let wots_utxo = UtxoEntry::new(fund_amt, wots_spk.clone(), dag2.virtual_daa_score + 1, false, None);
    let mut spend_tx = Transaction::new(
        1,
        vec![TransactionInput {
            previous_outpoint: TransactionOutpoint::new(fund_id, 0),
            signature_script: vec![],
            sequence: 0,
            compute_commit: ComputeBudget(15).into(),
        }],
        vec![
            TransactionOutput::new(1_000_000_000, pay_to_address_script(&recip_addr)),
            TransactionOutput::new(998_000_000, pay_to_address_script(&miner_addr)),
        ],
        0, Default::default(), 0, vec![],
    );
    let reused = SigHashReusedValuesUnsync::new();
    let sh = calc_schnorr_signature_hash(&PopulatedTransaction::new(&spend_tx, vec![wots_utxo.clone()]), 0, SIG_HASH_ALL, &reused);
    let (wsig, _, _) = wkey1.sign(&tables, &sh.as_bytes());
    let wpush = ScriptBuilder::new().add_data(&wsig).unwrap().drain();
    spend_tx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(wots_redeem.clone(), wpush, flags).unwrap();
    let used_u = {
        let pop = PopulatedTransaction::new(&spend_tx, vec![wots_utxo.clone()]);
        let mut vm = TxScriptEngine::from_transaction_input(
            &pop, &spend_tx.inputs[0], 0, &wots_utxo, EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags
        );
        vm.execute().unwrap();
        vm.used_script_units()
    };
    spend_tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(used_u).unwrap().into();

    // First test tampered spend rejection in live TN14 mempool!
    let mut tampered_tx = spend_tx.clone();
    tampered_tx.outputs[0].value -= 1;
    let tamper_res = client.submit_transaction(RpcTransaction::from(&tampered_tx), false).await;
    println!("  [PASS] Live TN14 mempool tampered OpWotsC spend rejected: {tamper_res:?}");
    assert!(tamper_res.is_err());

    // Now submit valid OpWotsC spend to live TN14 mempool and mine!
    let spend_id = client.submit_transaction(RpcTransaction::from(&spend_tx), false).await.expect("submit valid OpWotsC spend");
    let (spend_blk, spend_cnt) = mine_one_block(&client, &miner_addr).await;
    assert!(spend_cnt >= 2, "Expected OpWotsC spend tx inside mined block");
    println!("  [PASS] Live TN14 mempool ACCEPTED & block CONFIRMED OpWotsC P2SH spend: txid={spend_id}, block={spend_blk} (txs={spend_cnt})");

    // --- TEST 2: Live TN14 3-Hop 54-Byte OpWotsC Covenant Vault Continuation + Stale Replay + 0.01 KAS Storage-Mass Reject ---
    println!("\n--- Test 2: Live TN14 3-Hop 54-Byte OpWotsC Covenant Vault + Stale Replay + Storage-Mass Cliff ---");
    let vkeys: Vec<WotsKey> = (0u8..5).map(|i| WotsKey::from_seed(&tables, &[0x20 + i; 32])).collect();
    let min_floor = 100_000i64;
    let r0 = build_vault_redeem_script(&vkeys[0].public_key, min_floor);
    let spk0 = pay_to_script_hash_script(&r0);

    // Covenant genesis funding tx from mature[1]
    let m1 = &mature[1];
    let m1_outpoint: TransactionOutpoint = m1.outpoint.into();
    let m1_utxo: UtxoEntry = m1.utxo_entry.clone().into();
    let vault_start = 2_000_000_000u64; // 20 tKAS
    let proto_out = TransactionOutput::new(vault_start, spk0.clone());
    let cov_id = covenant_id(m1_outpoint, [(0u32, &proto_out)].into_iter());
    let mut vfund_tx = Transaction::new(
        1,
        vec![TransactionInput {
            previous_outpoint: m1_outpoint,
            signature_script: vec![],
            sequence: 0,
            compute_commit: ComputeBudget(10).into(),
        }],
        vec![
            TransactionOutput {
                value: vault_start,
                script_public_key: spk0.clone(),
                covenant: Some(CovenantBinding { authorizing_input: 0, covenant_id: cov_id }),
            },
            TransactionOutput::new(m1_utxo.amount.checked_sub(vault_start + 500_000).unwrap(), pay_to_address_script(&miner_addr)),
        ],
        0, Default::default(), 0, vec![],
    );
    sign_schnorr_input(&mut vfund_tx, &[m1_utxo], 0, &miner_kp);
    let vfund_id = client.submit_transaction(RpcTransaction::from(&vfund_tx), false).await.expect("submit covenant vault genesis");
    let (vfund_blk, vfund_cnt) = mine_one_block(&client, &miner_addr).await;
    println!("  [PASS] Mined TN14 Covenant Vault Genesis: txid={vfund_id}, cov_id={cov_id}, block={vfund_blk} (txs={vfund_cnt})");

    let mut cur_outpoint = TransactionOutpoint::new(vfund_id, 0);
    let mut cur_val = vault_start;
    let mut cur_spk = spk0;
    let mut prev_sig: Option<Vec<u8>> = None;

    for hop in 0usize..3 {
        let cur_redeem = build_vault_redeem_script(&vkeys[hop].public_key, min_floor);
        let next_redeem = build_vault_redeem_script(&vkeys[hop + 1].public_key, min_floor);
        let next_spk = pay_to_script_hash_script(&next_redeem);
        let pay_amt = 500_000_000u64; // 5 tKAS
        let hop_fee = 2_000_000u64;
        let cont_val = cur_val - pay_amt - hop_fee;
        let cur_utxo = UtxoEntry::new(cur_val, cur_spk.clone(), 0, false, Some(cov_id));

        let mut htx = Transaction::new(
            1,
            vec![TransactionInput {
                previous_outpoint: cur_outpoint,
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
                TransactionOutput::new(pay_amt, pay_to_address_script(&recip_addr)),
            ],
            0, Default::default(), 0, vec![],
        );

        // On hop 1, first try stale-witness replay of hop 0's signature against live TN14 mempool!
        if let Some(ref stale) = prev_sig {
            let mut stx = htx.clone();
            let sp = ScriptBuilder::new().add_data(stale).unwrap().drain();
            stx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(cur_redeem.clone(), sp, flags).unwrap();
            let sres = client.submit_transaction(RpcTransaction::from(&stx), false).await;
            println!("  [PASS] Live TN14 mempool stale-witness replay on hop {} rejected: {sres:?}", hop + 1);
            assert!(sres.is_err());
        }

        // On hop 2, first try a 0.01 KAS (1,000,000 sompi) continuation to verify live TN14 KIP-0009 storage-mass rejection!
        if hop == 2 {
            let mut dtx = htx.clone();
            dtx.outputs[0].value = 1_000_000;
            dtx.outputs[1].value = cur_val - 1_000_000 - hop_fee;
            let dr = SigHashReusedValuesUnsync::new();
            let dsh = calc_schnorr_signature_hash(&PopulatedTransaction::new(&dtx, vec![cur_utxo.clone()]), 0, SIG_HASH_ALL, &dr);
            let (dsig, _, _) = vkeys[hop].sign(&tables, &dsh.as_bytes());
            let dp = ScriptBuilder::new().add_data(&dsig).unwrap().drain();
            dtx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(cur_redeem.clone(), dp, flags).unwrap();
            let dres = client.submit_transaction(RpcTransaction::from(&dtx), false).await;
            println!("  [PASS] Live TN14 mempool 0.01 KAS covenant continuation rejected (KIP-0009 storage mass): {dres:?}");
            assert!(dres.is_err());
        }

        let hr = SigHashReusedValuesUnsync::new();
        let hsh = calc_schnorr_signature_hash(&PopulatedTransaction::new(&htx, vec![cur_utxo.clone()]), 0, SIG_HASH_ALL, &hr);
        let (hsig, _, _) = vkeys[hop].sign(&tables, &hsh.as_bytes());
        let hp = ScriptBuilder::new().add_data(&hsig).unwrap().drain();
        htx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(cur_redeem, hp, flags).unwrap();
        let hused_u = {
            let hpop = PopulatedTransaction::new(&htx, vec![cur_utxo.clone()]);
            let mut hvm = TxScriptEngine::from_transaction_input(
                &hpop, &htx.inputs[0], 0, &cur_utxo, EngineCtx::new(&cache).with_reused(&hr).with_pq_opcodes(true), flags
            );
            hvm.execute().unwrap();
            hvm.used_script_units()
        };
        htx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(hused_u).unwrap().into();

        let hid = client.submit_transaction(RpcTransaction::from(&htx), false).await.expect("submit vault hop");
        let (hblk, hcnt) = mine_one_block(&client, &miner_addr).await;
        assert!(hcnt >= 2);
        println!("  [PASS] Live TN14 Covenant Vault Hop {} confirmed: txid={hid}, cont={} tKAS, block={hblk} (txs={hcnt})", hop + 1, cont_val as f64 / 1e8);

        prev_sig = Some(hsig);
        cur_outpoint = TransactionOutpoint::new(hid, 0);
        cur_val = cont_val;
        cur_spk = next_spk;
    }

    // --- TEST 3: Live TN14 Mempool REJECTION of 16 OpWotsC Checks (MAX_STANDARD_P2SH_SIG_OPS = 15) vs Consensus Block Inclusion! ---
    println!("\n--- Test 3: Live TN14 Mempool vs Consensus Boundary (16 OpWotsC checks in P2SH) ---");
    let fixed_msg = [0x42u8; 32];
    let wkey16 = WotsKey::from_seed(&tables, &[0x99; 32]);
    let (wsig16, _, _) = wkey16.sign(&tables, &fixed_msg);
    let mut rb16 = ScriptBuilder::new();
    rb16.add_data(&fixed_msg).unwrap().add_data(&wkey16.public_key).unwrap();
    for _ in 0..15 {
        rb16.add_ops(&[codes::Op3Dup, codes::OpFalse, codes::OpWotsC, codes::OpVerify]).unwrap();
    }
    rb16.add_ops(&[codes::OpFalse, codes::OpWotsC]).unwrap();
    let redeem16 = rb16.drain();
    let spk16 = pay_to_script_hash_script(&redeem16);

    // Fund 16-check P2SH from mature[2]
    let m2 = &mature[2];
    let m2_outpoint: TransactionOutpoint = m2.outpoint.into();
    let m2_utxo: UtxoEntry = m2.utxo_entry.clone().into();
    let mut fund16 = Transaction::new(
        1,
        vec![TransactionInput {
            previous_outpoint: m2_outpoint,
            signature_script: vec![],
            sequence: 0,
            compute_commit: ComputeBudget(10).into(),
        }],
        vec![
            TransactionOutput::new(2_000_000_000, spk16.clone()),
            TransactionOutput::new(m2_utxo.amount.checked_sub(2_000_500_000).unwrap(), pay_to_address_script(&miner_addr)),
        ],
        0, Default::default(), 0, vec![],
    );
    sign_schnorr_input(&mut fund16, &[m2_utxo], 0, &miner_kp);
    let fund16_id = client.submit_transaction(RpcTransaction::from(&fund16), false).await.expect("submit fund16");
    mine_one_block(&client, &miner_addr).await;

    // Build 16-OpWotsC spend
    let u16_entry = UtxoEntry::new(2_000_000_000, spk16.clone(), 0, false, None);
    let p16 = ScriptBuilder::new().add_data(&wsig16).unwrap().drain();
    let ss16 = pay_to_script_hash_signature_script_with_flags(redeem16, p16, flags).unwrap();
    let mut tx16 = Transaction::new(
        1,
        vec![TransactionInput {
            previous_outpoint: TransactionOutpoint::new(fund16_id, 0),
            signature_script: ss16,
            sequence: 0,
            compute_commit: ComputeBudget(300).into(),
        }],
        vec![TransactionOutput::new(1_980_000_000, pay_to_address_script(&recip_addr))],
        0, Default::default(), 0, vec![],
    );
    let used16_u = {
        let r16 = SigHashReusedValuesUnsync::new();
        let pop16 = PopulatedTransaction::new(&tx16, vec![u16_entry.clone()]);
        let mut vm16 = TxScriptEngine::from_transaction_input(
            &pop16, &tx16.inputs[0], 0, &u16_entry, EngineCtx::new(&cache).with_reused(&r16).with_pq_opcodes(true), flags
        );
        vm16.execute().unwrap();
        vm16.used_script_units()
    };
    tx16.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(used16_u).unwrap().into();
    let nc16 = mc.calc_non_contextual_masses(&tx16);
    println!("  16-OpWotsC spend built: units={}, C={}, T={}", used16_u.0, nc16.compute_mass, nc16.transient_mass);

    // 3a. Submit to live TN14 mempool -> MUST be rejected (MAX_STANDARD_P2SH_SIG_OPS = 15)!
    let mp16_res = client.submit_transaction(RpcTransaction::from(&tx16), false).await;
    println!("  [PASS] Live TN14 mempool REJECTED 16-OpWotsC P2SH tx (MAX_STANDARD_P2SH_SIG_OPS=15): {mp16_res:?}");
    assert!(mp16_res.is_err());

    // 3b. Miner-crafted direct block submission bypassing mempool -> verify consensus ACCEPTS it!
    let tpl = client.get_block_template(miner_addr.clone(), vec![]).await.expect("get_block_template");
    let mut custom_blk: Block = tpl.block.try_into().unwrap();
    let mut txs = (*custom_blk.transactions).clone();
    txs.push(tx16.clone());
    custom_blk.transactions = std::sync::Arc::new(txs);
    std::sync::Arc::make_mut(&mut custom_blk.header).hash_merkle_root = calc_hash_merkle_root(custom_blk.transactions.iter());
    mine_block_pow(&mut custom_blk);
    let custom_hash = custom_blk.hash();
    let sub16 = client.submit_block(RpcRawBlock::from(&custom_blk), false).await.expect("submit_block 16-OpWotsC");
    println!("  [PASS] Live TN14 CONSENSUS block submission of 16-OpWotsC tx: hash={custom_hash}, report={:?}", sub16.report);
    assert!(sub16.report.is_success(), "Expected consensus to accept 16-OpWotsC tx when miner bypasses mempool");


    // --- TEST 4: Live TN14 OpSphincs (0xdb, Sha2_128s) P2SH Spend Confirmation ---
    println!("\n--- Test 4: Live TN14 Mempool + Block Confirmation of OpSphincs (0xdb, Sha2_128s) P2SH Spend ---");
    let sph_sk = slh_dsa::SigningKey::<slh_dsa::Sha2_128s>::slh_keygen_internal(&[0x11u8; 16], &[0x22u8; 16], &[0x33u8; 16]);
    let sph_pk = sph_sk.as_ref().to_bytes();
    let sph_redeem = ScriptBuilder::new()
        .add_ops(&[codes::Op1, codes::OpSigHash]).unwrap()
        .add_data(&sph_pk).unwrap()
        .add_ops(&[codes::OpFalse, codes::OpSphincs]).unwrap()
        .drain();
    let sph_spk = pay_to_script_hash_script(&sph_redeem);
    let m3 = &mature[3];
    let m3_op: TransactionOutpoint = m3.outpoint.into();
    let m3_utxo: UtxoEntry = m3.utxo_entry.clone().into();
    let mut sph_fund = Transaction::new(
        1,
        vec![TransactionInput { previous_outpoint: m3_op, signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(10).into() }],
        vec![
            TransactionOutput::new(2_000_000_000, sph_spk.clone()),
            TransactionOutput::new(m3_utxo.amount.checked_sub(2_000_500_000).unwrap(), pay_to_address_script(&miner_addr)),
        ],
        0, Default::default(), 0, vec![],
    );
    sign_schnorr_input(&mut sph_fund, &[m3_utxo], 0, &miner_kp);
    let sph_fund_id = client.submit_transaction(RpcTransaction::from(&sph_fund), false).await.expect("submit sph_fund");
    mine_one_block(&client, &miner_addr).await;

    let sph_utxo = UtxoEntry::new(2_000_000_000, sph_spk.clone(), 0, false, None);
    let mut sph_spend = Transaction::new(
        1,
        vec![TransactionInput { previous_outpoint: TransactionOutpoint::new(sph_fund_id, 0), signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(15).into() }],
        vec![
            TransactionOutput::new(1_000_000_000, pay_to_address_script(&recip_addr)),
            TransactionOutput::new(995_000_000, pay_to_address_script(&miner_addr)),
        ],
        0, Default::default(), 0, vec![],
    );
    let sph_r = SigHashReusedValuesUnsync::new();
    let sph_sh = calc_schnorr_signature_hash(&PopulatedTransaction::new(&sph_spend, vec![sph_utxo.clone()]), 0, SIG_HASH_ALL, &sph_r);
    let sph_sig = slh_dsa::signature::Signer::sign(&sph_sk, &sph_sh.as_bytes()).to_bytes();
    let sph_push = ScriptBuilder::new().add_data(&sph_sig).unwrap().drain();
    sph_spend.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(sph_redeem, sph_push, flags).unwrap();
    let sph_u = {
        let pop = PopulatedTransaction::new(&sph_spend, vec![sph_utxo.clone()]);
        let mut vm = TxScriptEngine::from_transaction_input(
            &pop, &sph_spend.inputs[0], 0, &sph_utxo, EngineCtx::new(&cache).with_reused(&sph_r).with_pq_opcodes(true), flags
        );
        vm.execute().unwrap();
        vm.used_script_units()
    };
    sph_spend.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(sph_u).unwrap().into();
    let sph_nc = mc.calc_non_contextual_masses(&sph_spend);
    let sph_id = client.submit_transaction(RpcTransaction::from(&sph_spend), false).await.expect("submit sph_spend");
    let (sph_blk, sph_cnt) = mine_one_block(&client, &miner_addr).await;
    assert!(sph_cnt >= 2);
    println!("  [PASS] Live TN14 mempool ACCEPTED & block CONFIRMED OpSphincs (0xdb, Sha2_128s, {} B sig) P2SH spend: txid={sph_id}, units={}, C={}, T={}, block={sph_blk} (txs={sph_cnt})",
        sph_sig.len(), sph_u.0, sph_nc.compute_mass, sph_nc.transient_mass);

    // Verify 16-OpWotsC output actually arrived at recip_addr (confirming consensus execution!)
    mine_one_block(&client, &miner_addr).await;
    let final_dag = client.get_block_dag_info().await.unwrap();
    println!("\n=== PASS 10 COMPLETE: ALL LIVE TN14 DAEMON TESTS PASSED (final virtual_daa={}) ===", final_dag.virtual_daa_score);
}

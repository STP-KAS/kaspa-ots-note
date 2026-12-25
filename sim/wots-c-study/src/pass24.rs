use kaspa_addresses::{Address, Prefix, Version};
use kaspa_consensus_core::block::Block;
use kaspa_consensus_core::config::params::TESTNET14_PARAMS;
use kaspa_consensus_core::constants::TX_VERSION;
use kaspa_consensus_core::hashing::sighash::{SigHashReusedValuesUnsync, calc_schnorr_signature_hash};
use kaspa_consensus_core::hashing::sighash_type::SIG_HASH_ALL;
use kaspa_consensus_core::mass::{ComputeBudget, MassCalculator};
use kaspa_consensus_core::tx::{
    PopulatedTransaction, Transaction, TransactionInput, TransactionOutput, UtxoEntry,
};
use kaspa_grpc_client::GrpcClient;
use kaspa_pow::State as PowState;
use kaspa_rpc_core::RpcRawBlock;
use kaspa_rpc_core::api::rpc::RpcApi;
use kaspa_txscript::pay_to_address_script;
use secp256k1::{Keypair, Message, Secp256k1, SecretKey};
use std::time::Duration;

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

fn sign_schnorr(tx: &mut Transaction, utxos: &[UtxoEntry], idx: usize, kp: &Keypair) {
    let reused = SigHashReusedValuesUnsync::new();
    let pop = PopulatedTransaction::new(tx, utxos.to_vec());
    let sh = calc_schnorr_signature_hash(&pop, idx, SIG_HASH_ALL, &reused);
    let sig = kp.sign_schnorr(Message::from_digest(sh.as_bytes()));
    tx.inputs[idx].signature_script = std::iter::once(65u8).chain(*sig.as_ref()).chain([SIG_HASH_ALL.to_u8()]).collect();
}

pub fn run_pass24() {
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
    rt.block_on(run_pass24_async());
}

async fn run_pass24_async() {
    let step = std::env::var("PASS24_STEP").unwrap_or_else(|_| "init".to_string());
    let url = std::env::var("TN14_RPC_URL").unwrap_or_else(|_| "grpc://127.0.0.1:28110".to_string());
    let client = GrpcClient::connect(url.clone()).await.expect("connect Node A");

    let secp = Secp256k1::new();
    let sk = SecretKey::from_slice(&[0x55u8; 32]).unwrap();
    let kp = Keypair::from_secret_key(&secp, &sk);
    let (xonly, _) = kp.x_only_public_key();
    let addr = Address::new(Prefix::Testnet, Version::PubKey, &xonly.serialize());
    let spk = pay_to_address_script(&addr);
    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);

    match step.as_str() {
        "init" => {
            for _ in 0..1080 {
                let tpl = client.get_block_template(addr.clone(), vec![]).await.unwrap();
                let blk = craft_block(tpl.block.try_into().unwrap(), vec![]);
                let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
                assert!(sub.report.is_success());
            }
            let dag = client.get_block_dag_info().await.unwrap();
            let hdr = client.get_block(dag.sink, false).await.unwrap().header;
            println!("INIT OK: DAA={} sink={} utxo_commitment={}", dag.virtual_daa_score, dag.sink, hdr.utxo_commitment);
        }
        "churn" => {
            let n_blocks: usize = std::env::var("PASS24_BLOCKS").ok().and_then(|s| s.parse().ok()).unwrap_or(15);
            let allow_err = std::env::var("PASS24_ALLOW_KILL").unwrap_or_default() == "1";
            let mut accepted = 0usize;
            for _ in 0..n_blocks {
                let dag = match client.get_block_dag_info().await {
                    Ok(d) => d,
                    Err(_) if allow_err => break,
                    Err(e) => panic!("dag info err: {:?}", e),
                };
                let utxos = match client.get_utxos_by_addresses(vec![addr.clone()]).await {
                    Ok(u) => u,
                    Err(_) if allow_err => break,
                    Err(e) => panic!("utxos err: {:?}", e),
                };
                let spendable: Vec<_> = utxos.into_iter()
                    .filter(|e| (!e.utxo_entry.is_coinbase || e.utxo_entry.block_daa_score + 1000 <= dag.virtual_daa_score) && e.utxo_entry.amount >= 400_000_000)
                    .take(5)
                    .collect();
                let mut txs = Vec::new();
                for e in spendable {
                    let op = e.outpoint.into();
                    let ent: UtxoEntry = e.utxo_entry.into();
                    let out_amt = (ent.amount - 10_000_000) / 2;
                    let outs: Vec<TransactionOutput> = (0..2).map(|_| TransactionOutput::new(out_amt, spk.clone())).collect();
                    let mut tx = Transaction::new(
                        1,
                        vec![TransactionInput { previous_outpoint: op, signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(10).into() }],
                        outs, 0, Default::default(), 0, vec![],
                    );
                    sign_schnorr(&mut tx, &[ent.clone()], 0, &kp);
                    let pop = PopulatedTransaction::new(&tx, vec![ent]);
                    tx.set_mass(mc.calc_contextual_masses(&pop).unwrap().storage_mass);
                    txs.push(tx);
                }
                let tpl = match client.get_block_template(addr.clone(), vec![]).await {
                    Ok(t) => t,
                    Err(_) if allow_err => break,
                    Err(e) => panic!("tpl err: {:?}", e),
                };
                let blk = craft_block(tpl.block.try_into().unwrap(), txs);
                match client.submit_block(RpcRawBlock::from(&blk), false).await {
                    Ok(sub) => { assert!(sub.report.is_success(), "churn reject: {:?}", sub.report); accepted += 1; }
                    Err(_) if allow_err => break,
                    Err(e) => panic!("submit err: {:?}", e),
                }
            }
            if let Ok(dag) = client.get_block_dag_info().await {
                if let Ok(b) = client.get_block(dag.sink, false).await {
                    println!("CHURN OK: accepted={} DAA={} sink={} utxo_commitment={}", accepted, dag.virtual_daa_score, dag.sink, b.header.utxo_commitment);
                    return;
                }
            }
            println!("CHURN INTERRUPTED (SIGKILL): accepted_before_kill={}", accepted);
        }
        "verify" => {
            let url_b = std::env::var("TN14_RPC_URL_B").expect("TN14_RPC_URL_B");
            let client_b = GrpcClient::connect(url_b).await.expect("connect Node B");
            let dag_a = client.get_block_dag_info().await.unwrap();
            let hdr_a = client.get_block(dag_a.sink, false).await.unwrap().header;
            let mut ok = false;
            for _ in 0..160 {
                let dag_b = client_b.get_block_dag_info().await.unwrap();
                if dag_b.sink == dag_a.sink {
                    let hdr_b = client_b.get_block(dag_b.sink, false).await.unwrap().header;
                    assert_eq!(hdr_b.utxo_commitment, hdr_a.utxo_commitment, "CRASH-RECOVERY QUHASH MISMATCH!");
                    println!("VERIFY BIT-EXACT MATCH: DAA={} sink={} utxo_commitment={}", dag_a.virtual_daa_score, dag_a.sink, hdr_a.utxo_commitment);
                    ok = true;
                    break;
                }
                tokio::time::sleep(Duration::from_millis(250)).await;
            }
            assert!(ok, "Node B did not converge to Node A after crash-recovery cycles!");
        }
        other => panic!("unknown PASS24_STEP: {}", other),
    }
}

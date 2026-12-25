use kaspa_addresses::{Address, Prefix, Version};
use kaspa_consensus_core::block::Block;
use kaspa_consensus_core::config::params::TESTNET14_PARAMS;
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
use std::time::{Duration, Instant};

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

pub fn run_pass25() {
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
    rt.block_on(run_pass25_async());
}

async fn run_pass25_async() {
    let step = std::env::var("PASS25_STEP").unwrap_or_else(|_| "advance".to_string());
    let url_a = std::env::var("TN14_RPC_URL_A").unwrap_or_else(|_| "grpc://127.0.0.1:28110".to_string());
    let client_a = GrpcClient::connect(url_a).await.expect("connect Node A");

    let secp = Secp256k1::new();
    let sk = SecretKey::from_slice(&[0x66u8; 32]).unwrap();
    let kp = Keypair::from_secret_key(&secp, &sk);
    let (xonly, _) = kp.x_only_public_key();
    let addr = Address::new(Prefix::Testnet, Version::PubKey, &xonly.serialize());
    let spk = pay_to_address_script(&addr);
    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);

    match step.as_str() {
        "advance" => {
            let init_dag = client_a.get_block_dag_info().await.unwrap();
            let genesis_pp = init_dag.pruning_point_hash;
            let mut last_pp = genesis_pp;
            let mut pp_moves = 0usize;
            let mut total_blocks = 0usize;
            let mut total_txs = 0usize;
            let t0 = Instant::now();

            // Advance past at least 2 pruning points with real UTXO churn in every block after maturity=10!
            while pp_moves < 2 && total_blocks < 800 {
                let dag = client_a.get_block_dag_info().await.unwrap();
                let mut txs = Vec::new();
                if dag.virtual_daa_score >= 15 {
                    let utxos = client_a.get_utxos_by_addresses(vec![addr.clone()]).await.unwrap();
                    let spendable: Vec<_> = utxos.into_iter()
                        .filter(|e| (!e.utxo_entry.is_coinbase || e.utxo_entry.block_daa_score + 10 <= dag.virtual_daa_score) && e.utxo_entry.amount >= 400_000_000)
                        .take(4)
                        .collect();
                    for e in spendable {
                        let op = e.outpoint.into();
                        let ent: UtxoEntry = e.utxo_entry.into();
                        let out_amt = (ent.amount - 10_000_000) / 2;
                        let outs = vec![TransactionOutput::new(out_amt, spk.clone()), TransactionOutput::new(out_amt, spk.clone())];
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
                }
                total_txs += txs.len();
                let tpl = client_a.get_block_template(addr.clone(), vec![]).await.unwrap();
                let blk = craft_block(tpl.block.try_into().unwrap(), txs);
                let sub = client_a.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
                assert!(sub.report.is_success(), "advance blk {} reject: {:?}", total_blocks, sub.report);
                total_blocks += 1;

                if total_blocks % 25 == 0 {
                    let d = client_a.get_block_dag_info().await.unwrap();
                    if d.pruning_point_hash != last_pp {
                        pp_moves += 1;
                        let pp_hdr = client_a.get_block(d.pruning_point_hash, false).await.unwrap().header;
                        println!("  [PP Move #{}] block={} DAA={} pp={} pp_quhash={}", pp_moves, total_blocks, d.virtual_daa_score, d.pruning_point_hash, pp_hdr.utxo_commitment);
                        last_pp = d.pruning_point_hash;
                    }
                }
            }
            assert!(pp_moves >= 2, "pruning point did not advance twice in {} blocks!", total_blocks);
            let final_dag = client_a.get_block_dag_info().await.unwrap();
            let tip_hdr = client_a.get_block(final_dag.sink, false).await.unwrap().header;
            let pp_hdr = client_a.get_block(final_dag.pruning_point_hash, false).await.unwrap().header;
            let live_utxos = client_a.get_utxos_by_addresses(vec![addr.clone()]).await.unwrap().len();
            println!("NODE A READY ({:.2}s): blocks={} churn_txs={} live_utxos={} pp_moves={} DAA={} pp={} pp_quhash={} tip_quhash={}",
                t0.elapsed().as_secs_f64(), total_blocks, total_txs, live_utxos, pp_moves,
                final_dag.virtual_daa_score, final_dag.pruning_point_hash, pp_hdr.utxo_commitment, tip_hdr.utxo_commitment);
        }
        "verify_peer" => {
            let label = std::env::var("PASS25_LABEL").unwrap_or_else(|_| "Node B".to_string());
            let url_peer = std::env::var("TN14_RPC_URL_PEER").expect("TN14_RPC_URL_PEER");
            let client_p = GrpcClient::connect(url_peer).await.expect("connect peer");
            let dag_a = client_a.get_block_dag_info().await.unwrap();
            let hdr_a = client_a.get_block(dag_a.sink, false).await.unwrap().header;
            let pp_a = client_a.get_block(dag_a.pruning_point_hash, false).await.unwrap().header;
            let t0 = Instant::now();
            let mut ok = false;
            for _ in 0..240 {
                let dag_p = client_p.get_block_dag_info().await.unwrap();
                if dag_p.sink == dag_a.sink && dag_p.pruning_point_hash == dag_a.pruning_point_hash {
                    let hdr_p = client_p.get_block(dag_p.sink, false).await.unwrap().header;
                    let pp_p = client_p.get_block(dag_p.pruning_point_hash, false).await.unwrap().header;
                    assert_eq!(pp_p.utxo_commitment, pp_a.utxo_commitment, "{} PP QuHash mismatch!", label);
                    assert_eq!(hdr_p.utxo_commitment, hdr_a.utxo_commitment, "{} Tip QuHash mismatch!", label);
                    println!("{} VERIFIED ({:.2}s): DAA={} pp={} pp_quhash={} tip_quhash={} (BIT-EXACT MATCH!)",
                        label, t0.elapsed().as_secs_f64(), dag_p.virtual_daa_score, dag_p.pruning_point_hash, pp_p.utxo_commitment, hdr_p.utxo_commitment);
                    ok = true;
                    break;
                }
                tokio::time::sleep(Duration::from_millis(250)).await;
            }
            assert!(ok, "{} did not converge to Node A within 60s!", label);
        }
        other => panic!("unknown PASS25_STEP: {}", other),
    }
}

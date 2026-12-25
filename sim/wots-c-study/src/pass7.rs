use crate::covenant::build_vault_redeem_script;
use crate::wots::{WotsKey, WotsTables};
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
use rayon::prelude::*;
use secp256k1::{Keypair, Message, Secp256k1, SecretKey};
use slh_dsa::{Shake128f, SigningKey, signature::Signer};
use std::hint::black_box;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
enum TxKind {
    Schnorr2In1,
    Wots1In2,
    Wots2In1,
    WotsVault,
    SphincsShake128f,
    WotsSmallOut, // 1 KAS output -> high storage mass!
}

struct TemplateTx {
    kind: TxKind,
    tx: Transaction,
    utxos: Vec<UtxoEntry>,
    compute: u64,
    transient: u64,
    storage: u64,
    norm_mass: u64,
    bytes: u64,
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
    b[4] = 7;
    Keypair::from_secret_key(&secp, &SecretKey::from_slice(&b).unwrap())
}

fn build_templates(tables: &WotsTables, mc: &MassCalculator) -> Vec<TemplateTx> {
    let flags = EngineFlags::default();
    let cache = Cache::new(0);
    let mut out = Vec::new();

    let finalize = |kind: TxKind, tx: Transaction, utxos: Vec<UtxoEntry>| -> TemplateTx {
        let nc = mc.calc_non_contextual_masses(&tx);
        let pop = PopulatedTransaction::new(&tx, utxos.clone());
        let ctx = mc.calc_contextual_masses(&pop).unwrap();
        let norm_mass = nc.compute_mass.max((nc.transient_mass + 1) / 2).max(ctx.storage_mass);
        let bytes = transaction_estimated_serialized_size(&tx);
        TemplateTx {
            kind,
            tx,
            utxos,
            compute: nc.compute_mass,
            transient: nc.transient_mass,
            storage: ctx.storage_mass,
            norm_mass,
            bytes,
        }
    };

    // 1. Schnorr 2-in/1-out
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
        out.push(finalize(TxKind::Schnorr2In1, tx, utxos));
    }

    // Helper for WOTS+C P2SH
    let make_wots = |kind: TxKind, nonce: u32, n_in: usize, in_val: u64, out_vals: &[u64]| -> TemplateTx {
        let mut keys = Vec::new();
        let mut redeems = Vec::new();
        let mut utxos = Vec::new();
        let mut inputs = Vec::new();
        for i in 0..n_in {
            let s = *blake3::hash(format!("p7-wots-{nonce}-{i}").as_bytes()).as_bytes();
            let k = WotsKey::from_seed(tables, &s);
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
                compute_commit: ComputeBudget(15).into(),
            });
            keys.push(k);
            redeems.push(r);
        }
        let outputs: Vec<TransactionOutput> = out_vals.iter().enumerate().map(|(i, &v)| {
            let kp = schnorr_kp(nonce * 10 + i as u32 + 50);
            let a = Address::new(Prefix::Mainnet, Version::PubKey, &kp.x_only_public_key().0.serialize());
            TransactionOutput::new(v, pay_to_address_script(&a))
        }).collect();
        let mut tx = Transaction::new(1, inputs, outputs, 0, Default::default(), 0, vec![]);
        let reused = SigHashReusedValuesUnsync::new();
        for i in 0..n_in {
            let pop = PopulatedTransaction::new(&tx, utxos.clone());
            let sh = calc_schnorr_signature_hash(&pop, i, SIG_HASH_ALL, &reused);
            let (sig, _, _) = keys[i].sign(tables, &sh.as_bytes());
            let push = ScriptBuilder::new().add_data(&sig).unwrap().drain();
            tx.inputs[i].signature_script = pay_to_script_hash_signature_script_with_flags(redeems[i].clone(), push, flags).unwrap();
            let pop2 = PopulatedTransaction::new(&tx, utxos.clone());
            let mut vm = TxScriptEngine::from_transaction_input(
                &pop2, &tx.inputs[i], i, &utxos[i], EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags
            );
            vm.execute().unwrap();
            tx.inputs[i].compute_commit = ComputeBudget::checked_covering_script_units(vm.used_script_units()).unwrap().into();
        }
        finalize(kind, tx, utxos)
    };

    out.push(make_wots(TxKind::Wots1In2, 20, 1, 10_000_000_000, &[5_000_000_000, 4_999_990_000]));
    out.push(make_wots(TxKind::Wots2In1, 21, 2, 5_000_000_000, &[9_999_990_000]));
    out.push(make_wots(TxKind::WotsSmallOut, 22, 1, 200_000_000, &[100_000_000, 99_990_000]));

    // 4. WOTS+C 54-byte Covenant Vault (1-in/2-out, 100 -> 90 + 10 KAS)
    {
        let k0 = WotsKey::from_seed(tables, &[0x31; 32]);
        let k1 = WotsKey::from_seed(tables, &[0x32; 32]);
        let r0 = build_vault_redeem_script(&k0.public_key, 100_000_000);
        let r1 = build_vault_redeem_script(&k1.public_key, 100_000_000);
        let cov_id = Hash::from_bytes([0xcc; 32]);
        let u0 = UtxoEntry::new(10_000_000_000, pay_to_script_hash_script(&r0), 0, false, Some(cov_id));
        let ao = Address::new(Prefix::Mainnet, Version::PubKey, &schnorr_kp(77).x_only_public_key().0.serialize());
        let mut tx = Transaction::new(
            1,
            vec![TransactionInput { previous_outpoint: outpoint(0, 77), signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(15).into() }],
            vec![
                TransactionOutput {
                    value: 9_000_000_000,
                    script_public_key: pay_to_script_hash_script(&r1),
                    covenant: Some(CovenantBinding { authorizing_input: 0, covenant_id: cov_id }),
                },
                TransactionOutput::new(999_990_000, pay_to_address_script(&ao)),
            ],
            0, Default::default(), 0, vec![],
        );
        let reused = SigHashReusedValuesUnsync::new();
        let pop = PopulatedTransaction::new(&tx, vec![u0.clone()]);
        let sh = calc_schnorr_signature_hash(&pop, 0, SIG_HASH_ALL, &reused);
        let (sig, _, _) = k0.sign(tables, &sh.as_bytes());
        let push = ScriptBuilder::new().add_data(&sig).unwrap().drain();
        tx.inputs[0].signature_script = pay_to_script_hash_signature_script_with_flags(r0, push, flags).unwrap();
        let pop2 = PopulatedTransaction::new(&tx, vec![u0.clone()]);
        let mut vm = TxScriptEngine::from_transaction_input(
            &pop2, &tx.inputs[0], 0, &u0, EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags
        );
        vm.execute().unwrap();
        tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(vm.used_script_units()).unwrap().into();
        out.push(finalize(TxKind::WotsVault, tx, vec![u0]));
    }

    // 5. OpSphincs (Shake128f, tag 0x03) + OpSigHash P2SH (1-in/2-out, 100 -> 50 + 50 KAS)
    {
        let sk = SigningKey::<Shake128f>::slh_keygen_internal(&[2; 16], &[3; 16], &[4; 16]);
        let pk = sk.as_ref().to_bytes();
        let r = ScriptBuilder::new()
            .add_data(&[SIG_HASH_ALL.to_u8()]).unwrap()
            .add_op(codes::OpSigHash).unwrap()
            .add_data(&pk).unwrap()
            .add_i64(0x03).unwrap()
            .add_op(codes::OpSphincs).unwrap()
            .drain();
        let u0 = UtxoEntry::new(10_000_000_000, pay_to_script_hash_script(&r), 0, false, None);
        let a1 = Address::new(Prefix::Mainnet, Version::PubKey, &schnorr_kp(88).x_only_public_key().0.serialize());
        let a2 = Address::new(Prefix::Mainnet, Version::PubKey, &schnorr_kp(89).x_only_public_key().0.serialize());
        let mut tx = Transaction::new(
            1,
            vec![TransactionInput { previous_outpoint: outpoint(0, 88), signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(25).into() }],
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
        out.push(finalize(TxKind::SphincsShake128f, tx, vec![u0]));
    }

    out
}

fn validate_tx(t: &TemplateTx) {
    let cache = Cache::new(0);
    let flags = EngineFlags::default();
    let pop = PopulatedTransaction::new(&t.tx, t.utxos.clone());
    let reused = SigHashReusedValuesUnsync::new();
    for i in 0..t.tx.inputs.len() {
        let mut vm = TxScriptEngine::from_transaction_input(
            &pop, &t.tx.inputs[i], i, &t.utxos[i], EngineCtx::new(&cache).with_reused(&reused).with_pq_opcodes(true), flags
        );
        black_box(vm.execute().unwrap());
    }
}

struct MempoolItem {
    tmpl_idx: usize,
    feerate_per_gram: u64,
}

fn run_regime(name: &str, templates: &[TemplateTx], arrivals_per_block: &[(usize, usize, u64)]) {
    // 100 blocks = 10 seconds at 10 BPS
    let n_blocks = 100usize;
    let mut mempool: Vec<MempoolItem> = Vec::new();
    let mut total_txs = 0usize;
    let mut total_bytes = 0u64;
    let mut sum_c = 0u64;
    let mut sum_t = 0u64;
    let mut sum_s = 0u64;
    let mut packed_by_tmpl = vec![0usize; templates.len()];
    let mut single_ms_vec = Vec::with_capacity(n_blocks);
    let mut par_ms_vec = Vec::with_capacity(n_blocks);
    let mut max_mempool_bytes = 0u64;

    for blk in 0..n_blocks {
        // Arrivals
        for &(ti, count, base_feerate) in arrivals_per_block {
            for j in 0..count {
                // deterministic fee jitter around base_feerate
                let jitter = ((blk * 31 + j * 17 + ti * 13) % 5) as u64;
                mempool.push(MempoolItem { tmpl_idx: ti, feerate_per_gram: base_feerate + jitter });
            }
        }
        // Sort mempool descending by feerate_per_gram
        mempool.sort_by(|a, b| b.feerate_per_gram.cmp(&a.feerate_per_gram));

        // Greedy block packing under (500k C, 1M T, 500k S)
        let mut bc = 0u64;
        let mut bt = 0u64;
        let mut bs = 0u64;
        let mut block_txs: Vec<usize> = Vec::new();
        let mut remaining: Vec<MempoolItem> = Vec::with_capacity(mempool.len());

        for item in mempool.drain(..) {
            let t = &templates[item.tmpl_idx];
            if bc + t.compute <= 500_000 && bt + t.transient <= 1_000_000 && bs + t.storage <= 500_000 {
                bc += t.compute;
                bt += t.transient;
                bs += t.storage;
                total_bytes += t.bytes;
                packed_by_tmpl[item.tmpl_idx] += 1;
                block_txs.push(item.tmpl_idx);
            } else {
                remaining.push(item);
            }
        }
        mempool = remaining;
        let mp_bytes: u64 = mempool.iter().map(|it| templates[it.tmpl_idx].bytes).sum();
        if mp_bytes > max_mempool_bytes {
            max_mempool_bytes = mp_bytes;
        }
        total_txs += block_txs.len();
        sum_c += bc;
        sum_t += bt;
        sum_s += bs;

        // Time real script validation of every transaction in the block (single-threaded AND 8-core parallel)
        // To keep 100 blocks fast while exact, validate all blocks for single & parallel!
        let t0 = Instant::now();
        for &ti in &block_txs {
            validate_tx(&templates[ti]);
        }
        single_ms_vec.push(t0.elapsed().as_secs_f64() * 1e3);

        let t1 = Instant::now();
        block_txs.par_iter().for_each(|&ti| {
            validate_tx(&templates[ti]);
        });
        par_ms_vec.push(t1.elapsed().as_secs_f64() * 1e3);
    }

    single_ms_vec.sort_by(|a, b| a.partial_cmp(b).unwrap());
    par_ms_vec.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let s_med = single_ms_vec[n_blocks / 2];
    let s_p99 = single_ms_vec[99];
    let p_med = par_ms_vec[n_blocks / 2];
    let p_p99 = par_ms_vec[99];
    let tps = total_txs as f64 / 10.0;
    let mb_s = (total_bytes as f64) / (10.0 * 1_000_000.0);

    println!("\n  Regime: {name}");
    println!("    100 blocks (10 s @ 10 BPS): total_txs={total_txs} ({tps:.1} TPS), bandwidth={mb_s:.2} MB/s");
    println!(
        "    Avg block mass: C={:.0}/500k ({:.1}%), T={:.0}/1M ({:.1}%), S={:.0}/500k ({:.1}%)",
        sum_c as f64 / 100.0, (sum_c as f64 / 500_000.0),
        sum_t as f64 / 100.0, (sum_t as f64 / 1_000_000.0),
        sum_s as f64 / 100.0, (sum_s as f64 / 500_000.0)
    );
    println!("    1-thread block validate: median={s_med:.2} ms, p99={s_p99:.2} ms (vs 100 ms budget)");
    println!("    8-core   block validate: median={p_med:.2} ms, p99={p_p99:.2} ms (vs 100 ms budget)");
    println!("    End mempool backlog: {} txs ({:.2} MB peak backlog)", mempool.len(), max_mempool_bytes as f64 / 1e6);
    println!(
        "    Packed mix: Schnorr2in1={}, Wots1in2={}, Wots2in1={}, WotsSmallOut={}, WotsVault={}, Sphincs={}",
        packed_by_tmpl[0], packed_by_tmpl[1], packed_by_tmpl[2], packed_by_tmpl[3], packed_by_tmpl[4], packed_by_tmpl[5]
    );
}

pub fn run_pass7() {
    println!("=== PASS 7: 10-BPS 100-BLOCK MIXED-TRAFFIC & MEMPOOL-PACKING SIMULATION ===");
    let tables = WotsTables::new(5);
    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);
    let templates = build_templates(&tables, &mc);

    println!("  Template table:");
    let names = ["Schnorr2In1", "Wots1In2(50K)", "Wots2In1(50K)", "WotsSmall(1K)", "WotsVault(90K)", "SphincsShake128f"];
    for (i, t) in templates.iter().enumerate() {
        println!(
            "    [{i}] {:<16} | bytes={:5} | C={:5} T={:5} S={:5} | norm_max={:5}",
            names[i], t.bytes, t.compute, t.transient, t.storage, t.norm_mass
        );
    }

    // Regime 1: 100% OpWotsC P2SH (1-in/2-out, non-dust) at saturation
    run_regime("1. 100% OpWotsC P2SH (1-in/2-out, 50 KAS)", &templates, &[(1, 130, 10)]);

    // Regime 2: Realistic PQ transition mix (50% Schnorr, 25% Wots1in2, 15% WotsVault, 10% Sphincs)
    run_regime(
        "2. Mixed PQ Transition (50% Schnorr / 25% WOTS+C / 15% Vault / 10% SLH-DSA)",
        &templates,
        &[(0, 60, 10), (1, 30, 10), (4, 18, 10), (5, 12, 10)],
    );

    // Regime 3: Congested 2x-demand fee-market with storage-mass pressure (small-output WOTS+C competing with high-fee Schnorr/WOTS+C/Vault/Sphincs)
    run_regime(
        "3. Congested 2x-Demand Fee Market (Schnorr fee=20, Vault fee=18, WOTS+C fee=12, SmallOut fee=15, SLH-DSA fee=8)",
        &templates,
        &[(0, 100, 20), (4, 50, 18), (3, 40, 15), (1, 80, 12), (5, 30, 8)],
    );
}

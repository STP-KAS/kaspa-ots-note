use kaspa_addresses::{Address, Prefix, Version};
use kaspa_consensus_core::{
    block::Block,
    config::params::TESTNET14_PARAMS,
    hashing::{
        sighash::{SigHashReusedValuesUnsync, calc_schnorr_signature_hash},
        sighash_type::SIG_HASH_ALL,
    },
    mass::{ComputeBudget, MassCalculator, ScriptUnits},
    merkle::calc_hash_merkle_root,
    tx::{
        PopulatedTransaction, ScriptPublicKey, Transaction, TransactionInput, TransactionOutpoint, TransactionOutput,
        UtxoEntry,
    },
};
use kaspa_grpc_client::GrpcClient;
use kaspa_pow::State as PowState;
use kaspa_rpc_core::{RpcRawBlock, api::rpc::RpcApi};
use kaspa_txscript::{
    EngineCtx, EngineFlags, TxScriptEngine, caches::Cache, opcodes::codes, pay_to_address_script,
    pay_to_script_hash_script, pay_to_script_hash_signature_script_with_flags, script_builder::ScriptBuilder,
};
use secp256k1::{Keypair, Message, Secp256k1, SecretKey};
use std::fs::File;
use std::io::Write;
use std::sync::Arc;
use std::time::Instant;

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

async fn mine_one_block(client: &GrpcClient, miner_addr: &Address) {
    let resp = client.get_block_template(miner_addr.clone(), vec![]).await.expect("get_block_template");
    let mut block: Block = resp.block.try_into().expect("RpcBlock -> Block");
    mine_block_pow(&mut block);
    let sub = client.submit_block(RpcRawBlock::from(&block), false).await.expect("submit_block");
    assert!(sub.report.is_success(), "mine_one_block rejected: {:?}", sub.report);
}

fn sign_schnorr_input(tx: &mut Transaction, utxos: &[UtxoEntry], idx: usize, kp: &Keypair) {
    let reused = SigHashReusedValuesUnsync::new();
    let pop = PopulatedTransaction::new(tx, utxos.to_vec());
    let sh = calc_schnorr_signature_hash(&pop, idx, SIG_HASH_ALL, &reused);
    let sig = kp.sign_schnorr(Message::from_digest(sh.as_bytes()));
    tx.inputs[idx].signature_script = std::iter::once(65u8).chain(*sig.as_ref()).chain([SIG_HASH_ALL.to_u8()]).collect();
}

fn set_tx_storage_mass(tx: &mut Transaction, entries: &[UtxoEntry], mc: &MassCalculator) {
    let cm = mc.calc_contextual_masses(&PopulatedTransaction::new(tx, entries.to_vec())).expect("contextual mass");
    tx.set_storage_mass(cm.storage_mass);
}

fn craft_block(tpl_block: Block, extra_txs: Vec<Transaction>) -> Block {
    let mut blk = tpl_block;
    let mut txs = (*blk.transactions).clone();
    txs.truncate(1);
    txs.extend(extra_txs);
    blk.transactions = Arc::new(txs);
    Arc::make_mut(&mut blk.header).hash_merkle_root = calc_hash_merkle_root(blk.transactions.iter());
    mine_block_pow(&mut blk);
    blk
}

fn read_rss_mb(pid: u32) -> f64 {
    if pid == 0 { return 0.0; }
    if let Ok(st) = std::fs::read_to_string(format!("/proc/{pid}/status")) {
        for line in st.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                if let Some(v) = rest.split_whitespace().next() {
                    return v.parse::<f64>().unwrap_or(0.0) / 1024.0;
                }
            }
        }
    }
    0.0
}

fn stats_ms(samples: &[f64]) -> (f64, f64, f64) {
    let mut s = samples.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (s[0], s[s.len() / 2], s[s.len() - 1])
}

#[derive(Clone)]
struct FundedUtxo {
    outpoint: TransactionOutpoint,
    entry: UtxoEntry,
}

fn make_nbyte_spk(n: usize) -> ScriptPublicKey {
    let mut s = Vec::with_capacity(n);
    s.push(codes::OpPushData2);
    let payload_len = (n - 5) as u16;
    s.extend_from_slice(&payload_len.to_le_bytes());
    s.resize(3 + payload_len as usize, 0xCD);
    s.push(codes::OpDrop);
    s.push(codes::OpTrue);
    ScriptPublicKey::new(0, s.into())
}

pub fn run_pass20() {
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
    rt.block_on(run_pass20_async());
}

async fn run_pass20_async() {
    let rpc_url = std::env::var("TN14_RPC_URL").unwrap_or_else(|_| "grpc://127.0.0.1:28110".to_string());
    let kaspad_pid: u32 = std::env::var("TN14_KASPAD_PID").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    println!("=== PASS 20: Final Covenant & Stack-Memory CPU/RSS Sweep (pq HEAD 045eb46a) ===");
    println!("RPC: {rpc_url} | kaspad PID: {kaspad_pid} | baseline RSS: {:.1} MB", read_rss_mb(kaspad_pid));

    let client = GrpcClient::connect(rpc_url).await.expect("connect TN14 kaspad");
    let secp = Secp256k1::new();
    let miner_kp = Keypair::from_secret_key(&secp, &SecretKey::from_slice(&[0x61u8; 32]).unwrap());
    let miner_addr = Address::new(Prefix::Testnet, Version::PubKey, &miner_kp.x_only_public_key().0.serialize());
    let recip_kp = Keypair::from_secret_key(&secp, &SecretKey::from_slice(&[0x62u8; 32]).unwrap());
    let recip_addr = Address::new(Prefix::Testnet, Version::PubKey, &recip_kp.x_only_public_key().0.serialize());
    let recip_spk = pay_to_address_script(&recip_addr);
    let mc = MassCalculator::new_with_consensus_params(&TESTNET14_PARAMS);
    let cache: Cache<kaspa_txscript::SigCacheKey, bool> = Cache::new(0);
    let flags = EngineFlags::default();

    println!("Mining 1090 blocks for coinbase maturity...");
    for _ in 0..1090 { mine_one_block(&client, &miner_addr).await; }
    let dag = client.get_block_dag_info().await.unwrap();
    let mut coinbases: Vec<FundedUtxo> = client
        .get_utxos_by_addresses(vec![miner_addr.clone()]).await.unwrap()
        .into_iter()
        .filter(|e| e.utxo_entry.block_daa_score + 1000 <= dag.virtual_daa_score && e.utxo_entry.amount >= 4_000_000_000)
        .map(|e| FundedUtxo { outpoint: e.outpoint.into(), entry: e.utxo_entry.into() })
        .collect();
    println!("Matured {} coinbases (virtual_daa={}).", coinbases.len(), dag.virtual_daa_score);

    let mut csv = File::create("/workspace/ots-study/logs/pass20-cov-stack-sweep.csv").unwrap();
    writeln!(csv, "test,script_units,compute_mass,transient_mass,vm_ms,live_min_ms,live_p50_ms,live_max_ms,rss_before_mb,rss_after_mb,rss_delta_mb,verdict").unwrap();

    let spk_4000b = make_nbyte_spk(4_000);

    // Helper: run 3 live blocks for a given P2SH workload
    let mut run_case = async |name: &str, redeem: Vec<u8>, push_data: Vec<u8>, out_spk: ScriptPublicKey, payload: Vec<u8>, cbs_per: usize, cbs_pool: &mut Vec<FundedUtxo>| {
        let p2sh_spk = pay_to_script_hash_script(&redeem);
        let ss = pay_to_script_hash_signature_script_with_flags(redeem, push_data, flags).unwrap();
        let mut utxos = Vec::with_capacity(3);
        for _ in 0..3 {
            let mut chunk = Vec::with_capacity(cbs_per);
            for _ in 0..cbs_per { chunk.push(cbs_pool.pop().expect("cbs")); }
            let total_in: u64 = chunk.iter().map(|c| c.entry.amount).sum();
            let amt = total_in - 50_000_000;
            let inputs: Vec<TransactionInput> = chunk.iter().map(|c| TransactionInput {
                previous_outpoint: c.outpoint, signature_script: vec![], sequence: 0, compute_commit: ComputeBudget(10).into(),
            }).collect();
            let entries: Vec<UtxoEntry> = chunk.iter().map(|c| c.entry.clone()).collect();
            let mut ftx = Transaction::new(1, inputs, vec![TransactionOutput::new(amt, p2sh_spk.clone())], 0, Default::default(), 0, vec![]);
            for i in 0..entries.len() { sign_schnorr_input(&mut ftx, &entries, i, &miner_kp); }
            set_tx_storage_mass(&mut ftx, &entries, &mc);
            let txid = ftx.id();
            let tpl = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap();
            let blk = craft_block(tpl.block.try_into().unwrap(), vec![ftx]);
            let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
            assert!(sub.report.is_success(), "fund {} rejected: {:?}", name, sub.report);
            utxos.push(FundedUtxo { outpoint: TransactionOutpoint::new(txid, 0), entry: UtxoEntry::new(amt, p2sh_spk.clone(), 0, false, None) });
        }
        let rss_before = read_rss_mb(kaspad_pid);
        let mut times = Vec::with_capacity(3);
        let (mut used_u, mut c_mass, mut t_mass, mut vm_ms) = (0u64, 0u64, 0u64, 0.0f64);
        for i in 0..3 {
            let u = utxos.pop().unwrap();
            let mut tx = Transaction::new(
                1,
                vec![TransactionInput {
                    previous_outpoint: u.outpoint,
                    signature_script: ss.clone(),
                    sequence: 0,
                    compute_commit: ComputeBudget(u16::MAX).into(),
                }],
                vec![TransactionOutput::new(u.entry.amount - 50_000_000, out_spk.clone())],
                0, Default::default(), 0, payload.clone(),
            );
            let pop = PopulatedTransaction::new(&tx, vec![u.entry.clone()]);
            let r = SigHashReusedValuesUnsync::new();
            let tv0 = Instant::now();
            let mut vm = TxScriptEngine::from_transaction_input(
                &pop, &tx.inputs[0], 0, &u.entry, EngineCtx::new(&cache).with_reused(&r).with_pq_opcodes(true), flags,
            );
            vm.execute().expect("vm execute failed");
            let vdt = tv0.elapsed().as_secs_f64() * 1e3;
            let used = vm.used_script_units().0;
            tx.inputs[0].compute_commit = ComputeBudget::checked_covering_script_units(ScriptUnits(used)).unwrap().into();
            set_tx_storage_mass(&mut tx, &[u.entry.clone()], &mc);
            let nc = mc.calc_non_contextual_masses(&tx);
            if i == 0 { used_u = used; c_mass = nc.compute_mass; t_mass = nc.transient_mass; vm_ms = vdt; }
            let tpl = client.get_block_template(miner_addr.clone(), vec![]).await.unwrap();
            let blk = craft_block(tpl.block.try_into().unwrap(), vec![tx]);
            let t0 = Instant::now();
            let sub = client.submit_block(RpcRawBlock::from(&blk), false).await.unwrap();
            let dt = t0.elapsed().as_secs_f64() * 1e3;
            assert!(sub.report.is_success(), "{} rejected: {:?}", name, sub.report);
            times.push(dt);
        }
        let rss_after = read_rss_mb(kaspad_pid);
        let (mn, p50, mx) = stats_ms(&times);
        let verdict = if p50 >= 100.0 { "BREAKS_100MS" } else if p50 >= 50.0 { "ELEVATED_>=50MS" } else { "SAFE_<50MS" };
        println!(
            "  {:<36} units={:>9} C={:>6} T={:>7} | VM={:6.2}ms | live min={:6.2} p50={:6.2} max={:6.2}ms | RSS={:.1}->{:.1}MB ({:+.1}) -> {}",
            name, used_u, c_mass, t_mass, vm_ms, mn, p50, mx, rss_before, rss_after, rss_after - rss_before, verdict
        );
        writeln!(
            csv,
            "{},{},{},{},{:.2},{:.2},{:.2},{:.2},{:.1},{:.1},{:.1},{}",
            name, used_u, c_mass, t_mass, vm_ms, mn, p50, mx, rss_before, rss_after, rss_after - rss_before, verdict
        ).unwrap();
    };

    // 20A-1: OpCat doubling from 1 KB to 512 KB, then repeating 512KB + 488KB -> 1,000,000 B (MAX_SCRIPT_ELEMENT_SIZE!) 20x
    {
        let push_data = ScriptBuilder::new().add_data(&vec![0x11u8; 1024]).unwrap().drain();
        let mut r = Vec::new();
        // 9 doublings: 1KB -> 512KB (524,288 B)
        for _ in 0..9 { r.push(codes::OpDup); r.push(codes::OpCat); }
        // Repeat 22x: OpDup + 240KB? Better: 1KB -> 500KB (push 500KB? No, 9 doublings -> 512KB, then 20x (OpDup Op2? Just OpDup OpCat would be 1MB > 1,000,000!))
        // 8 doublings from 1,950 B -> 499,200 B, then 20x: OpDup OpDup OpCat OpDrop (concatenates 499,200 + 499,200 = 998,400 B!)
        let push_data2 = ScriptBuilder::new().add_data(&vec![0x11u8; 1950]).unwrap().drain();
        r.clear();
        for _ in 0..8 { r.push(codes::OpDup); r.push(codes::OpCat); }
        // Now top of stack is 499,200 B; each (OpDup OpDup OpCat OpDrop) pushes ~2MB of stack units => 20x = ~40M units = ~400k compute mass!
        for _ in 0..20 { r.push(codes::OpDup); r.push(codes::OpDup); r.push(codes::OpCat); r.push(codes::OpDrop); }
        r.push(codes::OpDrop); r.push(codes::OpTrue);
        let _ = push_data;
        run_case("20A_OpCat_998KB_x20", r, push_data2, recip_spk.clone(), vec![], 1, &mut coinbases).await;
    }

    // 20B: OpDup stack-fill near MAX_STACK_SIZE (240 items x 200 KB = 48 MB live stack! C ~ 485k)
    {
        // Build 200 KB element via 8 doublings of 780 B (= 199,680 B) so tx size stays tiny (< 2 KB)!
        let push_data = ScriptBuilder::new().add_data(&vec![0x22u8; 780]).unwrap().drain();
        let mut r = Vec::new();
        for _ in 0..8 { r.push(codes::OpDup); r.push(codes::OpCat); }
        // Now fill stack with 235 copies of 199,680 B (~46.9 MB simultaneously live on dstack!)
        for _ in 0..235 { r.push(codes::OpDup); }
        for _ in 0..236 { r.push(codes::OpDrop); }
        r.push(codes::OpTrue);
        run_case("20B_OpDup_235x200KB_47MB_stack", r, push_data, recip_spk.clone(), vec![], 1, &mut coinbases).await;
    }

    // 20C-1: OpTxOutputSpkSubstr slicing 4,000 B output SPK 10,000x (40 MB sliced, C ~ 405k)
    {
        let mut sb = ScriptBuilder::new();
        for _ in 0..9_000 {
            // OpTxOutputSpkSubstr pops [idx, start, end]
            sb.add_i64(0).unwrap().add_i64(0).unwrap().add_i64(4000).unwrap()
              .add_ops(&[codes::OpTxOutputSpkSubstr, codes::OpDrop]).unwrap();
        }
        sb.add_op(codes::OpTrue).unwrap();
        run_case("20C1_OpTxOutputSpkSubstr_4KB_x9k", sb.drain(), vec![], spk_4000b.clone(), vec![], 8, &mut coinbases).await;
    }

    // 20C-2: OpTxInputSpkSubstr slicing 35 B input SPK 35,000x (bounded by transient mass / script size)
    {
        let mut sb = ScriptBuilder::new();
        for _ in 0..35_000 {
            sb.add_i64(0).unwrap().add_i64(0).unwrap().add_i64(35).unwrap()
              .add_ops(&[codes::OpTxInputSpkSubstr, codes::OpDrop]).unwrap();
        }
        sb.add_op(codes::OpTrue).unwrap();
        run_case("20C2_OpTxInputSpkSubstr_35B_x35k", sb.drain(), vec![], recip_spk.clone(), vec![], 1, &mut coinbases).await;
    }

    // 20C-3: OpTxOutputSpkSubstr tiny 0-byte slice 35,000x (tests per-call floor overhead!)
    {
        let mut sb = ScriptBuilder::new();
        for _ in 0..35_000 {
            sb.add_i64(0).unwrap().add_i64(0).unwrap().add_i64(0).unwrap()
              .add_ops(&[codes::OpTxOutputSpkSubstr, codes::OpDrop]).unwrap();
        }
        sb.add_op(codes::OpTrue).unwrap();
        run_case("20C3_OpTxOutputSpkSubstr_0B_x35k", sb.drain(), vec![], recip_spk.clone(), vec![], 1, &mut coinbases).await;
    }


    // 20D: OpTxPayloadSubstr slicing 4,000 B tx payload 9,000x (C ~ 460k <= 500k)
    {
        let mut sb = ScriptBuilder::new();
        for _ in 0..9_000 {
            sb.add_i64(0).unwrap().add_i64(4_000).unwrap()
              .add_ops(&[codes::OpTxPayloadSubstr, codes::OpDrop]).unwrap();
        }
        sb.add_op(codes::OpTrue).unwrap();
        run_case("20D_OpTxPayloadSubstr_4KB_x9k", sb.drain(), vec![], recip_spk.clone(), vec![0x55u8; 4_000], 8, &mut coinbases).await;
    }

    println!("\nPASS 20 COMPLETE. Final kaspad RSS: {:.1} MB", read_rss_mb(kaspad_pid));
}

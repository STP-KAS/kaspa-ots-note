use crate::wots::{
    CHAINS, MAX_DIGIT, SIGNATURE_SIZE, TARGET_SUM, WORD_SIZE, WotsKey, WotsTables, challenge_digits_w32, digest_digits,
    inc_be,
};
use kaspa_consensus_core::hashing::sighash::SigHashReusedValuesUnsync;
use kaspa_consensus_core::mass::ScriptUnits;
use kaspa_consensus_core::tx::PopulatedTransaction;
use kaspa_txscript::{EngineFlags, TxScriptEngine, caches::Cache, opcodes::codes, script_builder::ScriptBuilder};
use rayon::prelude::*;
use std::fs::File;
use std::io::Write;
use std::time::Instant;

/// Exact DP for any width BITS in {4, 5, 6, 8} matching wots_c::digest_digits::<BITS>.
/// For 256-bit digests:
/// - BITS=4: 64 chains, all 0..=15, target=480
/// - BITS=5: 51 chains 0..=31 + chain 51 in {0, 16}, target=806
/// - BITS=6: 42 chains 0..=63 + chain 42 in {0, 4, 8, ..., 60}, target=1354
/// - BITS=8: 32 chains, all 0..=255, target=4080
fn exact_envelope_bits<const BITS: usize>(min_digits: &[usize]) -> f64 {
    let chains = (WORD_SIZE * 8).div_ceil(BITS);
    let max_digit = (1usize << BITS) - 1;
    let target = chains * max_digit / 2;
    let full_chains = (WORD_SIZE * 8) / BITS;
    let rem_bits = (WORD_SIZE * 8) % BITS;

    let mut dp = vec![0.0f64; target + 1];
    dp[0] = 1.0;

    for &lo in &min_digits[..full_chains] {
        let mut next = vec![0.0f64; target + 1];
        for s in 0..=target {
            let v = dp[s];
            if v == 0.0 {
                continue;
            }
            let hi = max_digit.min(target - s);
            if lo <= hi {
                for d in lo..=hi {
                    next[s + d] += v;
                }
            }
        }
        dp = next;
    }

    let count = if rem_bits > 0 {
        let lo = min_digits[full_chains];
        let step = 1usize << (BITS - rem_bits);
        let num_vals = 1usize << rem_bits;
        let mut c = 0.0f64;
        for k in 0..num_vals {
            let d = k * step;
            if d >= lo && d <= target {
                c += dp[target - d];
            }
        }
        c
    } else {
        dp[target]
    };

    if count > 0.0 { 256.0 - count.log2() } else { f64::INFINITY }
}

fn sample_valid_digits<const BITS: usize>(tables: &WotsTables, pub_seed: &[u8; 32], msg: &[u8; 32]) -> (Vec<usize>, u64) {
    let chains = tables.chains;
    let max_digit = tables.max_digit;
    let target = chains * max_digit / 2;
    let mut counter = [0u8; 32];
    let mut tries = 0u64;
    loop {
        tries += 1;
        let d = digest_digits::<BITS>(tables.challenge_digest(pub_seed, msg, &counter));
        if d.iter().sum::<usize>() == target {
            return (d, tries);
        }
        inc_be(&mut counter);
    }
}

fn sign_tail_for_width<const BITS: usize>(n_msgs: usize, label: &str) {
    let tables = WotsTables::new(BITS);
    let chains = tables.chains;
    let max_digit = tables.max_digit;
    let target = chains * max_digit / 2;
    let seed = [0x42u8; 32];
    let pub_seed = *blake3::keyed_hash(&seed, b"Pass5SignTailSeed").as_bytes();
    let starts: Vec<[u8; 32]> = (0..chains)
        .map(|i| *blake3::Hasher::new_keyed(&seed).update(b"Pass5Start").update(&[i as u8]).finalize().as_bytes())
        .collect();

    let mut tries_vec = Vec::with_capacity(n_msgs);
    let mut us_vec = Vec::with_capacity(n_msgs);
    for m in 0..n_msgs {
        let msg = *blake3::hash(format!("pass5-sign-{BITS}-{m}").as_bytes()).as_bytes();
        let t0 = Instant::now();
        let (digits, tries) = sample_valid_digits::<BITS>(&tables, &pub_seed, &msg);
        // Perform the actual chain-advancing signing work (not just counter grinding!)
        let mut sig = Vec::with_capacity(WORD_SIZE * (1 + chains) + 32);
        sig.extend_from_slice(&pub_seed);
        for i in 0..chains {
            sig.extend_from_slice(&tables.advance_chain(&pub_seed, starts[i], i, 0, digits[i]));
        }
        let elapsed_us = t0.elapsed().as_secs_f64() * 1e6;
        std::hint::black_box(&sig);
        tries_vec.push(tries);
        us_vec.push(elapsed_us);
    }

    tries_vec.sort_unstable();
    us_vec.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let pct_u64 = |v: &[u64], p: f64| v[((v.len() as f64 - 1.0) * p).round() as usize];
    let pct_f64 = |v: &[f64], p: f64| v[((v.len() as f64 - 1.0) * p).round() as usize];
    let mean_tries = tries_vec.iter().sum::<u64>() as f64 / n_msgs as f64;
    let mean_us = us_vec.iter().sum::<f64>() / n_msgs as f64;
    println!(
        "  {label:<24} (n={n_msgs:5}, target={target:4}) | tries: mean={mean_tries:6.1}, p50={:4}, p90={:4}, p99={:5}, p99.9={:5}, max={:5} | sign_us: mean={mean_us:7.1}, p50={:7.1}, p90={:7.1}, p99={:7.1}, p99.9={:7.1}, max={:7.1}",
        pct_u64(&tries_vec, 0.50),
        pct_u64(&tries_vec, 0.90),
        pct_u64(&tries_vec, 0.99),
        pct_u64(&tries_vec, 0.999),
        *tries_vec.last().unwrap(),
        pct_f64(&us_vec, 0.50),
        pct_f64(&us_vec, 0.90),
        pct_f64(&us_vec, 0.99),
        pct_f64(&us_vec, 0.999),
        *us_vec.last().unwrap(),
    );
}

fn sweep_500_seeds<const BITS: usize>(label: &str) -> Vec<(usize, f64, f64, f64, f64)> {
    let tables = WotsTables::new(BITS);
    let chains = tables.chains;
    let max_digit = tables.max_digit;
    let n_seeds = 500usize;
    let max_k = 20usize;

    let per_seed: Vec<Vec<f64>> = (0..n_seeds)
        .into_par_iter()
        .map(|s| {
            let seed = *blake3::hash(format!("pass5-500seed-{BITS}-{s}").as_bytes()).as_bytes();
            let pub_seed = *blake3::keyed_hash(&seed, b"PubSeed").as_bytes();
            let mut mins = vec![max_digit; chains];
            let mut curve = Vec::with_capacity(max_k);
            for k in 1..=max_k {
                let msg = *blake3::hash(format!("s{s}-m{k}").as_bytes()).as_bytes();
                let (d, _) = sample_valid_digits::<BITS>(&tables, &pub_seed, &msg);
                for c in 0..chains {
                    if d[c] < mins[c] {
                        mins[c] = d[c];
                    }
                }
                curve.push(exact_envelope_bits::<BITS>(&mins));
            }
            curve
        })
        .collect();

    let mut summary = Vec::new();
    println!("  500-seed sweep for {label}:");
    for k in [1usize, 2, 3, 4, 5, 6, 7, 8, 10, 12, 16, 20] {
        let mut vals: Vec<f64> = per_seed.iter().map(|c| c[k - 1]).collect();
        vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let min = vals[0];
        let p5 = vals[(n_seeds * 5) / 100];
        let med = vals[n_seeds / 2];
        let max = vals[n_seeds - 1];
        println!("    k={k:2}: min={min:6.2}, p5={p5:6.2}, med={med:6.2}, max={max:6.2} bits");
        summary.push((k, min, p5, med, max));
    }
    summary
}

pub fn run_pass5() {
    println!("=== PASS 5: 10,000-SAMPLE SIGNING TAIL, 500-SEED PARETO FRONTIER & MULTI-K LIVE FORGERIES ===");

    println!("\n--- 1. Full Signing Latency & Rejection-Sampling Tail (incl. chain hashing) ---");
    sign_tail_for_width::<4>(10_000, "w=16 (l=64, 2112B)");
    sign_tail_for_width::<5>(10_000, "w=32 (l=52, 1728B) OpWotsC");
    sign_tail_for_width::<6>(2_000, "w=64 (l=43, 1440B)");
    sign_tail_for_width::<8>(500, "w=256 (l=32, 1088B)");

    println!("\n--- 2. 500-Seed Key-Reuse Envelope Across w in {{16, 32, 64, 256}} (k=1..=20) ---");
    let s16 = sweep_500_seeds::<4>("w=16 (l=64, KOC2)");
    let s32 = sweep_500_seeds::<5>("w=32 (l=52, OpWotsC)");
    let s64 = sweep_500_seeds::<6>("w=64 (l=43)");
    let s256 = sweep_500_seeds::<8>("w=256 (l=32)");

    // Write CSV summary to /workspace/ots-study/logs/pass5-500seed-reuse.csv
    if let Ok(mut f) = File::create("/workspace/ots-study/logs/pass5-500seed-reuse.csv") {
        let _ = writeln!(f, "width,k,min_bits,p5_bits,med_bits,max_bits");
        for (w, rows) in [(16, &s16), (32, &s32), (64, &s64), (256, &s256)] {
            for &(k, mn, p5, md, mx) in rows {
                let _ = writeln!(f, "{w},{k},{mn:.4},{p5:.4},{md:.4},{mx:.4}");
            }
        }
    }

    // 3. Multi-k live VM-verified forgeries against real OpWotsC (0xdd) for k = 6, 7, 8, 9, 10
    println!("\n--- 3. Live VM-Verified OpWotsC (0xdd) Forgeries Across k = 6, 7, 8, 9, 10 ---");
    let tables = WotsTables::new(5);
    // Find a seed whose k=6 envelope is <= 20.5 bits so k=6..10 all grind cleanly in seconds
    let mut chosen_seed = [0u8; 32];
    let mut chosen_sigs: Vec<(Vec<u8>, [usize; CHAINS])> = Vec::new();
    let mut chosen_key_pk = [0u8; 32];
    for s in 0u32..500 {
        let seed = *blake3::hash(format!("pass5-forge-seed-{s}").as_bytes()).as_bytes();
        let key = WotsKey::from_seed(&tables, &seed);
        let mut sigs = Vec::with_capacity(10);
        let mut mins = [MAX_DIGIT; CHAINS];
        for i in 0..10 {
            let msg = *blake3::hash(format!("forge-cliff-{s}-{i}").as_bytes()).as_bytes();
            let (sig, d, _) = key.sign(&tables, &msg);
            if i < 6 {
                for c in 0..CHAINS {
                    mins[c] = mins[c].min(d[c]);
                }
            }
            sigs.push((sig, d));
        }
        let b6 = exact_envelope_bits::<5>(&mins);
        if b6 <= 19.5 {
            chosen_seed = seed;
            chosen_sigs = sigs;
            chosen_key_pk = key.public_key;
            println!("  Selected seed #{s} ({}): k=6 envelope = {b6:.2} bits", hex::encode(&chosen_seed[..8]));
            break;
        }
    }

    let pub_seed: [u8; 32] = chosen_sigs[0].0[..32].try_into().unwrap();
    let cache = Cache::new(0);
    let reused = SigHashReusedValuesUnsync::new();
    for k in [6usize, 7, 8, 9, 10] {
        let mut mins = [MAX_DIGIT; CHAINS];
        let mut src = [0usize; CHAINS];
        for i in 0..k {
            for c in 0..CHAINS {
                if chosen_sigs[i].1[c] < mins[c] {
                    mins[c] = chosen_sigs[i].1[c];
                    src[c] = i;
                }
            }
        }
        let bits = exact_envelope_bits::<5>(&mins);
        let target_msg = *blake3::hash(format!("PASS5-LIVE-FORGERY-K={k}").as_bytes()).as_bytes();
        let t0 = Instant::now();
        let mut counter = [0u8; 32];
        let mut tries = 0u64;
        let forged_digits = loop {
            tries += 1;
            let d = challenge_digits_w32(&tables, &pub_seed, &target_msg, &counter);
            let mut s = 0usize;
            for c in 0..CHAINS {
                s += d[c];
            }
            if s == TARGET_SUM {
                let mut ok = true;
                for c in 0..CHAINS {
                    if d[c] < mins[c] {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    break d;
                }
            }
            inc_be(&mut counter);
        };
        let grind_ms = t0.elapsed().as_secs_f64() * 1e3;

        // Build 1,728B forged sig without secret key
        let mut fsig = Vec::with_capacity(SIGNATURE_SIZE);
        fsig.extend_from_slice(&pub_seed);
        for c in 0..CHAINS {
            let si = src[c];
            let sd = chosen_sigs[si].1[c];
            let sw: [u8; 32] = chosen_sigs[si].0[32 + c * 32..32 + (c + 1) * 32].try_into().unwrap();
            fsig.extend_from_slice(&tables.advance_chain(&pub_seed, sw, c, sd, forged_digits[c]));
        }
        fsig.extend_from_slice(&counter);

        let script = ScriptBuilder::new()
            .add_data(&fsig).unwrap()
            .add_data(&target_msg).unwrap()
            .add_data(&chosen_key_pk).unwrap()
            .add_op(codes::OpFalse).unwrap()
            .add_op(codes::OpWotsC).unwrap()
            .drain();
        let mut vm = TxScriptEngine::<PopulatedTransaction<'_>, _>::from_script_with_script_units_limit(
            &script, &reused, &cache, ScriptUnits(200_000), EngineFlags::default()
        ).with_pq_opcodes(true);
        let vm_res = vm.execute();
        assert!(vm_res.is_ok());
        println!(
            "  k={k:2} | envelope={bits:5.2} bits | tries={tries:8} | grind={grind_ms:7.2} ms | real OpWotsC VM={vm_res:?} (units={})",
            vm.used_script_units().0
        );
    }
}

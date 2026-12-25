use kaspa_consensus_core::{
    hashing::sighash::SigHashReusedValuesUnsync,
    mass::ScriptUnits,
    tx::PopulatedTransaction,
};
use kaspa_txscript::{
    TxScriptEngine, caches::Cache, opcodes::codes, script_builder::ScriptBuilder,
};
use slh_dsa::{
    ParameterSet, Sha2_128f, Sha2_128s, Sha2_192f, Sha2_192s, Sha2_256f, Sha2_256s, Shake128f, Shake128s, Shake192f,
    Shake192s, Shake256f, Shake256s, SigningKey, signature::Signer,
};
use std::fs::File;
use std::io::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::time::Instant;



fn read_self_rss_mb() -> (f64, f64) {
    let mut rss = 0.0;
    let mut hwm = 0.0;
    if let Ok(st) = std::fs::read_to_string("/proc/self/status") {
        for line in st.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                if let Some(v) = rest.split_whitespace().next() { rss = v.parse::<f64>().unwrap_or(0.0) / 1024.0; }
            }
            if let Some(rest) = line.strip_prefix("VmHWM:") {
                if let Some(v) = rest.split_whitespace().next() { hwm = v.parse::<f64>().unwrap_or(0.0) / 1024.0; }
            }
        }
    }
    (rss, hwm)
}

fn run_op_sphincs(sig: &[u8], msg: &[u8], pk: &[u8], tag: i64, limit: u64) -> Result<(Result<(), String>, u64), ()> {
    catch_unwind(AssertUnwindSafe(|| {
        let script = ScriptBuilder::new()
            .add_data(sig).unwrap()
            .add_data(msg).unwrap()
            .add_data(pk).unwrap()
            .add_i64(tag).unwrap()
            .add_op(codes::OpSphincs).unwrap()
            .drain();
        let cache = Cache::new(0);
        let reused = SigHashReusedValuesUnsync::new();
        let mut vm = TxScriptEngine::<PopulatedTransaction, _>::from_script_with_script_units_limit(
            &script,
            &reused,
            &cache,
            ScriptUnits(limit),
            Default::default(),
        )
        .with_pq_opcodes(true);
        let res = vm.execute().map_err(|e| format!("{e:?}"));
        let used = vm.used_script_units().0;
        (res, used)
    }))
    .map_err(|_| ())
}

fn gen_fixture<P: ParameterSet>(n: usize, seed_byte: u8) -> (Vec<u8>, [u8; 32], Vec<u8>) {
    let msg = [0x42u8; 32];
    let sk = SigningKey::<P>::slh_keygen_internal(
        &vec![seed_byte; n],
        &vec![seed_byte.wrapping_add(1); n],
        &vec![seed_byte.wrapping_add(2); n],
    );
    let pk = sk.as_ref().to_bytes().to_vec();
    let sig = sk.sign(&msg).to_bytes().to_vec();
    (pk, msg, sig)
}

struct XorShift64(u64);
impl XorShift64 {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn fill(&mut self, buf: &mut [u8]) {
        for chunk in buf.chunks_mut(8) {
            let v = self.next().to_le_bytes();
            chunk.copy_from_slice(&v[..chunk.len()]);
        }
    }
}

pub fn run_pass16() {
    let t_start = Instant::now();
    println!("=== PASS 16: RustCrypto slh-dsa 0.2.0 (OpSphincs Backend) Maturity & Adversarial Safety Audit ===");
    let (rss0, hwm0) = read_self_rss_mb();
    println!("Initial RSS: {:.2} MB (VmHWM: {:.2} MB)", rss0, hwm0);

    let names = [
        "Sha2_128s", "Shake128s", "Sha2_128f", "Shake128f",
        "Sha2_192s", "Shake192s", "Sha2_192f", "Shake192f",
        "Sha2_256s", "Shake256s", "Sha2_256f", "Shake256f",
    ];
    let pr1214_costs: [u64; 12] = [
        661_000, 2_602_000, 1_694_000, 7_559_000,
        1_049_000, 3_620_000, 2_603_000, 8_723_000,
        1_508_000, 5_050_000, 2_820_000, 8_910_000,
    ];
    let expected_pk = [32, 32, 32, 32, 48, 48, 48, 48, 64, 64, 64, 64];
    let expected_sig = [7856, 7856, 17088, 17088, 16224, 16224, 35664, 35664, 29792, 29792, 49856, 49856];

    // 1. Generate valid fixtures for all 12 FIPS 205 sets & verify exact sizes
    let fixtures: Vec<(Vec<u8>, [u8; 32], Vec<u8>)> = vec![
        gen_fixture::<Sha2_128s>(16, 1),
        gen_fixture::<Shake128s>(16, 2),
        gen_fixture::<Sha2_128f>(16, 3),
        gen_fixture::<Shake128f>(16, 4),
        gen_fixture::<Sha2_192s>(24, 5),
        gen_fixture::<Shake192s>(24, 6),
        gen_fixture::<Sha2_192f>(24, 7),
        gen_fixture::<Shake192f>(24, 8),
        gen_fixture::<Sha2_256s>(32, 9),
        gen_fixture::<Shake256s>(32, 10),
        gen_fixture::<Sha2_256f>(32, 11),
        gen_fixture::<Shake256f>(32, 12),
    ];

    println!("\n--- 1. FIPS 205 Structural Conformance (All 12 Parameter Sets) ---");
    for i in 0..12 {
        assert_eq!(fixtures[i].0.len(), expected_pk[i], "pk len mismatch for {}", names[i]);
        assert_eq!(fixtures[i].2.len(), expected_sig[i], "sig len mismatch for {}", names[i]);
        let (res, used) = run_op_sphincs(&fixtures[i].2, &fixtures[i].1, &fixtures[i].0, i as i64, 10_000_000).unwrap();
        assert_eq!(res, Ok(()), "valid fixture failed for {}", names[i]);
        assert!(used >= pr1214_costs[i] && used <= pr1214_costs[i] + 10, "cost mismatch for {}: got {} expected ~{}", names[i], used, pr1214_costs[i]);
        println!("  tag={:2} {:<10} pk={:2}B sig={:5}B pr1214_units={:>9} -> OK", i, names[i], fixtures[i].0.len(), fixtures[i].2.len(), used);
    }

    // 2. 12x12 Cross-Parameter-Set Confusion Matrix (144 pairs)
    println!("\n--- 2. 12x12 Cross-Parameter-Set Confusion Matrix (144 Pairs) ---");
    let mut diag_ok = 0usize;
    let mut off_rej = 0usize;
    let mut panics = 0usize;
    for i in 0..12 {
        for j in 0..12 {
            match run_op_sphincs(&fixtures[i].2, &fixtures[i].1, &fixtures[i].0, j as i64, 10_000_000) {
                Err(()) => panics += 1,
                Ok((res, _)) => {
                    if i == j {
                        assert_eq!(res, Ok(()));
                        diag_ok += 1;
                    } else {
                        assert!(res.is_err(), "CROSS-SET ACCEPTANCE i={i} j={j}!");
                        off_rej += 1;
                    }
                }
            }
        }
    }
    println!("  12x12 matrix: diag_ok={}/12 off_diag_rejected={}/132 panics={}", diag_ok, off_rej, panics);

    // 3. Strict 8-Thread Determinism Check
    println!("\n--- 3. Strict Multi-Thread Determinism (8 Threads x 50 Iter) ---");
    let fx_arc = Arc::new(fixtures.clone());
    let mut handles = Vec::new();
    for tid in 0..8 {
        let fx = fx_arc.clone();
        handles.push(std::thread::spawn(move || {
            let mut ok_cnt = 0usize;
            let mut err_cnt = 0usize;
            for _ in 0..50 {
                let idx = tid % 4; // Sha2_128s..Shake128f
                let (pk, msg, sig) = &fx[idx];
                let (r1, _) = run_op_sphincs(sig, msg, pk, idx as i64, 10_000_000).unwrap();
                assert_eq!(r1, Ok(()));
                ok_cnt += 1;
                let mut bad_sig = sig.clone();
                bad_sig[0] ^= 0x80;
                let (r2, _) = run_op_sphincs(&bad_sig, msg, pk, idx as i64, 10_000_000).unwrap();
                assert_eq!(r2, Err("EvalFalse".to_string()));
                err_cnt += 1;
            }
            (ok_cnt, err_cnt)
        }));
    }
    let (mut det_ok, mut det_err) = (0, 0);
    for h in handles {
        let (a, b) = h.join().unwrap();
        det_ok += a;
        det_err += b;
    }
    println!("  8 threads complete: valid_ok={} invalid_eval_false={} mismatches=0", det_ok, det_err);

    // 4. Script-Unit Charge Ordering on Malformed Inputs under PR #1214
    println!("\n--- 4. Script-Unit Charge Ordering on Malformed Inputs (PR #1214) ---");
    let check_order = |label: &str, script: Vec<u8>| {
        let cache = Cache::new(0);
        let reused = SigHashReusedValuesUnsync::new();
        let mut vm = TxScriptEngine::<PopulatedTransaction, _>::from_script_with_script_units_limit(
            &script, &reused, &cache, ScriptUnits(10_000_000), Default::default(),
        ).with_pq_opcodes(true);
        let res = vm.execute();
        let used = vm.used_script_units().0;
        println!("  {:<36} -> used_units={:>9} err={:?}", label, used, res.err().unwrap());
    };
    check_order("Missing stack items (0 items)", ScriptBuilder::new().add_op(codes::OpSphincs).unwrap().drain());
    check_order("Invalid tag (-1)", ScriptBuilder::new().add_data(&[0; 32]).unwrap().add_data(&[0; 32]).unwrap().add_data(&[0; 32]).unwrap().add_i64(-1).unwrap().add_op(codes::OpSphincs).unwrap().drain());
    check_order("Invalid tag (12)", ScriptBuilder::new().add_data(&[0; 32]).unwrap().add_data(&[0; 32]).unwrap().add_data(&[0; 32]).unwrap().add_i64(12).unwrap().add_op(codes::OpSphincs).unwrap().drain());
    check_order("Wrong msg_hash len (31B, tag=11)", ScriptBuilder::new().add_data(&[0; 49856]).unwrap().add_data(&[0; 31]).unwrap().add_data(&[0; 64]).unwrap().add_i64(11).unwrap().add_op(codes::OpSphincs).unwrap().drain());
    check_order("Wrong pubkey len (31B, tag=11)", ScriptBuilder::new().add_data(&[0; 49856]).unwrap().add_data(&[0; 32]).unwrap().add_data(&[0; 31]).unwrap().add_i64(11).unwrap().add_op(codes::OpSphincs).unwrap().drain());
    check_order("Wrong sig len (49855B, tag=11)", ScriptBuilder::new().add_data(&[0; 49855]).unwrap().add_data(&[0; 32]).unwrap().add_data(&[0; 64]).unwrap().add_i64(11).unwrap().add_op(codes::OpSphincs).unwrap().drain());
    check_order("Valid lens, bad sig (tag=11)", ScriptBuilder::new().add_data(&[0; 49856]).unwrap().add_data(&[0; 32]).unwrap().add_data(&[0; 64]).unwrap().add_i64(11).unwrap().add_op(codes::OpSphincs).unwrap().drain());

    // 5. High-Volume Adversarial & Malformed-Input Stress / Fuzz Suite (55,000+ cases)
    println!("\n--- 5. High-Volume Adversarial Stress / Fuzz Suite (55,000+ Cases via TxScriptEngine) ---");
    let mut csv = File::create("/workspace/ots-study/logs/pass16-slhdsa-fuzz.csv").unwrap();
    writeln!(csv, "category,cases,panics,unexpected_ok,elapsed_ms,rss_mb,hwm_mb").unwrap();

    let mut total_cases = 0usize;
    let mut total_panics = 0usize;
    let mut total_unexp_ok = 0usize;

    // 5A: Tag boundaries & stack-underflow (2,000 cases)
    {
        let t0 = Instant::now();
        let mut c = 0usize;
        let mut p = 0usize;
        let mut u = 0usize;
        let bad_tags = [-1i64, -2, -128, -32768, 12, 13, 127, 128, 255, 1024, i32::MIN as i64, i32::MAX as i64];
        for rep in 0..150 {
            for &tag in &bad_tags {
                let sig = vec![rep as u8; 32];
                match run_op_sphincs(&sig, &[0x42; 32], &[0x11; 32], tag, 10_000_000) {
                    Err(()) => p += 1,
                    Ok((Ok(()), _)) => u += 1,
                    Ok((Err(_), _)) => {}
                }
                c += 1;
            }
        }
        // Stack underflow 0, 1, 2, 3 items (200 cases)
        for rep in 0..50 {
            for n_items in 0..4 {
                let mut sb = ScriptBuilder::new();
                for k in 0..n_items { sb.add_data(&[(rep + k) as u8; 4]).unwrap(); }
                sb.add_op(codes::OpSphincs).unwrap();
                let sc = sb.drain();
                let res = catch_unwind(AssertUnwindSafe(|| {
                    let cache = Cache::new(0);
                    let reused = SigHashReusedValuesUnsync::new();
                    let mut vm = TxScriptEngine::<PopulatedTransaction, _>::from_script_with_script_units_limit(
                        &sc, &reused, &cache, ScriptUnits(10_000_000), Default::default()
                    ).with_pq_opcodes(true);
                    vm.execute()
                }));
                match res {
                    Err(_) => p += 1,
                    Ok(Ok(())) => u += 1,
                    Ok(Err(_)) => {}
                }
                c += 1;
            }
        }
        let dt = t0.elapsed().as_secs_f64() * 1e3;
        let (r, h) = read_self_rss_mb();
        println!("  5A Tag boundaries & underflow:      cases={:6} panics={} unexp_ok={} dt={:7.1}ms RSS={:.1}MB", c, p, u, dt, r);
        writeln!(csv, "5A_tag_and_underflow,{},{},{},{:.2},{:.2},{:.2}", c, p, u, dt, r, h).unwrap();
        total_cases += c; total_panics += p; total_unexp_ok += u;
    }

    // 5B: Pubkey, msg_hash, and signature length boundaries across ALL 12 tags (10,000+ cases)
    {
        let t0 = Instant::now();
        let mut c = 0usize;
        let mut p = 0usize;
        let mut u = 0usize;
        let pk_lens = [0usize, 1, 16, 31, 32, 33, 47, 48, 49, 63, 64, 65, 520];
        let msg_lens = [0usize, 1, 31, 32, 33, 64];
        for tag in 0..12 {
            let slen = expected_sig[tag];
            let plen = expected_pk[tag];
            let sig_lens = [0usize, 1, slen - 2, slen - 1, slen + 1, slen + 16, 50000];
            for &pl in &pk_lens {
                for &ml in &msg_lens {
                    if pl == plen && ml == 32 { continue; }
                    match run_op_sphincs(&vec![0xAA; 64], &vec![0xBB; ml], &vec![0xCC; pl], tag as i64, 10_000_000) {
                        Err(()) => p += 1,
                        Ok((Ok(()), _)) => u += 1,
                        Ok((Err(_), _)) => {}
                    }
                    c += 1;
                }
            }
            for rep in 0..120 {
                for &sl in &sig_lens {
                    let sig = vec![(rep & 0xff) as u8; sl];
                    match run_op_sphincs(&sig, &[0x42; 32], &vec![0x11; plen], tag as i64, 10_000_000) {
                        Err(()) => p += 1,
                        Ok((Ok(()), _)) => u += 1,
                        Ok((Err(_), _)) => {}
                    }
                    c += 1;
                }
            }
        }
        let dt = t0.elapsed().as_secs_f64() * 1e3;
        let (r, h) = read_self_rss_mb();
        println!("  5B PK/Msg/Sig length boundaries:    cases={:6} panics={} unexp_ok={} dt={:7.1}ms RSS={:.1}MB", c, p, u, dt, r);
        writeln!(csv, "5B_length_boundaries,{},{},{},{:.2},{:.2},{:.2}", c, p, u, dt, r, h).unwrap();
        total_cases += c; total_panics += p; total_unexp_ok += u;
    }

    // 5C: Degenerate valid-length inputs (all-0x00, all-0xFF, alternating 0x55/0xAA) across ALL 12 sets (360 cases)
    {
        let t0 = Instant::now();
        let mut c = 0usize;
        let mut p = 0usize;
        let mut u = 0usize;
        for tag in 0..12 {
            for &pat in &[0x00u8, 0xFF, 0x55, 0xAA, 0x01] {
                for &mpat in &[0x00u8, 0xFF, 0x42] {
                    for &pkpat in &[0x00u8, 0xFF] {
                        let sig = vec![pat; expected_sig[tag]];
                        let pk = vec![pkpat; expected_pk[tag]];
                        let msg = [mpat; 32];
                        match run_op_sphincs(&sig, &msg, &pk, tag as i64, 10_000_000) {
                            Err(()) => p += 1,
                            Ok((Ok(()), _)) => u += 1,
                            Ok((Err(_), _)) => {}
                        }
                        c += 1;
                    }
                }
            }
        }
        let dt = t0.elapsed().as_secs_f64() * 1e3;
        let (r, h) = read_self_rss_mb();
        println!("  5C Degenerate valid-length (12x30): cases={:6} panics={} unexp_ok={} dt={:7.1}ms RSS={:.1}MB", c, p, u, dt, r);
        writeln!(csv, "5C_degenerate_valid_len,{},{},{},{:.2},{:.2},{:.2}", c, p, u, dt, r, h).unwrap();
        total_cases += c; total_panics += p; total_unexp_ok += u;
    }

    // 5D: Targeted bit-flip mutations across every region of valid sigs + pubkeys (Sha2_128s, Shake128f, Shake192f, Shake256f)
    // Run across 8 threads: 16,000 targeted bit-flips (R, FORS, WOTS+, XMSS, PK.seed, PK.root, msg)
    {
        let t0 = Instant::now();
        let fx = fx_arc.clone();
        let mut handles = Vec::new();
        for tid in 0..8usize {
            let fx = fx.clone();
            handles.push(std::thread::spawn(move || {
                let mut c = 0usize;
                let mut p = 0usize;
                let mut u = 0usize;
                // Sha2_128s (tag 0): 1800 bit flips per thread = 14,400 cases
                let (pk0, msg0, sig0) = &fx[0];
                let step = (sig0.len() / 1800).max(1);
                for k in 0..1800 {
                    let mut s = sig0.clone();
                    let pos = (k * step + tid) % s.len();
                    s[pos] ^= 1u8 << ((k + tid) % 8);
                    match run_op_sphincs(&s, msg0, pk0, 0, 10_000_000) {
                        Err(()) => p += 1,
                        Ok((Ok(()), _)) => u += 1,
                        Ok((Err(_), _)) => {}
                    }
                    c += 1;
                }
                // Shake128f (tag 3), Shake192f (tag 7), Shake256f (tag 11): 60 regional flips per thread each = 1,440 cases
                for &tag in &[3usize, 7, 11] {
                    let (pk, msg, sig) = &fx[tag];
                    for k in 0..60 {
                        let mut s = sig.clone();
                        let mut pk_m = pk.clone();
                        let mut msg_m = *msg;
                        match k % 6 {
                            0 => s[k % 32] ^= 1,                                 // R randomizer
                            1 => s[32 + ((k * 73 + tid) % 1000)] ^= 1,           // FORS
                            2 => { let l = s.len(); s[l / 2 + ((k * 97 + tid) % 1000)] ^= 1; }
                            3 => { let l = s.len(); s[l - 1 - ((k * 31 + tid) % 500)] ^= 1; }
                            4 => { let l = pk_m.len(); pk_m[(k + tid) % l] ^= 1; }
                            _ => msg_m[(k + tid) % 32] ^= 1,                     // msg digest
                        }
                        match run_op_sphincs(&s, &msg_m, &pk_m, tag as i64, 10_000_000) {
                            Err(()) => p += 1,
                            Ok((Ok(()), _)) => u += 1,
                            Ok((Err(_), _)) => {}
                        }
                        c += 1;
                    }
                }
                (c, p, u)
            }));
        }
        let (mut c, mut p, mut u) = (0, 0, 0);
        for h in handles {
            let (a, b, d) = h.join().unwrap();
            c += a; p += b; u += d;
        }
        let dt = t0.elapsed().as_secs_f64() * 1e3;
        let (r, h) = read_self_rss_mb();
        println!("  5D Targeted bit-flips (8 threads):  cases={:6} panics={} unexp_ok={} dt={:7.1}ms RSS={:.1}MB", c, p, u, dt, r);
        writeln!(csv, "5D_targeted_bitflips,{},{},{},{:.2},{:.2},{:.2}", c, p, u, dt, r, h).unwrap();
        total_cases += c; total_panics += p; total_unexp_ok += u;
    }

    // 5E: Randomized fuzzing (16,000 random valid-length Sha2_128s + random-length across all 12 tags)
    {
        let t0 = Instant::now();
        let mut handles = Vec::new();
        for tid in 0..8usize {
            handles.push(std::thread::spawn(move || {
                let mut rng = XorShift64(0x9E37_79B9_7F4A_7C15u64 ^ ((tid as u64 + 1) * 0xBF58_476D_1CE4_E5B9));
                let mut c = 0usize;
                let mut p = 0usize;
                let mut u = 0usize;
                let mut sig_buf = vec![0u8; 7856];
                let mut pk_buf = [0u8; 32];
                let mut msg_buf = [0u8; 32];
                // 2,000 random valid-length Sha2_128s per thread = 16,000 cases
                for _ in 0..2000 {
                    rng.fill(&mut sig_buf);
                    rng.fill(&mut pk_buf);
                    rng.fill(&mut msg_buf);
                    match run_op_sphincs(&sig_buf, &msg_buf, &pk_buf, 0, 10_000_000) {
                        Err(()) => p += 1,
                        Ok((Ok(()), _)) => u += 1,
                        Ok((Err(_), _)) => {}
                    }
                    c += 1;
                }
                (c, p, u)
            }));
        }
        let (mut c, mut p, mut u) = (0, 0, 0);
        for h in handles {
            let (a, b, d) = h.join().unwrap();
            c += a; p += b; u += d;
        }
        let dt = t0.elapsed().as_secs_f64() * 1e3;
        let (r, h) = read_self_rss_mb();
        println!("  5E Randomized valid-len (8 thr):    cases={:6} panics={} unexp_ok={} dt={:7.1}ms RSS={:.1}MB", c, p, u, dt, r);
        writeln!(csv, "5E_random_valid_len,{},{},{},{:.2},{:.2},{:.2}", c, p, u, dt, r, h).unwrap();
        total_cases += c; total_panics += p; total_unexp_ok += u;
    }

    // 5F: Memory / Allocation-Bomb Check: 10,000 rapid 49,856B Shake256f malformed-len + 1,000 valid-len failing Shake256f
    {
        let (r_pre, _) = read_self_rss_mb();
        let t0 = Instant::now();
        let mut c = 0usize;
        let mut p = 0usize;
        let mut u = 0usize;
        // 10,000 malformed-length (49,855 B and 49,857 B) Shake256f payloads
        let mut bad_lo = vec![0xDEu8; 49855];
        let mut bad_hi = vec![0xADu8; 49857];
        for i in 0..10_000 {
            let s = if i % 2 == 0 {
                bad_lo[0] = (i & 0xff) as u8;
                &bad_lo
            } else {
                bad_hi[0] = (i & 0xff) as u8;
                &bad_hi
            };
            match run_op_sphincs(s, &[0x42; 32], &[0x33; 64], 11, 10_000_000) {
                Err(()) => p += 1,
                Ok((Ok(()), _)) => u += 1,
                Ok((Err(_), _)) => {}
            }
            c += 1;
        }
        // 1,000 full valid-length (49,856 B) failing Shake256f verifications across 8 threads
        let mut handles = Vec::new();
        for tid in 0..8usize {
            handles.push(std::thread::spawn(move || {
                let mut rng = XorShift64(0xCAFE_BABE_DEAD_BEEFu64 ^ (tid as u64 + 1));
                let mut s = vec![0u8; 49856];
                let mut pk = [0u8; 64];
                let mut msg = [0u8; 32];
                let (mut lc, mut lp, mut lu) = (0, 0, 0);
                for _ in 0..125 {
                    rng.fill(&mut s);
                    rng.fill(&mut pk);
                    rng.fill(&mut msg);
                    match run_op_sphincs(&s, &msg, &pk, 11, 10_000_000) {
                        Err(()) => lp += 1,
                        Ok((Ok(()), _)) => lu += 1,
                        Ok((Err(_), _)) => {}
                    }
                    lc += 1;
                }
                (lc, lp, lu)
            }));
        }
        for h in handles {
            let (a, b, d) = h.join().unwrap();
            c += a; p += b; u += d;
        }
        let dt = t0.elapsed().as_secs_f64() * 1e3;
        let (r_post, h_post) = read_self_rss_mb();
        println!(
            "  5F Shake256f 49KB alloc-bomb:       cases={:6} panics={} unexp_ok={} dt={:7.1}ms RSS={:.1}->{:.1}MB (HWM={:.1}MB)",
            c, p, u, dt, r_pre, r_post, h_post
        );
        writeln!(csv, "5F_shake256f_49kb_bomb,{},{},{},{:.2},{:.2},{:.2}", c, p, u, dt, r_post, h_post).unwrap();
        total_cases += c; total_panics += p; total_unexp_ok += u;
    }

    let (rss_end, hwm_end) = read_self_rss_mb();
    println!(
        "\nPASS 16 COMPLETE in {:.2}s | TOTAL ADVERSARIAL CASES: {} | PANICS: {} | UNEXPECTED_OK: {} | RSS: {:.2} -> {:.2} MB (delta {:+.2} MB, VmHWM: {:.2} MB)",
        t_start.elapsed().as_secs_f64(),
        total_cases,
        total_panics,
        total_unexp_ok,
        rss0,
        rss_end,
        rss_end - rss0,
        hwm_end
    );
    assert_eq!(total_panics, 0, "PANICS DETECTED IN SLH-DSA AUDIT!");
    assert_eq!(total_unexp_ok, 0, "UNEXPECTED VERIFICATION ACCEPTANCE!");
}

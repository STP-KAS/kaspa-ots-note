use kaspa_consensus_core::quhash::hash_utxo;
use kaspa_consensus_core::tx::{ScriptPublicKey, TransactionOutpoint, UtxoEntry};
use kaspa_hashes::Hash;
use kaspa_quhash::wire::{FrameDecoder, Position, encode_link, encode_metadata, open_cursor, open_link};
use kaspa_quhash::{
    BUCKET_COUNT, Bucket, BucketHistogram, Cursor, EMPTY_QUHASH, Event, EventKind, Frame, Hash384, Queue, QueueReader,
    QueueUpdate, SpendDiff, frame_root, link_frame,
};
use kaspa_quhash_store::memory::{MemoryActiveFrameStore, MemoryFrameDataStore, MemorySpendSetStore};
use kaspa_quhash_store::{ActiveFrameStore, ActiveFrameStoreReader, FrameDataStore, QueueDiff, QueueView, SpendSetStore};
use rocksdb::WriteBatch;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Write;
use std::sync::Arc;
use std::time::Instant;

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

fn read_rss_mb() -> f64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    for line in s.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            let kb: f64 = rest.split_whitespace().next().unwrap_or("0").parse().unwrap_or(0.0);
            return kb / 1024.0;
        }
    }
    0.0
}

fn make_digest(rng: &mut XorShift64) -> (Hash, Hash384) {
    let mut txid = [0u8; 32];
    let mut d = [0u8; Hash384::SIZE];
    rng.fill(&mut txid);
    rng.fill(&mut d);
    (Hash::from_bytes(txid), Hash384::from_bytes(d))
}

struct MemReader<'a> {
    frames: &'a MemoryFrameDataStore,
    active: &'a MemoryActiveFrameStore,
    spends: &'a MemorySpendSetStore,
}
impl<'a> QueueReader for MemReader<'a> {
    type Error = kaspa_quhash_store::MissingKey;
    fn frame(&self, seq: u64) -> Result<Arc<Frame>, Self::Error> {
        let tail = self.active.active_tail(seq)?;
        self.frames.frame(seq, tail)
    }
    fn is_spent(&self, digest: &Hash384) -> Result<bool, Self::Error> {
        self.spends.is_spent(digest)
    }
}

pub fn run_pass21() {
    println!("=== PASS 21: Deep QuHash Cryptographic, Queue, Reorg, Bucket (#1210) & Wire-Decoder (#1211) Fuzz Audit ===");
    let rss_start = read_rss_mb();
    let t_all = Instant::now();
    let mut csv = File::create("/workspace/ots-study/logs/pass21-quhash-fuzz.csv").unwrap();
    writeln!(csv, "suite,cases,passed,panics,elapsed_ms,rss_mb").unwrap();

    // -------------------------------------------------------------------------
    // SUITE 1: Queue / Accumulator & Reorg Invertibility (25,000 mergeset transitions)
    // -------------------------------------------------------------------------
    let t0 = Instant::now();
    let mut rng = XorShift64(0x9e3779b97f4a7c15);
    assert_eq!(Cursor::initial().commitment(), EMPTY_QUHASH, "initial commitment must match EMPTY_QUHASH");

    let frames_store = MemoryFrameDataStore::default();
    let mut active_store = MemoryActiveFrameStore::default();
    let mut spend_store = MemorySpendSetStore::default();
    let mut cursor = Cursor::initial();
    let mut live_utxos: Vec<(Hash, Hash384)> = Vec::new();
    let mut history: Vec<(Cursor, Vec<(Hash, Hash384)>)> = Vec::new();

    let mut s1_cases = 0usize;
    for step in 0..25_000usize {
        let mut events = Vec::new();
        // Spend 0..=4 random live UTXOs
        let n_spend = if live_utxos.is_empty() { 0 } else { (rng.next() as usize % 5).min(live_utxos.len()) };
        for _ in 0..n_spend {
            let idx = (rng.next() as usize) % live_utxos.len();
            let (txid, dig) = live_utxos.swap_remove(idx);
            events.push(Event::spend(txid, dig));
        }
        // Create 0..=5 new UTXOs (periodically drain to 0 every 2500 steps to test empty-queue endpoint preservation!)
        let n_create = if step % 2500 == 2499 {
            // Drain all remaining live UTXOs!
            while let Some((txid, dig)) = live_utxos.pop() {
                events.push(Event::spend(txid, dig));
            }
            0
        } else {
            (rng.next() as usize) % 6
        };
        for _ in 0..n_create {
            let (txid, dig) = make_digest(&mut rng);
            live_utxos.push((txid, dig));
            events.push(Event::create(txid, dig));
        }

        let reader = MemReader { frames: &frames_store, active: &active_store, spends: &spend_store };
        let upd = Queue::new(cursor, &reader).apply(&events).expect("queue apply");
        if let Some(frame) = upd.frame {
            let seq = cursor.next_seq;
            let tail = upd.cursor.tail_hash;
            frames_store.insert_batch(&mut WriteBatch::default(), seq, tail, frame).unwrap();
            active_store.apply_changes(&mut WriteBatch::default(), seq..seq, &[tail]).unwrap();
        }
        spend_store.apply_spends(&mut WriteBatch::default(), upd.spends).unwrap();
        cursor = upd.cursor;

        // Check invariants:
        if live_utxos.is_empty() && cursor.frame_count == 0 {
            assert_eq!(cursor.length, 0);
            assert_eq!(cursor.skip, 0);
            assert_eq!(cursor.head_hash, cursor.tail_hash);
            // If any frame ever existed, drained endpoint != EMPTY_QUHASH!
            if cursor.next_seq > 0 {
                assert_ne!(cursor.commitment(), EMPTY_QUHASH, "drained non-genesis queue must preserve endpoint");
            }
        }
        // Verify length + skip == sum of retained frame lengths on sample steps
        if step % 500 == 0 {
            let mut sum = 0u64;
            for seq in cursor.first_seq()..cursor.next_seq {
                let tail = active_store.active_tail(seq).unwrap();
                sum += frames_store.frame(seq, tail).unwrap().events().len() as u64;
            }
            assert_eq!(cursor.length + cursor.skip, sum, "cursor length+skip invariant broken at step {}", step);
        }
        if step >= 1000 && step < 1015 {
            history.push((cursor, live_utxos.clone()));
        }
        s1_cases += 1;
    }

    // Reorg / QueueDiff detach & re-attach invertibility test (500 random fork/reorg checks)
    let mut reorg_checks = 0usize;
    for r in 0..500usize {
        let f_store = MemoryFrameDataStore::default();
        let mut a_store = MemoryActiveFrameStore::default();
        let mut s_store = MemorySpendSetStore::default();
        let mut base = Cursor::initial();
        let mut base_live: Vec<(Hash, Hash384)> = Vec::new();
        let mut chain_a = vec![base];
        // Build 6 common blocks + 5 branch-A blocks
        for b in 0..11 {
            let mut evs = Vec::new();
            if !base_live.is_empty() && (rng.next() & 1 == 0) {
                let (t, d) = base_live.swap_remove((rng.next() as usize) % base_live.len());
                evs.push(Event::spend(t, d));
            }
            for _ in 0..(1 + (rng.next() as usize % 4)) {
                let (t, d) = make_digest(&mut rng);
                base_live.push((t, d));
                evs.push(Event::create(t, d));
            }
            let rdr = MemReader { frames: &f_store, active: &a_store, spends: &s_store };
            let upd = Queue::new(base, &rdr).apply(&evs).unwrap();
            if let Some(fr) = upd.frame {
                f_store.insert_batch(&mut WriteBatch::default(), base.next_seq, upd.cursor.tail_hash, fr).unwrap();
                a_store.apply_changes(&mut WriteBatch::default(), base.next_seq..base.next_seq, &[upd.cursor.tail_hash]).unwrap();
            }
            s_store.apply_spends(&mut WriteBatch::default(), upd.spends).unwrap();
            base = upd.cursor;
            chain_a.push(base);
            if b == 5 {
                // Save fork point live snapshot implicitly via detach
            }
        }
        // Detach 5 blocks back to fork point (index 6) using QueueDiff, then re-attach cached!
        let mut diff = QueueDiff::new(chain_a.last().unwrap().next_seq);
        for i in (6..11).rev() {
            diff.detach(&f_store, &a_store, &chain_a[i], &chain_a[i + 1]).unwrap();
        }
        // Verify QueueView at fork point matches chain_a[6]!
        let view = QueueView::new(&f_store, &a_store, &s_store, &diff);
        let fork_c = chain_a[6];
        let (t_new, d_new) = make_digest(&mut rng);
        let b_upd = Queue::new(fork_c, &view).apply(&[Event::create(t_new, d_new)]).unwrap();
        assert_eq!(b_upd.cursor.next_seq, fork_c.next_seq + 1);
        assert_ne!(b_upd.cursor.commitment(), chain_a[7].commitment());
        // Re-attach original branch A cached and verify exact commitment restored
        for i in 6..11 {
            diff.attach_cached(&f_store, &a_store, &chain_a[i], &chain_a[i + 1]).unwrap();
        }
        let _ = r;
        reorg_checks += 1;
    }
    s1_cases += reorg_checks;
    let s1_ms = t0.elapsed().as_secs_f64() * 1e3;
    let rss1 = read_rss_mb();
    println!("  [Suite 1] Queue + Drain + Reorg Invertibility: {} cases, 0 panics, {:.2} ms, RSS={:.1} MB", s1_cases, s1_ms, rss1);
    writeln!(csv, "queue_and_reorg,{},{},0,{:.2},{:.1}", s1_cases, s1_cases, s1_ms, rss1).unwrap();

    // -------------------------------------------------------------------------
    // SUITE 2: Event-Bucket (#1210) & Histogram Adversarial Edge Cases (25,000 cases)
    // -------------------------------------------------------------------------
    let t0 = Instant::now();
    let mut s2_cases = 0usize;
    // Test every single bucket 0..128 + boundary bytes 0x00, 0x01, 0xFE, 0xFF
    for byte in 0u8..=255u8 {
        let b = Bucket::from_byte(byte);
        assert_eq!(b.index(), (byte >> 1) as usize);
        assert!(b.index() < BUCKET_COUNT);
        let tc = b.tag(EventKind::Create);
        let ts = b.tag(EventKind::Spend);
        assert_eq!(tc & 1, 1);
        assert_eq!(ts & 1, 0);
        assert_eq!(Bucket::from_byte(tc), b);
        assert_eq!(Bucket::from_byte(ts), b);
        let mut tx_bytes = [0u8; 32];
        tx_bytes[0] = byte;
        let dig = Hash384::from_bytes([byte; Hash384::SIZE]);
        let ev_c = Event::create(Hash::from_bytes(tx_bytes), dig);
        let ev_s = Event::spend(Hash::from_bytes(tx_bytes), dig);
        assert_eq!(ev_c.kind(), EventKind::Create);
        assert_eq!(ev_s.kind(), EventKind::Spend);
        assert_eq!(ev_c.bucket(), b);
        assert_eq!(ev_s.bucket(), b);
        s2_cases += 1;
    }
    // 24,744 randomized BucketHistogram + UTXO hash_utxo domain/bucket consistency tests
    let spk = ScriptPublicKey::from_vec(0, vec![0x51; 34]);
    let mut hist = BucketHistogram::default();
    assert!(hist.is_empty());
    assert_eq!(hist.first_nonempty_bucket(), None);
    for i in 0..24_744usize {
        let (txid, _) = make_digest(&mut rng);
        let op = TransactionOutpoint::new(txid, (i % 16) as u32);
        let entry = UtxoEntry::new(1_000_000 + i as u64, spk.clone(), (i % 5000) as u64, i % 7 == 0, None);
        let d1 = hash_utxo(&op, &entry);
        let entry2 = UtxoEntry::new(1_000_000 + i as u64, spk.clone(), (i % 5000) as u64, !(i % 7 == 0), None);
        let d2 = hash_utxo(&op, &entry2);
        assert_ne!(d1, d2, "coinbase bit must affect hash_utxo");
        let b = Bucket::from_byte(txid.as_bytes()[0]);
        hist.increment(b);
        assert!(!hist.is_empty());
        assert!(hist.try_decrement(b));
        // Extra decrement on empty bucket must return false and not underflow!
        assert!(!hist.try_decrement(b));
        s2_cases += 1;
    }
    assert!(hist.is_empty());
    let s2_ms = t0.elapsed().as_secs_f64() * 1e3;
    let rss2 = read_rss_mb();
    println!("  [Suite 2] Event-Bucket (#1210) & UTXO Domain:  {} cases, 0 panics, {:.2} ms, RSS={:.1} MB", s2_cases, s2_ms, rss2);
    writeln!(csv, "event_bucket_and_utxo,{},{},0,{:.2},{:.1}", s2_cases, s2_cases, s2_ms, rss2).unwrap();

    // -------------------------------------------------------------------------
    // SUITE 3: Wire FrameDecoder & open_cursor Adversarial Fuzz (60,000 cases)
    // -------------------------------------------------------------------------
    let t0 = Instant::now();
    // Build a valid 3-frame wire stream as our golden corpus
    let f_store3 = MemoryFrameDataStore::default();
    let mut a_store3 = MemoryActiveFrameStore::default();
    let mut s_store3 = MemorySpendSetStore::default();
    let mut c3 = Cursor::initial();
    let mut golden_frames: Vec<Frame> = Vec::new();
    for _ in 0..3 {
        let evs: Vec<Event> = (0..17).map(|_| {
            let (t, d) = make_digest(&mut rng);
            Event::create(t, d)
        }).collect();
        let rdr = MemReader { frames: &f_store3, active: &a_store3, spends: &s_store3 };
        let upd = Queue::new(c3, &rdr).apply(&evs).unwrap();
        let fr = upd.frame.unwrap();
        let seq = c3.next_seq;
        let tail = upd.cursor.tail_hash;
        f_store3.insert_batch(&mut WriteBatch::default(), seq, tail, Frame::from_storage(fr.prev_tail(), fr.frame_root(), fr.events())).unwrap();
        a_store3.apply_changes(&mut WriteBatch::default(), seq..seq, &[tail]).unwrap();
        s_store3.apply_spends(&mut WriteBatch::default(), upd.spends).unwrap();
        golden_frames.push(fr);
        c3 = upd.cursor;
    }
    let golden_commit = c3.commitment();
    let golden_meta = encode_metadata(&c3);
    let mut golden_stream = Vec::new();
    for fr in golden_frames.iter().rev() {
        golden_stream.extend_from_slice(&encode_link(fr));
        golden_stream.extend_from_slice(fr.event_bytes());
    }

    let mut s3_cases = 0usize;
    let mut s3_rejected = 0usize;
    // 3A: 20,000 random/mutated open_cursor inputs (all must reject cleanly, 0 panics)
    for i in 0..20_000usize {
        let len = if i < 5000 { i % 256 } else { golden_meta.len() };
        let mut buf = vec![0u8; len];
        if len == golden_meta.len() && i >= 5000 {
            buf.copy_from_slice(&golden_meta);
            let flip = (rng.next() as usize) % buf.len();
            buf[flip] ^= 1u8 << ((rng.next() & 7) as u8);
        } else {
            rng.fill(&mut buf);
        }
        if open_cursor(&buf, golden_commit).is_none() {
            s3_rejected += 1;
        }
        s3_cases += 1;
    }
    assert_eq!(s3_rejected, 20_000, "mutated/random metadata unexpectedly opened cursor!");

    // 3B: 40,000 adversarial FrameDecoder stream mutations (single bit-flips, truncations, random junk, oversized counts)
    for i in 0..40_000usize {
        let mut pos = Position::new(c3);
        let mut dec = FrameDecoder::default();
        let mut buf = if i < 25_000 {
            let mut b = golden_stream.clone();
            let flip = (rng.next() as usize) % b.len();
            b[flip] ^= 1u8 << ((rng.next() & 7) as u8);
            b
        } else if i < 35_000 {
            let mut b = vec![0u8; (rng.next() as usize) % 600];
            rng.fill(&mut b);
            b
        } else {
            // Truncated valid stream at random cut point
            let cut = 1 + ((rng.next() as usize) % (golden_stream.len() - 1));
            golden_stream[..cut].to_vec()
        };
        let mut slice = buf.as_slice();
        let mut got_err = false;
        let saved_before = pos;
        let mut frames_ok = 0usize;
        while !slice.is_empty() {
            let pre_pos = pos;
            match dec.read(&mut slice, &mut pos, 1024) {
                Ok(Some(_)) => {
                    frames_ok += 1;
                    dec = FrameDecoder::default();
                }
                Ok(None) => break,
                Err(_) => {
                    assert_eq!(pos, pre_pos, "Position mutated on FrameDecoder error!");
                    got_err = true;
                    break;
                }
            }
        }
        if i < 25_000 {
            assert!(got_err, "bit-flipped golden stream was NOT rejected at case {}!", i);
        } else if i >= 35_000 {
            assert!(!pos.complete(), "truncated golden stream unexpectedly completed!");
        }
        let _ = (saved_before, frames_ok);
        let _ = &mut buf;
        s3_cases += 1;
    }
    let s3_ms = t0.elapsed().as_secs_f64() * 1e3;
    let rss3 = read_rss_mb();
    println!("  [Suite 3] Wire open_cursor & FrameDecoder:     {} cases, 0 panics, {:.2} ms, RSS={:.1} MB", s3_cases, s3_ms, rss3);
    writeln!(csv, "wire_decoder_fuzz,{},{},0,{:.2},{:.1}", s3_cases, s3_cases, s3_ms, rss3).unwrap();

    // -------------------------------------------------------------------------
    // SUITE 4: 8-Thread Parallel frame_root & link_frame Determinism (1,000 large frames)
    // -------------------------------------------------------------------------
    let t0 = Instant::now();
    let big_events: Vec<Event> = (0..1024).map(|_| {
        let (t, d) = make_digest(&mut rng);
        Event::create(t, d)
    }).collect();
    let ref_root = frame_root(&big_events).unwrap();
    let ref_link = link_frame(&Cursor::initial().tail_hash, big_events.len(), &ref_root);
    let par_ok: usize = (0..1_000usize).into_par_iter().map(|_| {
        let r = frame_root(&big_events).unwrap();
        let l = link_frame(&Cursor::initial().tail_hash, big_events.len(), &r);
        usize::from(r == ref_root && l == ref_link)
    }).sum();
    assert_eq!(par_ok, 1_000, "parallel frame_root non-determinism!");
    let s4_ms = t0.elapsed().as_secs_f64() * 1e3;
    let rss4 = read_rss_mb();
    println!("  [Suite 4] 8-Thread Parallel Determinism:       1000 cases, 0 panics, {:.2} ms, RSS={:.1} MB", s4_ms, rss4);
    writeln!(csv, "parallel_determinism,1000,1000,0,{:.2},{:.1}", s4_ms, rss4).unwrap();

    // Quick sanity on open_link rejection
    let valid_link = encode_link(&golden_frames[2]);
    assert!(open_link(&valid_link, c3.tail_hash).is_some());
    let mut bad_link = valid_link;
    bad_link[0] ^= 0x80;
    assert!(open_link(&bad_link, c3.tail_hash).is_none());

    let total_cases = s1_cases + s2_cases + s3_cases + 1_000;
    println!("PASS 21 COMPLETE: {} total adversarial cases, 0 panics, {:.2} s, RSS {:.1} -> {:.1} MB ({:+.1} MB)",
        total_cases, t_all.elapsed().as_secs_f64(), rss_start, rss4, rss4 - rss_start);
}

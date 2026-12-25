# wots-c-study — Rust harness for the 25 December 2026 `OpWotsC` / `OpSphincs` study

> **Experimental. Not advice. Not a pin.** tKAS has no value. The [disclaimer](../../DISCLAIMER.md) applies.

This folder is the exact harness source used for Passes 1–12 (Findings 29–40) on 25 December 2026, copied unchanged from the working tree. `target/` is not committed. `Cargo.lock` (115 KB) is not committed; `Cargo.toml` pins are below, and `cargo build` regenerates a lockfile.

Raw outputs of those runs are in [attempts/2026-12-25/logs/](../../attempts/2026-12-25/logs/).

## Upstream dependency

- `kaspanet/rusty-kaspa`, branch `pq`, commit `e5fdb3e5a7ae90f9714c782063118f5945769014` (PR #1201 `OpWotsC` `0xdd`, merged 24 Dec 2026; PR #1199 `OpSphincs` `0xdb` / `OpSigHash` `0xdc`). A read-only `git fetch origin pq` on 25 Dec 2026 at 09:09 Brussels time showed `origin/pq` still at `e5fdb3e5`.
- Every `kaspa-*` dependency in `Cargo.toml` is a **path** dependency written as `../rusty-kaspa/...`. That path was correct when the crate lived beside the `rusty-kaspa` checkout. From this folder it is not. Either place a `pq` @ `e5fdb3e5` checkout at `sim/rusty-kaspa`, or edit the six path entries to point at your checkout. Do not commit that checkout here.
- Other pins: `slh-dsa = "=0.2.0"`, `secp256k1 = "0.29.0"`, `blake3 = "1.8.3"`, `rayon = "1.8.0"`, `tokio = "1"`. Edition 2024. Building `kaspad` itself needs `protoc` (the study used `protoc 3.21.12`).

```bash
cargo build --release
./target/release/wots-c-study <subcommand>
```

## Subcommands

| Subcommand | What it runs | Pass / finding |
| --- | --- | --- |
| `audit` | `OpWotsC` correctness, semantics, edge cases, script-unit boundary, `pq_activation` gating | Pass 1, Finding 29 |
| `bench` | `OpWotsC` verification latency, signature size, mass and the 139,000-unit pricing | Pass 2, Finding 30 |
| `forge` | 40-seed key-reuse and forgery checks | Pass 3, Finding 31 |
| `covenant` | 54-byte `OpWotsC` covenant vault shape | Pass 4, Finding 32 |
| `pass5` | 10,000 signing trials, 500-seed Pareto over `w`, conflict-race bit drop, forgery cliff | Pass 5, Finding 33 |
| `pass6` | 20-hop covenant vault lifecycle, KIP-0009 storage-mass cliff, intermediate-hop attacks | Pass 6, Finding 34 |
| `pass7` | 100-block (10 s at 10 BPS) mixed-traffic and fee-market simulation | Pass 7, Finding 35 |
| `pass8` | Worst-case adversarial block timing, `OpWotsC` vs `OpSphincs` | Pass 8, Finding 36 |
| `pass9` | All 12 FIPS 205 `OpSphincs` parameter sets, honest and adversarial blocks | Pass 9, Finding 37 |
| `pass10` | Live isolated TN14 `kaspad`: `OpWotsC` spend, 3-hop vault, 16-check mempool-vs-consensus, `OpSphincs` spend | Pass 10, Finding 38 |
| `pass13` | Patched per-parameter-set `OpSphincs` repricing proof-of-fix (adversarial matrix, 25-block burst, 12-set honest trade-off) | Pass 13, Finding 41 |
| `pass14` | 94-byte Hybrid PQ Covenant Vault (`OpWotsC` fast-path + `OpSphincs` `Sha2_128s` recovery) on stock TN14 `kaspad` | Pass 14, Finding 42 |
| `wave4` | Live isolated TN14 `kaspad`: single-block adversarial matrix, 1-input vs multi-tx core scaling, 25-block bursts, mempool-to-template drain | Passes 11–12, Findings 39–40 |
| `wave2` | `pass5` through `pass8` in order | — |
| `all` (default) | `audit`, `bench`, `forge`, `covenant` | — |

`pass5`, `pass6`, `pass9` and `wave4` write CSV files to the absolute directory `/workspace/ots-study/logs/`. Create that directory first, or change those paths, or the CSV write fails (some writes are ignored with `.ok()`, the `wave4` writes panic).

## Isolated loopback TN14 `kaspad` (Passes 10–12)

`pass10` and `wave4` talk to a local `kaspad` over gRPC at `127.0.0.1:28110`. Start only your own node, on these loopback ports, with its own data directory, so it cannot collide with any TN10 node, miner or wallet:

```bash
kaspad \
  --testnet --netsuffix=14 \
  --enable-unsynced-mining \
  --nodnsseed \
  --disable-upnp \
  --utxoindex \
  --appdir=<fresh temporary directory> \
  --rpclisten=127.0.0.1:28110 \
  --rpclisten-borsh=127.0.0.1:28210 \
  --rpclisten-json=127.0.0.1:28310 \
  --listen=127.0.0.1:28111
```

Record the exact PID of the node you started and stop only that PID (`kill <PID>`). Never use `pkill kaspad` or `killall kaspad`. Delete the temporary data directory afterwards.

`wave4` reads the environment variable `KASPAD_PID` to sample that process's RSS and CPU during the bursts. If it is unset, those columns read `0`.

## Gotchas found in Waves 1–4

1. **Committed storage mass on miner-crafted transactions.** A transaction placed straight into a block through `submit_block` must carry its exact KIP-0009 contextual mass: `tx.set_mass(storage_mass)`. Otherwise the block is accepted by the RPC but disqualified from the virtual chain (`calculated contextual mass (including storage mass) N is not equal to the committed mass field 0`), and the measured `submit_block` time is not a real validation time. The first Wave 4 attempt hit this. Always audit the `kaspad` log for `disqualified from virtual chain` and `Rejecting transaction` after a run; the logged Wave 4 run has 0 of each.
2. **Unconfirmed funding outputs.** Fan-out transactions with 40 outputs are large. If several share one block's mass budget, later ones stay unconfirmed and their outputs are missing, which shows up as UTXO-invalid transactions in crafted blocks. Mine after each fan-out transaction and keep mining until a template holds only the coinbase.
3. **Block storage-mass limit.** Honest 1-in/2-out spends of 1 tKAS outputs pushed a 123-transaction block over the `500,000` persistent storage-mass limit (`block persistent storage mass 524161 exceeds limit of 500000`). The logged honest `OpWotsC` blocks are 1-in/1-out.
4. **Per-transaction signature bytes count toward compute mass.** Multi-transaction `OpSphincs` blocks hit `block compute mass ... exceeds limit of 500000` even when the per-check estimate fit. The logged multi-tx blocks use 6 × 19 = 114 `Shake192f` checks and 8 × 20 = 160 `Shake128f` checks, so compare them per check against the 1-input blocks.
5. **TN14 minimum relay fee is `100 sompi/mass`.** A `50,000` sompi fee was rejected: `transaction has 50000 fees which is under the required amount of 204900 for compute mass 2049`.
6. **TN14 coinbase is `44 tKAS`** (`4,400,000,000` sompi) and **`coinbase_maturity = 1000`**. Mine at least about 1,015 blocks before spending, and size funding outputs under one coinbase.
7. **TN14 output cap.** An output above the maximum was rejected: `transaction output 1 value is higher than the max allowed of 2900000000000000000`.
8. **gRPC client timeout is 5,000 ms by default** (`REQUEST_TIMEOUT_DURATION`). One adversarial `Shake192f` block takes about 750 ms, so single submissions fit. An earlier Wave 4 design that submitted 25 sibling blocks built on one tip failed with `RPC request timeout`. The logged bursts are sequential chains, one block on the previous tip. For sibling layouts or longer bursts, connect with a timeout of at least 60 s.
9. **`OpSigHash` argument.** The honest `OpSphincs` redeem script needs `Op1 OpSigHash`; `OpFalse OpSigHash` fails with `InvalidSigHashTypeLength(0)`.
10. **Mempool sigop limit is relay-only.** `MAX_STANDARD_P2SH_SIG_OPS = 15` rejected a 16-`OpWotsC` P2SH spend in the mempool, while consensus accepted the same transaction inside a miner-crafted block (`report=Success`).

## Research patch prototype

- [patches/opsphincs-per-set-repricing-e5fdb3e5.patch](patches/opsphincs-per-set-repricing-e5fdb3e5.patch): local research prototype for Pass 13 (not submitted upstream).

## Wave 6 subcommands (Passes 15–16, PR #1214 `045eb46a`)

- `pass15`: Live isolated TN14 `kaspad` verification of merged upstream PR #1214 (`045eb46a`) across all 12 FIPS 205 `OpSphincs` sets + 25-block sustained burst on the slowest set (`Shake256f`).
- `pass16`: In-process RustCrypto `slh-dsa 0.2.0` conformance, 12×12 cross-set matrix, 8-thread determinism, PR #1214 charge-ordering check, and 56,204-case adversarial `TxScriptEngine` stress/fuzz suite.

## Wave 7 subcommands (Passes 17–18, `pq` HEAD `045eb46a`)

- `pass17`: `OpWotsC` 54,368-case adversarial fuzz suite, `OpSigHash` 256-byte flag sweep, and live isolated TN14 amplification matrix (`OpSigHash`, `OpBlake3`, `OpSHA256`, `OpBlake3WithKey`, mixed PQ).
- `pass18`: Live `ComputeBudget` off-by-1 & block-stuffing griefing test, invalid-sig mempool CPU flood, and mempool-vs-consensus asymmetry matrix.

## Wave 8 subcommands & patch (Passes 19–20, `pq` HEAD `045eb46a`)

- `pass19`: Sustained 25-block live TN14 burst of `OpSigHash_P2SH_SINGLE_4000B_70k` (unpatched `2.87 BPS` vs patched `100.62 BPS`) + single-block & 6-flag cycling verification.
- `pass20`: Final live TN14 covenant & stack-memory CPU/RSS sweep (`OpCat`, `OpDup`, `OpTxOutputSpkSubstr`, `OpTxInputSpkSubstr`, `OpTxPayloadSubstr`).
- [patches/opsighash-cache-and-pricing-045eb46a.patch](patches/opsighash-cache-and-pricing-045eb46a.patch): local 86-line proof-of-fix patch adding a 6-slot per-input `sighash_cache` and cache-miss Blake2b pricing to `OpSigHash` (not submitted upstream).

## Waves 9–11 subcommands (Passes 21–26, `pq` HEAD `2833a3d`)

- `pass21`: 111,500-case QuHash queue, bucket, reorg and wire-decoder fuzz.
- `pass22`: `Hash384` hasher comparison, honest and offline-collision workloads.
- `pass23`: live TN14 UTXO churn, sibling conflicts, combined PQ burst, two-node commitment match.
- `pass24`: clean restart and `SIGKILL` persistence check (`PASS24_STEP`).
- `pass25`: pruning-point sync verification (`PASS25_STEP`).
- `pass18` was reused for Pass 26 before/after mempool measurements.
- [patches/opsphincs-mempool-negative-cache-2833a3d.patch](patches/opsphincs-mempool-negative-cache-2833a3d.patch): local bounded mempool negative cache (not submitted upstream).

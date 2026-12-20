# TN10 `v2.3.0` Live Large-Payload `KOC2` Anchoring & Round-Trip Verification (20 Dec 2026)

> **Experimental. Not advice. Not a pin. Not a storm result.** tKAS has no value. The [disclaimer](DISCLAIMER.md) applies to every page.

- **Evidence level:** **A** (all measurements, confirmations, rejections, and round-trip decodes observed directly on a local synced Windows 11 Pro `kaspad v2.3.0` TN10 node with UTXO index, `vDAA ~654,232,004`).
- **Counter:** Local TN10 `v2.3.0` node. Not Pulse's count.
- **Sanitization:** Hosts, IPs, ports, private keys, wallet addresses, covenant IDs, and transaction IDs are omitted.

## 1. What We Tested

We built a deterministic, cryptographically self-verifying binary `KOC2` payload envelope (`sim/koc2-payload.mjs`: 4-byte magic `"KOC2"`, version `1`, flags, 4-byte body length, 8-byte timestamp, 32-byte body SHA-256, 32-byte x-only pubkey, 64-byte Schnorr signature via `kaspa.signMessage`, and deterministic body bytes) and anchored live `tx.version = 0` transactions on TN10 `v2.3.0` from `1 KB` up to `249,000 B` (just beneath `v2.3.0`'s `249,736 B` payload cliff), plus an over-limit negative check at `249,737 B`.

For every confirmed transaction, we fetched the transaction directly back from the live `v2.3.0` node via `getBlocks`, extracted the on-chain `payload`, decoded the `KOC2` envelope, and verified exact byte-for-byte equality, SHA-256 match, and Schnorr signature validity (`kaspa.verifyMessage`).

## 2. Live `v2.3.0` Results (Evidence A)

| Target Payload | `wasmMass` | `nodeMass` | Fee Paid (sompi) | Confirm Latency | On-Chain Round-Trip Decode & Verify |
| ---: | ---: | ---: | ---: | ---: | --- |
| `1,024 B` (1 KB) | `3,738` | `2,648` | `269,800` | `224 ms` | **PASS** (`getBlocks`, exact bytes, SHA-256, Schnorr sig) |
| `65,536 B` (64 KB) | `132,762` | `131,600` | `13,165,000` | `414 ms` | **PASS** (`getBlocks`, exact bytes, SHA-256, Schnorr sig) |
| `204,800 B` (200 KB) | `411,290` | `410,128` | `41,017,800` | `423 ms` | **PASS** (`getBlocks`, exact bytes, SHA-256, Schnorr sig) |
| `249,000 B` (~243.2 KB) | `499,690` | `498,528` | `49,857,800` | `1,028 ms` | **PASS** (`getBlocks`, exact bytes, SHA-256, Schnorr sig) |
| `249,737 B` (over limit) | `501,164` | `1,000,004` (transient) | — | Rejected | **REJECTED:** `transaction transient (storage) mass of 1000004 is larger than max allowed size of 1000000` |

## 3. Practical Notes

- Every confirmed payload from `1,024 B` through `249,000 B` scaled at exactly `2` compute-mass units per payload byte (`4` transient-mass units per byte) and round-tripped byte-for-byte from the local `v2.3.0` node.
- Note that `sim/pack.mjs` in this repository intentionally models `v2.1.0` block mass limits (`{ c: 500_000, t: 1_000_000, s: 500_000 }`) and was left untouched for reproducibility of the earlier `v2.1.0` study.
- All ephemeral P2PK keys used in this run were swept back to `0.0000 tKAS` (`0` UTXOs remaining).

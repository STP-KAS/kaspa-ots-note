# Attempts

Experimental. A row is a logged pass, not a finding to treat as settled. The long writeup is [WHAT-WHY-HOW.md](../WHAT-WHY-HOW.md). The labels are in the [disclaimer](../DISCLAIMER.md).

The landing page is [the note](../README.md). Newest day first. Each table below is that day's passes.

| Day | Opens |
| --- | --- |
| [25 December](#25-december) | Native `OpWotsC` (`0xdd`, `rusty-kaspa` PR #1201 `e5fdb3e5`): Passes 1–4 (audit, latency/mass/139k pricing, 40-seed reuse + forgery, 54 B vault) + Passes 5–8 (10k sign tail / 500-seed Pareto, 20-hop vault, 100-block 10-BPS sim, adversarial CPU-DoS blocks) |
| [17 December](#17-december) | Locked suite, Shorless paint, shop/open tickets, queued flood, the final node-upgrade program, live non-load C / D / E / H, live load F / B / G, MODE=auto 30 minutes, copy-script isolation and a live KOC2 pay, gather-0 fee cap and the miner-vote analog, then IceRiver KS0 Pro stays off TN10 |
| [15 December](#15-december) | Storage mass on the running node, then the receive vault beside the 1984 peg |
| [11 December](#11-december) | One ladder iteration, then isolation at `01b532e8` |
| [9 December](#9-december) | Covenant shapes, SHRINCS, and the clocks |
| [8 December](#8-december) | The queue, the mempool, and the script |
| [4 December](#4-december) | Congestion, and 26 payments in one quiet body |
| [3 December](#3-december) | The one-time key, then one live vault |

## 25 December

Reproduction: harness source [sim/wots-c-study/](../sim/wots-c-study/README.md), raw logs [2026-12-25/logs/](2026-12-25/logs/README.md).

Native `OpWotsC` (`0xdd`) on `kaspanet/rusty-kaspa` branch `pq` (PR #1201, commit `e5fdb3e5`, merged 24 Dec 2026). Four logged release-mode passes in `/workspace/ots-study/wots-c-study` against the real `kaspa-txscript` VM and `MassCalculator` (`TESTNET14_PARAMS`), cross-checked read-only against `STP-KAS/kaspa-master-file` and `STP-KAS/tn-master`. Eight logged release-mode passes (Findings 29–36 in [FINDINGS.md](../FINDINGS.md)).

| Pass | Question | Page |
| --- | --- | --- |
| 00 attempt 1 | Does `OpWotsC` (`0xdd`) enforce its tag, stack order, lengths, digit sum (806, chain 51 ∈ `{0, 16}`), 139,000-unit charge, PQ activation gating, `OpSigHash` composition, and statelessness? | [00/1](2026-12-25/00/1.md) |
| 00 attempt 2 | What are the measured latencies, mass breakdowns, 139,000-unit pricing trade-off, and full-block capacities of `OpWotsC` vs script-level KOC2, Schnorr, and SLH-DSA? | [00/2](2026-12-25/00/2.md) |
| 00 attempt 3 | How fast does `OpWotsC` (`w = 32, l = 52`) degrade under key reuse vs KOC2 (`w = 16, l = 64`) across 40 seeds, and does a live forged witness pass the real `OpWotsC` VM? | [00/3](2026-12-25/00/3.md) |
| 00 attempt 4 | How does a 54-byte `OpWotsC` + `OpSigHash` covenant vault compose, where does storage mass still bind, and where does PR #1201 sit between TN10 and TN14 (`pq`)? | [00/4](2026-12-25/00/4.md) |
| 00 attempt 5 | Across 10,000 signing trials and 500 seeds over `w ∈ {16, 32, 64, 256}`, what is the full WOTS+C Pareto frontier, 10-BPS DAG conflict-race bit drop, and `k = 6..10` live forgery cliff? | [00/5](2026-12-25/00/5.md) |
| 00 attempt 6 | Across a full 20-hop `OpWotsC` covenant vault lifecycle, how do mass and bytes evolve, where does KIP-0009 storage mass kill hop 20, and how do 4 intermediate-hop attacks behave? | [00/6](2026-12-25/00/6.md) |
| 00 attempt 7 | In a 100-block (10 s @ 10 BPS) mixed-traffic & fee-market simulator, what TPS, bandwidth, mempool backlog, and 1-thread vs 8-core validation times emerge? | [00/7](2026-12-25/00/7.md) |
| 12 attempt 26 | Does a bounded mempool negative cache reduce repeated invalid `OpSphincs` submissions on `2833a3d`, and is `OpSigHash` still uncached? | [12/26](2026-12-25/12/26.md) |
| 12 attempt 25 | Do normal and interrupted pruning-point syncs converge to the same QuHash roots after two pruning-point moves? | [12/25](2026-12-25/12/25.md) |
| 12 attempt 24 | Does QuHash storage reopen cleanly after clean restarts and mid-ingestion `SIGKILL`? | [12/24](2026-12-25/12/24.md) |
| 12 attempt 23 | Does live TN14 QuHash validation stay inside the 10-BPS budget under UTXO churn, sibling conflicts and combined PQ load? | [12/23](2026-12-25/12/23.md) |
| 12 attempt 22 | Does an unseeded identity hasher speed up `Hash384` maps safely under offline collision grinding? | [12/22](2026-12-25/12/22.md) |
| 12 attempt 21 | Do QuHash queue, event-bucket and wire-decoder paths panic or accept corrupted sync bytes across 111,500 cases? | [12/21](2026-12-25/12/21.md) |
| 12 attempt 20 | Do `OpCat`, `OpDup`, or `OpTx*Substr` hide any remaining CPU or RSS DoS on `045eb46a`, and what is the final 8-wave security matrix (Passes 1–20)? | [12/20](2026-12-25/12/20.md) |
| 12 attempt 19 | What is the live 25-block sustained BPS of unpatched `OpSigHash` (`0xdc`) on `045eb46a`, and does a per-input sighash cache + Blake2b pricing patch restore >10 BPS? | [12/19](2026-12-25/12/19.md) |
| 12 attempt 18 | How do `ComputeBudget` griefing, invalid-signature mempool CPU burn, and mempool-vs-consensus asymmetries behave on live TN14 `kaspad` (`045eb46a`)? | [12/18](2026-12-25/12/18.md) |
| 12 attempt 17 | Do `OpWotsC`, `OpSigHash`, or hash opcodes on `pq` HEAD `045eb46a` still harbor panics or >100 ms consensus 10-BPS breaks? | [12/17](2026-12-25/12/17.md) |
| 11 attempt 16 | Is RustCrypto's `slh-dsa 0.2.0` (`OpSphincs` backend) safe and mature enough vs OpenSSL under a static + 56,204-case adversarial `TxScriptEngine` audit? | [11/16](2026-12-25/11/16.md) |
| 11 attempt 15 | Does merged upstream PR #1214 (`045eb46a`) make all 12 FIPS 205 `OpSphincs` sets safe under 100 ms / 10 BPS on live TN14 `kaspad`? | [11/15](2026-12-25/11/15.md) |
| 11 attempt 14 | Can a 94-byte Hybrid PQ Covenant Vault (`OpWotsC` fast-path + stateless `OpSphincs` `Sha2_128s` recovery) run end-to-end on unmodified TN14 `kaspad`? | [11/14](2026-12-25/11/14.md) |
| 11 attempt 13 | Does a per-parameter-set `OpSphincs` script-unit repricing patch eliminate the 750 ms / 1.33 BPS CPU-DoS on live TN14 `kaspad`, and what is the honest capacity trade-off? | [11/13](2026-12-25/11/13.md) |
| 09 attempt 12 | Under sustained 25-block live TN14 bursts and multi-block mempool floods, what effective BPS, 10-BPS lag, RSS, and template-drain rates occur? | [09/12](2026-12-25/09/12.md) |
| 09 attempt 11 | What are live TN14 `kaspad` `submit_block` latencies for adversarial `OpWotsC` vs `OpSphincs` blocks, and does live consensus parallelize across inputs? | [09/11](2026-12-25/09/11.md) |
| 00 attempt 10 | Do `OpWotsC`, a 3-hop 54-byte covenant vault, `OpSphincs`, the KIP-0009 cliff, and the 16-check mempool-vs-consensus gap hold on a live isolated TN14 `kaspad`? | [00/10](2026-12-25/00/10.md) |
| 00 attempt 9 | Across all 12 FIPS 205 `OpSphincs` (`0xdb`) parameter sets, which ones exceed 100 ms in adversarial blocks under flat 200,000-unit pricing? | [00/9](2026-12-25/00/9.md) |
| 00 attempt 8 | Under worst-case adversarial blocks strictly `<= 500,000` compute mass, is `OpWotsC` (139k units) CPU-DoS safe at 10 BPS, and how does it compare with `OpSphincs` (flat 200k units)? | [00/8](2026-12-25/00/8.md) |

## 17 December

The findings map is [FINDINGS.md](../FINDINGS.md). Hour 17 attempt 11 logged that an IceRiver KS0 Pro stays off Testnet 10: 200 GH/s ≈ 5,400 × live TN10 (~36.94 MH/s), IceRiver cannot write the 13-byte KVOT vote, the node is loopback-only with no stratum listener, stock-versus-vote analog already on the desk. The box stays on its current Kaspa pool. Hour 17 attempt 10 capped the 87× fee reserve at 2 tKAS so a 5.51 tKAS tab that gathered 0 could convert 1 tKAS → 2 cents (peg true, sixpack `73652be`), restored four KVOT votes beside ten STP Desk, and measured leftover `koc2Fit` 26 with votes on. Hour 17 attempt 9 ran copy-script isolation of E and a live KOC2 pay on rusty-kaspa v2.3.0. e-copy first rejected script-verify. e-zero rejected output 2 zero value. Honest sweep submitted. Pay `e9cfd833` sat in chain block `432c55e7` (48 txs, leftover `koc2Fit` 13). Hour 17 attempt 8 ran MODE=auto 30 minutes on rusty-kaspa v2.3.0. `stop=time`. Combined flood ack 3,182,583. Leftover under auto `koc2Fit` average 6.9, compute binds first. Hour 17 attempt 7 ran live load F / B / G on rusty-kaspa v2.3.0. Floor 30 minutes `stop=time`. Combined flood ack 1,554,018. Crowded leftover `koc2Fit` average 16, storage binds first. MODE=auto APPCRASH `0xc0000005`. Hour 17 attempt 6 ran live non-load C / D / E / H on rusty-kaspa v2.3.0. Allowance as output 2 submitted. Restored-guard pay-b mempool double-spend. Unsigned 2 tKAS inbox deposit then honest sweep. Value-0 isolation. KOC1 `previous == guard` failed in the assembler. Hour 17 attempt 5 is the final program: security-gap hunting for the next node update. Quiet v2.3.0 leftover still admits 26 KOC2 pays. Hour 17 attempt 4 queued the classroom mint+swap+flood slice (now attempt F, run as 17/7). Hour 17 attempt 3 linked shop spend, Paper Hall open, and pool put/take to Shorless tickets and shares. Water YOU RECEIVE water at cafe; TESLA open YOU RECEIVE 1 TESLA escrow; put YOU RECEIVE 8851 pool shares. Local 4 / 4 and 8 / 8 twice, Origin CORS 204. Pin `client.mjs?v=223`. sixpack `efbcd5a`. Hour 17 attempt 2 linked every 1984 convert/mint/pool swap to Shorless YOU PAY / YOU RECEIVE. Convert invoices 20 tKAS → 0.44 K Dollar; the thin AMM would give 0.06. Local 4 / 4 and 8 / 8 twice, Origin CORS 204. Pin `client.mjs?v=221`. sixpack `29e56a0`. Hour 17 attempt 1 ran `cargo test --locked --offline` at `michaelsutton/kaspa-ots-chain` `140884c` (43 / 43). Parent `fe557af` adds `require(previous != guard)` to KOC1. Demos still show KOC2 redeem 7,073 bytes, 26 empty-block self-funded payments, and inbox `200 − 10 + 5 = 195`. No issue, comment, or pull request was opened upstream.

| Pass | Question | Page |
| --- | --- | --- |
| 17 attempt 11 | Does this desk point an IceRiver KS0 Pro at Testnet 10 to compare it with KVOT WASM vote miners? | [17/11](2026-12-17/17/11.md) |
| 17 attempt 10 | After the gather-0 screenshot, does a 2 tKAS fee-reserve cap let a 5.51 tKAS tab convert, and do four KVOT votes beside ten STP Desk change leftover on a quiet v2.3.0 body? | [17/10](2026-12-17/17/10.md) |
| 17 attempt 9 | After the 30-minute floor and MODE=auto, does a copied-script extra output fail isolation when submitted first, and does a live KOC2 pay sit in a body that already carries ordinary traffic? | [17/9](2026-12-17/17/9.md) |
| 17 attempt 8 | After auto APPCRASH twice, does MODE=auto hold 30 minutes on a quiet restored v2.3.0 node, and what leftover does a cap-50,000 body leave? | [17/8](2026-12-17/17/8.md) |
| 17 attempt 7 | On live v2.3.0, do mint+swap+flood hold 30 minutes at floor 100, what leftover does a crowded body leave, and does MODE=auto survive? | [17/7](2026-12-17/17/7.md) |
| 17 attempt 6 | On live v2.3.0, do non-load C / D / E / H submit: allowance as output, restored-guard race, unsigned inbox then value-0, KOC1 previous==guard? | [17/6](2026-12-17/17/6.md) |
| 17 attempt 5 | Final program: what would this desk test for the next node update? Quiet v2.3.0 leftover still admits 26. Attempts B–H open. | [17/5](2026-12-17/17/5.md) |
| 17 attempt 4 | Queued: this is the prompt for Grok Build. Findings 1–19 settled. Test mint+swap+flood at scale. Remco holds the agenda. | [17/4](2026-12-17/17/4.md) |
| 17 attempt 3 | After convert paints the invoice, do Paper Hall open, shop spend, and pool put/take carry Shorless YOU PAY / YOU RECEIVE of the thing that actually settles? | [17/3](2026-12-17/17/3.md) |
| 17 attempt 2 | After the KOC review, does every 1984 swap paint Shorless YOU PAY / YOU RECEIVE, and does convert still lock the invoice when the AMM book is thinner than the oracle? | [17/2](2026-12-17/17/2.md) |
| 17 attempt 1 | At the pin that invites public review, does the locked suite still pass, and does KOC1 now refuse a terminal key reinstalling its own guard? | [17/1](2026-12-17/17/1.md) |

## 15 December

The findings map is [FINDINGS.md](../FINDINGS.md). Hour 17 attempt 69 found Sutton's argent-playground DexCore/DexPair (draft whole-lot fixed ratio) and implemented a classroom analog with partial fills, register_pair, pair-put, ratio swap, and move_reserve on the Shorless DEX. Local DexCore 4 / 4 wall 12493 ms and public Origin 4 / 4 wall 12945 ms, CORS 204. Origin pin `client.mjs?v=218`. sixpack `ff9387d`. Highly theoretical. There is no real dollar. Not Kaspa Dollar. Not on-chain Argent. Hour 17 attempt 68 enlarged the Shorless vault into a classroom DEX with exact YOU PAY / YOU RECEIVE, want-amount reverse quote, and classroom euro 1:1 with K Dollar near instant. Local 8 / 8 want 5.00 then fiat roundtrip wall 23412 ms and public Origin 8 / 8 wall 26213 ms, CORS 204. Origin pin `client.mjs?v=217`. sixpack `57a4c48`. Highly theoretical. There is no real dollar. Not Kaspa Dollar. Hour 17 attempt 67 added a classroom tKAS and K Dollar pool beside the Shorless vault (put, buy either side, transfer shares, take). Local 5 / 5 wall 3402 ms and public Origin 5 / 5 wall 5229 ms, CORS 204. Origin pin `client.mjs?v=216`. sixpack `8b09744`. Restore #6 after APPCRASH `0xc0000005`. Highly theoretical. There is no real dollar. Not Kaspa Dollar. Hour 17 attempt 66 kept the covering coin on a funded-tab swap that had reported gather 0 and a spinning Done (1 tKAS → 2 cents peg true local wall 914 ms and public Origin wall 1515 ms, CORS 204). Origin pin `client.mjs?v=215`. sixpack `a96482d`. Not Kaspa Dollar. Hour 17 attempt 65 cut the bank hall to one K Dollar clerk and raised a 0.1 tKAS swap to the 0.01 mint floor (1 cent peg true local wall 6.184 s and public Origin wall 5.970 s, CORS 204). Origin pin `client.mjs?v=214`. sixpack `3083a30`. Not Kaspa Dollar. Hour 17 attempt 64 ran a true-parallel eight-guest classroom K Dollar mint / guest/spend / redeem leftover 8 / 8 local and 8 / 8 public Origin (4 × 20 tKAS water + 4 × 200 tKAS coffee, peg true, wall 13.860 s / 14.180 s). Origin pin `client.mjs?v=213`. sixpack `8d8e6b6`. Not Kaspa Dollar. Hour 17 attempt 63 restored the same 2.1.0 node after Event 41 / 6008 (restore #5, listen <45 s, synced, 8 peers) and measured classroom K Dollar mint / guest/spend / redeem leftover 4 / 4 local and 4 / 4 public Origin (20 tKAS = 43 cents, water 10 cents, leftover 0, peg true, wall 12.015 s / 13.060 s). Origin pin `client.mjs?v=213`. sixpack `8d8e6b6`. Not Kaspa Dollar. Hour 17 attempt 62 ran keep-going Paper Hall 4 / 4, Mint K Dollar 4 / 4, and transfer/redeem 4 / 4 after Pages rebuilt to `client.mjs?v=212` (Paper Hall wall 5.512 s / 6.515 s; mint wall 3.178 s / 2.708 s; transfer/redeem wall 6.926 s / 7.267 s). Origin pin `client.mjs?v=212`. sixpack `7b2d207`. Hour 17 attempt 61 ran classroom Mint K Dollar 4 / 4 local and 4 / 4 public Origin (2 × 20 tKAS = 43 cents + 2 × 5 tKAS = 10 cents, peg true, wall 1.327 s / 1.290 s). Origin pin `client.mjs?v=212`. sixpack `7b2d207`. Not Kaspa Dollar. Hour 17 attempt 60 ran mixed-rail Paper.transfer then Paper.redeem 4 / 4 after restore #4 (~4.5 h live), filled 79 → 83 → 83 → 79, wall 7.155 s / 8.186 s. Origin pin `client.mjs?v=211`. Hour 17 attempt 59 ran Paper Hall mixed-rail 4 / 4 after restore #4 (~4.5 h live, 8057 / 0 votes), filled 79 → 83 → 79, wall 6.149 s / 5.986 s, convert 20 tKAS = 43 cents. Origin pin `client.mjs?v=211`. Hour 17 attempt 58 ran Paper Hall mixed-rail 4 / 4 after restore #4 while miners hashed (STATUS 538 / 0), filled 79 → 83 → 79, wall 5.675 s / 5.933 s. Origin pin `client.mjs?v=211`. Hour 17 attempt 57 ran mixed-rail Paper.transfer then Paper.redeem 4 / 4 after restore #4 while miners hashed (prune 334000), filled 79 → 83 → 83 → 79, wall 6.419 s / 6.321 s. Origin pin `client.mjs?v=211`. Hour 17 attempt 56 ran Paper Hall mixed-rail 4 / 4 after restore #4 while miners hashed (prune 250000 → 306000), filled 79 → 83 → 79, wall 5.270 s / 6.220 s. Origin pin `client.mjs?v=211`. Hour 17 attempt 55 ran mixed-rail Paper.transfer then Paper.redeem 4 / 4 after restore #4, filled 79 → 83 → 83 → 79, wall 5.575 s / 6.146 s. Origin pin `client.mjs?v=211`. Hour 17 attempt 54 ran Paper Hall mixed-rail 4 / 4 after restore #4 while miners hashed, filled 79 → 83 → 79, wall 5.787 s / 5.634 s. Origin pin `client.mjs?v=211`. Hour 17 attempt 53 recorded a fourth APPCRASH during pruning, till transfer/redeem 4 / 4 while kaspad was down (wall 5.188 s), restore #4, and public Origin 4 / 4 (filled 79 → 83 → 83 → 79, wall 6.691 s). Origin pin `client.mjs?v=211`. Hour 17 attempt 52 ran Paper Hall mixed-rail 4 / 4 after restore #3 while miners hashed and pruning continued (traversed 199000 → 215000), filled 79 → 83 → 79, wall 6.311 s / 5.661 s. Origin pin `client.mjs?v=211`. Hour 17 attempt 51 ran mixed-rail Paper.transfer then Paper.redeem 4 / 4 after restore #3, filled 79 → 83 → 83 → 79, wall 6.947 s / 6.827 s. Origin pin `client.mjs?v=211`. Hour 17 attempt 50 restored the same 2.1.0 node after a third APPCRASH (listen ~20 s, no utxoindex rebuild) and ran Paper Hall 4 / 4 while miners hashed, filled 79 → 83 → 79, wall 6.875 s / 5.757 s. Origin pin `client.mjs?v=211`. Hour 17 attempt 49 ran a true-parallel eight-guest mixed-rail 8 / 8 local (filled 79 → 87 → 87 → 79, wall 11.899 s); the public Origin wave was 6 / 8 because a third APPCRASH `0xc0000005` during pruning killed kaspad mid-pass. Origin pin `client.mjs?v=211`. Hour 17 attempt 48 ran mixed-rail Paper.transfer then Paper.redeem 4 / 4 after restore #2, filled 79 → 83 → 83 → 79, wall 6.781 s / 6.373 s. Origin pin `client.mjs?v=211`. Hour 17 attempt 47 restored the same 2.1.0 node after a second APPCRASH `0xc0000005` during pruning (utxoindex resync ~26 min), waited for the prune log to quiet, and ran Paper Hall 4 / 4 while miners hashed, filled 79 → 83 → 79, wall 6.999 s / 6.342 s. Origin pin `client.mjs?v=211`. Hour 17 attempt 46 ran mixed-rail Paper.transfer then Paper.redeem 4 / 4 after the kaspad restore, filled 79 → 83 → 83 → 79, wall 6.180 s / 5.832 s; the supervisor refilled a dropped KVOT slot. Origin pin `client.mjs?v=211`. Hour 17 attempt 45 restored the TN10 kaspad after APPCRASH `0xc0000005` during pruning (same 2.1.0 appdir, synced, 45 vote blocks in 30 s, 0 rejects) and ran Paper Hall 4 / 4 while they hashed, filled 79 → 83 → 79, wall 6.363 s / 5.673 s. Origin pin `client.mjs?v=211`. Hour 17 attempt 44 ran a true-parallel eight-guest mixed-rail of TESLA / SPACEX K Dollar plus NVIDIA tKAS 8 / 8 while miners hashed, filled 79 → 87 → 87 → 79, wall 10.690 s / 11.112 s. Origin pin `client.mjs?v=211`. Hour 17 attempt 43 ran mixed-rail Paper.transfer then Paper.redeem 4 / 4 on TESLA / SPACEX K Dollar plus NVIDIA tKAS while miners hashed, filled 79 → 83 → 83 → 79, wall 5.978 s / 6.122 s. Origin pin `client.mjs?v=211`. Hour 17 attempt 42 recorded silent WASM vote-miner deaths (0 rejects, no STOP_REASON), a supervisor that auto-restarted three slots, and Paper Hall 4 / 4 while they hashed, filled 79 → 83 → 79, wall 4.930 s / 5.322 s. Origin pin `client.mjs?v=211`. Hour 17 attempt 41 started four KVOT node-pool miners against the existing TN10 kaspad (48 accepted vote blocks in 45 s, 0 rejects) and ran Paper Hall 4 / 4 while they hashed, filled 79 → 83 → 79, wall 6.113 s. Origin pin `client.mjs?v=211`. Hour 17 attempt 40 added the Shorless pay path (kaspatest: URI or pasted 64-hex txid, seed phrase refused). Origin pin `client.mjs?v=211`. Hour 17 attempt 39 ran a true-parallel four-guest mixed-rail of TESLA and SPACEX on K Dollar plus NVIDIA on tKAS 4 / 4 local and public Origin, filled 79 → 83 → 79, wall 4.213 s / 4.193 s. Origin pin `client.mjs?v=210`. Hour 17 attempt 38 renamed classroom papers TESLA / SPACEX / NVIDIA, named the invoice rail K Dollar, hid OLAF and KUSDT from the picker, and kept the Shorless wallet copy seedless. Live TESLA kdollar convert/open/fill/sell and NVIDIA tKAS then sell kdollar, filled 79 → 79, wall 3.532 s / 2.880 s. Origin pin `client.mjs?v=210`. Hour 17 attempt 37 ran a true-parallel four-guest mixed-rail Paper.sell (2 HASH poc + 2 POW kusdt) 4 / 4 local and public Origin, filled 78 → 82 → 78, wall 4.360 s / 4.823 s. PaperHall recompile 26 ms SAME id. Origin pin `client.mjs?v=209`. Hour 17 attempt 36 sold an unfilled escrow HTTP 400, serialized two concurrent sells of one SHARE (1 HTTP 200 + 1 HTTP 400), next-owner sell HTTP 200 after transfer, and KUSDT POW sell HTTP 200 cents 15. Origin pin `client.mjs?v=209`. Hour 17 attempt 35 sold a live HASH share till-only (tKAS sell HTTP 400, poc sell HTTP 200 cents 25 poc 43, leftover HTTP 400, filled 78 → 79 → 78). Origin pin `client.mjs?v=209`. Hour 17 attempt 34 ran a true-parallel eight-guest mixed-rail including native tKAS BPS 8 / 8 local and public Origin (filled 78 → 86 → 86 → 78, wall 11.744 s / 12.899 s). Origin pin `client.mjs?v=209`. Hour 17 attempt 33 serialized concurrent cancel of one escrow. Origin pin `client.mjs?v=209`. Hour 17 attempt 32 serialized concurrent fill and concurrent redeem of one paper and kept the 25 percent quote cap. Origin pin `client.mjs?v=209`. Hour 17 attempt 31 cancelled live SHARE HTTP 400 and serialized two concurrent transfers of one share (1 HTTP 200 + 1 HTTP 400). Origin pin `client.mjs?v=209`. Hour 17 attempt 30 ran eight-guest mixed-rail including native tKAS BPS 8 / 8 local and public Origin (filled 78 → 86 → 86 → 78, wall 14.925 s / 16.724 s). Origin pin `client.mjs?v=209`. Hour 17 attempt 29 recompiled PaperHall to the same id (47 ms), ran live-state transfer refusals (escrow HTTP 400, self-transfer HTTP 400, `to` mismatch HTTP 400, old-owner redeem HTTP 400), and ran eight-guest mixed-rail transfer then redeem 8 / 8 (filled 78 → 86 → 86 → 78, wall 15.605 s). Origin pin `client.mjs?v=209`. Hour 17 attempt 28 wired Paper.transfer and Paper.redeem owner checkSig on the till (unsigned HASH transfer HTTP 200 then next-owner redeem live 0, foreign key HTTP 400, mixed-rail 4 / 4 filled 78 → 82 → 82 → 78, wall 8.716 s). Origin pin `client.mjs?v=209`. Hour 17 attempt 27 wired Paper.cancel owner checkSig on the till (unsigned HASH cancel HTTP 200 live 0, foreign key HTTP 400 before the escrow is dropped). Origin pin `client.mjs?v=209`. Hour 17 attempt 26 wired Paper.fill owner checkSig on the till (unsigned HASH fill HTTP 200 live 2, foreign key HTTP 400 before SHARE, mixed-rail 4 / 4 fills, filled 78 → 82 → 78). Origin pin `client.mjs?v=209`. Hour 17 attempt 25 ran mixed-rail Floor.open with the desk oracle (4 / 4 peg opens + tKAS BPS open, filled 78 → 78). Origin pin `client.mjs?v=209`. Hour 17 attempt 24 wired Floor.open checkSig on the till (unsigned HASH open HTTP 200, foreign key HTTP 400 before the purse is spent, public Origin CORS 204). Origin pin `client.mjs?v=209`. Hour 17 attempt 23 wired Floor.quote checkSig on the till (unsigned 25→31 HTTP 200, foreign key HTTP 400, cap 31→40 HTTP 400). Origin pin `client.mjs?v=209`. Hour 17 attempt 22 recompiled PaperHall to the same artifact id, ran public Origin live-state refusals, and ran eight-guest mixed-rail Paper.transfer then Paper.redeem (24 / 24). Origin pin `client.mjs?v=209`. Hour 17 attempt 21 ran paper.ag live-state refusals after fill and transfer. Origin pin `client.mjs?v=209`. Hour 17 attempt 20 compiled Sutton ots.ag as an empty ArgentApp and ran mixed-rail Paper.transfer then Paper.redeem (12 / 12; filled 78 → 82 → 82 → 78 on each rail). Origin pin `client.mjs?v=209`. Hour 17 attempt 19 ran four-guest parallel Paper.transfer then Paper.redeem after the till became the next owner (filled 78 → 82 → 82 → 78; public Origin DAG path 2.470 s). Origin pin `client.mjs?v=209`. Hour 17 attempt 18 compiled Sutton LamportVault and ran four-guest parallel Paper.transfer then Paper.sell after the till became the next owner (filled 78 → 82 → 82 → 78; public Origin DAG path 3.120 s). Origin pin `client.mjs?v=209`. Hour 17 attempt 17 compiled Sutton ChainVault and DepositInbox and ran four-guest Paper.transfer then Paper.redeem (12 / 12; public Origin path 1.401 s). Origin pin `client.mjs?v=209`. Hour 17 attempt 16 ran public Origin Paper.redeem after the till host recycled (HASH TOTAL 1.177 s). Origin pin `client.mjs?v=209`. Hour 17 attempt 15 ran mixed-rail Paper.redeem (4 guests, 8 / 8 of 50 tKAS at 109 cents, 12 / 12 cycles, wall 10.131 s). Origin pin `client.mjs?v=208`. Hour 17 attempt 14 ran live Paper.redeem (tKAS HASH poc 0 same; peg HASH poc 18 same; KUSDT POW kusdt 28 same; BPS 4 / 4; public Origin 4.065 s). Origin pin `client.mjs?v=208`. Hour 17 attempt 13 ran live Floor.open on native tKAS (HASH 25 cents peg false; BPS 4 / 4; public Origin 2.558 s; cancel poc 0). Origin pin `client.mjs?v=207`. Hour 17 attempt 12 ran live Floor.open / Paper.cancel / Paper.fill on peg-backed guests (HASH 25 cents peg true; TOC 80 cents 4 / 4; public Origin 3.160 s). Origin pin `client.mjs?v=206`. Hour 17 attempt 11 ran the public Origin convert, BPS fill, HASH transfer, and quote cap, then a local 8 / 8 of 20 tKAS POW+DAG fills. Hour 17 attempt 10 ran live `Floor.quote` and `Paper.transfer` (25→31 accepts, 31→40 refuses, four HASH transfers in 0.478 s, HASH supply 6, 32→26→25 restores). Hour 17 attempt 8 compiled `TokenMintController`, `ToyChess`, `RouteStateBodies`, and `RouteStateBodyChoice` on Sutton's pin. Hour 17 attempt 7 compiled `OpenCore`, `OpenAgent`, and `Spawns` and filled 8 / 8 peg papers (DAG kusdt + TOC poc) from 80 tKAS converts at 173 cents (wall 6.660 s); DAG sells 4 / 4 credited the till (`peg` false). Hour 17 attempt 6 compiled `Stones` and `TokenAsset` and filled 8 / 8 peg papers from 50 tKAS converts at 108 cents, including a public till BPS fill. Hour 17 attempt 5 compiled `Tickets` on Sutton's pin and filled 20 / 20 peg papers from 100 tKAS converts at 216 cents (wall 16.949 s); HASH sells 4 / 4 credited the till (`peg` false). Hour 17 attempt 4 compiled `PaperHall` on Sutton's pin and filled 20 / 20 practice papers in 3.503 s, then 4 / 4 peg paper fills from 20 tKAS converts at 43 cents. Hour 17 attempt 3 ran a second local SquarePeg wave of twenty-four converts in 10.653 s, 24 / 24, and repeated the public click on https://sixpack.wtf/1984.html. Hour 17 attempt 2 opened the public pre-funded click and converted 1 tKAS onto poc and 1 tKAS onto kusdt, both peg true at 2 cents. Hour 17 attempt 1 compiled the receive-vault at `d04d0fd` and ran twenty-four SquarePeg guest converts on the 1984 till. 26 × 38,120 = 991,120. Inbox 200 − 10 + 5 = 195. 24 / 24 peg receipts at 2 cents. The vault is not that peg. Paper Hall is a separate Argent building. Hour 16 attempt 2 bound both outputs under one genesis covenant. Chain block `b48ccb06ca7697b379c7eadebb329d5ef5ee2e692c679bb6bbb0d980f6a4d537` stores storage mass 100,168. Hour 16 attempt 1 submitted that covenant at version 1. Chain block `19d91e667706a0afc1a82b3c53ac05db410c0ccc482363985ad19f52a8fc52bd` stores storage mass 200,000. Hour 15 attempt 5 put a genesis covenant on a version 0 payment. The node rejected it before storage mass. Hour 15 attempt 4 paid 1,000 and 1,000,000 sompi to one ordinary script. The node rejected storage mass 1,001,000,000. The published sibling mass 3,999,404 was not replaced. Hour 15 attempt 3 committed storage mass 1. The chain block stores 10,000. Hour 15 attempt 2 found the accepted payment in chain block `5eb7f935c417ec4c265456e52454a333b65069263ab164afc0b22bddd1b16b46` at DAA 650,090,589. The block stores storage mass 500,000. Hour 15 attempt 1 signed a zero output and five storage shapes from the desk wallet. The node rejected the zero output. It rejected storage mass 500,001 with `max allowed size of 500000`. The submit at SDK storage mass 500,000 returned ok, and the wallet balance fell by 21,999,998 sompi.

| Pass | Question | Page |
| --- | --- | --- |
| 17 attempt 69 | After 17/68, did Sutton talk about a DEX (GitHub, X, master file, Telegram Core R&D), and is a classroom DexCore/DexPair analog live on the Shorless DEX at scale? | [17/69](2026-12-15/17/69.md) |
| 17 attempt 68 | After 17/67, does every Shorless DEX swap show exact YOU PAY and YOU RECEIVE (want 5.00 K Dollar), and is classroom euro 1:1 with K Dollar near instant at scale? | [17/68](2026-12-15/17/68.md) |
| 17 attempt 67 | After 17/66, can the square store tKAS and classroom K Dollar in one incremental pool beside the Shorless vault, so a guest can put, buy either side, transfer shares, and take them back? | [17/67](2026-12-15/17/67.md) |
| 17 attempt 66 | After 17/65, does a funded-tab bank swap that painted Done, left the yellow spinner turning, and reported gather 0 now lock locally and from public Origin? | [17/66](2026-12-15/17/66.md) |
| 17 attempt 65 | After 17/64, does the bank hall show one K Dollar clerk, and does a 0.1 tKAS swap that failed under the 0.01 mint floor now lock 0.01 locally and from public Origin? | [17/65](2026-12-15/17/65.md) |
| 17 attempt 64 | After 17/63, does a true-parallel eight-guest classroom K Dollar mint / spend / redeem leftover still 8 / 8 locally and from public Origin while restore #5 hashes? | [17/64](2026-12-15/17/64.md) |
| 17 attempt 63 | After Event 41, does restore #5 come back synced, and does classroom K Dollar mint / spend / redeem leftover still 4 / 4 locally and from public Origin while the miners hash? | [17/63](2026-12-15/17/63.md) |
| 17 attempt 62 | After 17/61 and Pages v=212, do keep-going Paper Hall, Mint K Dollar, and transfer/redeem still 4 / 4 locally and from public Origin while restore #4 hashes? | [17/62](2026-12-15/17/62.md) |
| 17 attempt 61 | After KVOT mining, are we ready to implement Kaspa Dollar on 1984, and does classroom Mint K Dollar lock already-held tKAS 4 / 4 locally and from public Origin? | [17/61](2026-12-15/17/61.md) |
| 17 attempt 60 | After restore #4 has been live for hours, does mixed-rail Paper.transfer then Paper.redeem still 4 / 4 on TESLA / SPACEX K Dollar plus NVIDIA tKAS while the miners hash? | [17/60](2026-12-15/17/60.md) |
| 17 attempt 59 | After restore #4 has been live for hours, does Paper Hall mixed-rail still 4 / 4 on TESLA / SPACEX K Dollar plus NVIDIA tKAS while the miners hash? | [17/59](2026-12-15/17/59.md) |
| 17 attempt 58 | After restore #4, does Paper Hall mixed-rail still 4 / 4 on TESLA / SPACEX K Dollar plus NVIDIA tKAS while the miners hash past prune 334000? | [17/58](2026-12-15/17/58.md) |
| 17 attempt 57 | After restore #4, does mixed-rail Paper.transfer then Paper.redeem still 4 / 4 on TESLA / SPACEX K Dollar plus NVIDIA tKAS while the miners hash past the prune window that killed restore #3? | [17/57](2026-12-15/17/57.md) |
| 17 attempt 56 | After restore #4, does Paper Hall mixed-rail still 4 / 4 on TESLA / SPACEX K Dollar plus NVIDIA tKAS while the miners hash, and does kaspad stay live past the prune window that killed restore #3? | [17/56](2026-12-15/17/56.md) |
| 17 attempt 55 | After restore #4, does mixed-rail Paper.transfer then Paper.redeem still 4 / 4 on TESLA / SPACEX K Dollar plus NVIDIA tKAS while the miners hash? | [17/55](2026-12-15/17/55.md) |
| 17 attempt 54 | After restore #4, does Paper Hall mixed-rail still 4 / 4 on TESLA / SPACEX K Dollar plus NVIDIA tKAS while the miners hash? | [17/54](2026-12-15/17/54.md) |
| 17 attempt 53 | After a fourth APPCRASH during pruning, does the till still complete mixed-rail Paper.transfer then Paper.redeem, and does restore #4 still 4 / 4 on the public Origin while the miners hash? | [17/53](2026-12-15/17/53.md) |
| 17 attempt 52 | After restore #3, does Paper Hall mixed-rail still 4 / 4 on TESLA / SPACEX K Dollar plus NVIDIA tKAS while the miners hash and pruning continues? | [17/52](2026-12-15/17/52.md) |
| 17 attempt 51 | After restore #3, does mixed-rail Paper.transfer then Paper.redeem still 4 / 4 on TESLA / SPACEX K Dollar plus NVIDIA tKAS while the miners hash? | [17/51](2026-12-15/17/51.md) |
| 17 attempt 50 | After the third APPCRASH, does restore #3 of the same 2.1.0 appdir come back synced without a utxoindex rebuild, and does Paper Hall mixed-rail still 4 / 4 while the miners hash? | [17/50](2026-12-15/17/50.md) |
| 17 attempt 49 | After restore #2, does a true-parallel eight-guest mixed-rail of TESLA / SPACEX K Dollar plus NVIDIA tKAS still 8 / 8 while the miners hash, and does the node stay up? | [17/49](2026-12-15/17/49.md) |
| 17 attempt 48 | After restore #2, does mixed-rail Paper.transfer then Paper.redeem still 4 / 4 on TESLA / SPACEX K Dollar plus NVIDIA tKAS while the miners hash? | [17/48](2026-12-15/17/48.md) |
| 17 attempt 47 | After a second TN10 kaspad APPCRASH during pruning, does the same 2.1.0 node come back on the existing appdir after a utxoindex resync, and does Paper Hall mixed-rail still 4 / 4 while the miners hash? | [17/47](2026-12-15/17/47.md) |
| 17 attempt 46 | After the kaspad restore, does mixed-rail Paper.transfer then Paper.redeem still 4 / 4 on TESLA / SPACEX K Dollar plus NVIDIA tKAS, and does the supervisor refill a dropped vote-miner slot? | [17/46](2026-12-15/17/46.md) |
| 17 attempt 45 | After the TN10 kaspad APPCRASH during pruning, does the same 2.1.0 node come back synced on the existing appdir, and does Paper Hall mixed-rail still 4 / 4 while the miners hash? | [17/45](2026-12-15/17/45.md) |
| 17 attempt 44 | Does a true-parallel eight-guest mixed-rail of TESLA / SPACEX K Dollar plus NVIDIA tKAS still convert / open / fill / transfer / redeem 8 / 8 while the miners hash? | [17/44](2026-12-15/17/44.md) |
| 17 attempt 43 | After the supervisor restored the node-pool, does mixed-rail Paper.transfer then Paper.redeem still 4 / 4 on TESLA / SPACEX K Dollar plus NVIDIA tKAS while the miners hash? | [17/43](2026-12-15/17/43.md) |
| 17 attempt 42 | After silent WASM vote-miner deaths, does a supervisor keep the node-pool at four, and does Paper Hall mixed-rail still convert / open / fill / sell 4 / 4 while they hash? | [17/42](2026-12-15/17/42.md) |
| 17 attempt 41 | Are the desk miners and the node-pool vote miners necessary for K Dollar / Paper Hall, and do they hash against the existing TN10 node without a second kaspad? | [17/41](2026-12-15/17/41.md) |
| 17 attempt 40 | Does the 1984 guest wallet follow Shorless pay path (kaspatest: URI or a pasted 64-hex txid) and refuse a seed phrase? | [17/40](2026-12-15/17/40.md) |
| 17 attempt 39 | Does a true-parallel four-guest mixed-rail of TESLA and SPACEX on K Dollar plus NVIDIA on tKAS still convert, open, fill, and sell 4 / 4? | [17/39](2026-12-15/17/39.md) |
| 17 attempt 38 | Do classroom papers TESLA, SPACEX, and NVIDIA buy, hold, and sell on tKAS and K Dollar, with OLAF and KUSDT off the picker, and does the Shorless wallet copy stay seedless? | [17/38](2026-12-15/17/38.md) |
| 17 attempt 37 | Does a true-parallel four-guest mixed-rail Paper.sell of HASH poc and POW kusdt credit the till 4 / 4, and does PaperHall recompile to the same id? | [17/37](2026-12-15/17/37.md) |
| 17 attempt 36 | After till-only Paper.sell, does escrow sell refuse, does one till serialize two concurrent sells, and does the next owner sell after transfer? | [17/36](2026-12-15/17/36.md) |
| 17 attempt 35 | Does till-only Paper.sell of a live SHARE credit POCencept, refuse tKAS as a sell rail, and refuse a leftover? | [17/35](2026-12-15/17/35.md) |
| 17 attempt 34 | Does a true-parallel Promise.all eight-guest mixed-rail including native tKAS BPS still 8 / 8? | [17/34](2026-12-15/17/34.md) |
| 17 attempt 33 | Does one till serialize two concurrent cancels of the same escrow so only one drop happens? | [17/33](2026-12-15/17/33.md) |
| 17 attempt 32 | Does one till serialize two concurrent fills of one escrow and two concurrent redeems of that share, and does the 25 percent quote cap still hold? | [17/32](2026-12-15/17/32.md) |
| 17 attempt 31 | After cancel checkSig, does SHARE cancel refuse, and does one till serialize two concurrent transfers of the same share? | [17/31](2026-12-15/17/31.md) |
| 17 attempt 30 | Does an eight-guest mixed-rail cycle that includes native tKAS BPS still auto-sign checkSig locally and from public Origin? | [17/30](2026-12-15/17/30.md) |
| 17 attempt 29 | After transfer/redeem checkSig, do live-state refusals hold, is the next address bound, and does PaperHall recompile to the same id? | [17/29](2026-12-15/17/29.md) |
| 17 attempt 28 | Does live Paper.transfer check an owner key before the share becomes the next owner, and does Paper.redeem check that key before the share burns? | [17/28](2026-12-15/17/28.md) |
| 17 attempt 27 | Does live Paper.cancel check an owner key (blake2b(pk) + checkSig analogue) before the escrow is dropped? | [17/27](2026-12-15/17/27.md) |
| 17 attempt 26 | Does live Paper.fill check an owner key (blake2b(pk) + checkSig analogue) before the escrow becomes a share? | [17/26](2026-12-15/17/26.md) |
| 17 attempt 25 | After Floor.open checks the desk oracle, do mixed-rail peg opens and a native tKAS open still auto-sign? | [17/25](2026-12-15/17/25.md) |
| 17 attempt 24 | Does live Floor.open check a desk oracle (blake2b(pk) + checkSig analogue) before the purse is spent? | [17/24](2026-12-15/17/24.md) |
| 17 attempt 23 | Does live Floor.quote check a desk oracle (blake2b(pk) + checkSig analogue) while the 25 percent cap still holds? | [17/23](2026-12-15/17/23.md) |
| 17 attempt 22 | Do public Origin paper.ag refusals hold, does PaperHall recompile to the same id, and does eight-guest mixed-rail transfer then redeem keep filled 78 → 86 → 86 → 78? | [17/22](2026-12-15/17/22.md) |
| 17 attempt 21 | After Paper.fill, do the till's refusals match paper.ag live == ESCROW versus live == SHARE? | [17/21](2026-12-15/17/21.md) |
| 17 attempt 20 | Does Sutton ots.ag compile as a vault app, and does mixed-rail Paper.transfer then Paper.redeem hold on three rails (12 / 12)? | [17/20](2026-12-15/17/20.md) |
| 17 attempt 19 | After Paper.transfer becomes the next owner, does a later Paper.redeem burn that share (filled 78 → 82 → 82 → 78)? | [17/19](2026-12-15/17/19.md) |
| 17 attempt 18 | Does Sutton LamportVault compile, and does till Paper.transfer become the next owner so a later Paper.sell burns that share (filled 78 → 82 → 82 → 78)? | [17/18](2026-12-15/17/18.md) |
| 17 attempt 17 | Do Sutton ChainVault and DepositInbox compile, and does Paper.transfer then Paper.redeem hold on three rails (12 / 12)? | [17/17](2026-12-15/17/17.md) |
| 17 attempt 16 | After the till host recycled, does public Origin still Paper.redeem HASH on tKAS? | [17/16](2026-12-15/17/16.md) |
| 17 attempt 15 | Do four guests redeem on tKAS, POCencept, and KUSDT with purses unchanged (12 / 12)? | [17/15](2026-12-15/17/15.md) |
| 17 attempt 14 | Does Argent Paper.redeem burn a live share (emits none) and leave POCencept / KUSDT / tKAS put? | [17/14](2026-12-15/17/14.md) |
| 17 attempt 13 | Does Argent Floor.open take native tKAS, and does Paper.cancel of that escrow leave the coin (emits none)? | [17/13](2026-12-15/17/13.md) |
| 17 attempt 12 | Does Argent Floor.open hold a peg-backed SquarePeg escrow, does Paper.cancel refund it, and does Paper.fill write the live share? | [17/12](2026-12-15/17/12.md) |
| 17 attempt 11 | After the public till host restarted, does Origin https://sixpack.wtf still convert, fill, transfer, and quote, and does a four-guest local wave stay peg true? | [17/11](2026-12-15/17/11.md) |
| 17 attempt 10 | Do live Floor.quote and Paper.transfer match the 25 percent cap and move shares without changing supply? | [17/10](2026-12-15/17/10.md) |
| 17 attempt 9 | Do eight parallel 40 tKAS converts and eight parallel POW+BPS fills stay peg true? | [17/9](2026-12-15/17/9.md) |
| 17 attempt 8 | On the same Sutton pin, do the remaining Argent examples compile (minter, toy_chess, route_state_bodies, route_state_body_choice)? | [17/8](2026-12-15/17/8.md) |
| 17 attempt 7 | On the same Sutton pin, do open_icc and spawns.ag compile, and do 80 tKAS converts fill DAG and TOC from peg-backed poc and kusdt? | [17/7](2026-12-15/17/7.md) |
| 17 attempt 6 | On the same Sutton pin, do stones and token_asset.ag compile, and do 50 tKAS converts fill Paper Hall, including a public till Paper buy? | [17/6](2026-12-15/17/6.md) |
| 17 attempt 5 | On the same Sutton pin, does tickets.ag compile, and do 100 tKAS converts fill all five papers from peg-backed poc and kusdt? | [17/5](2026-12-15/17/5.md) |
| 17 attempt 4 | Does an Argent Paper Hall compile on Sutton's pin and fill from tKAS, poc, and kusdt without welding the receive-vault into the KCC-20 tags? | [17/4](2026-12-15/17/4.md) |
| 17 attempt 3 | Does a second local SquarePeg wave, run beside a second public click, still credit poc and kusdt at the same quote? | [17/3](2026-12-15/17/3.md) |
| 17 attempt 2 | Does the public pre-funded click on sixpack.wtf/1984.html reach the till and convert? | [17/2](2026-12-15/17/2.md) |
| 17 attempt 1 | Does a locked compile of the receive-vault, plus twenty-four SquarePeg guest converts, show that Argent OTS replaces the square peg? | [17/1](2026-12-15/17/1.md) |
| 16 attempt 2 | If both outputs carry the same genesis covenant, does the chain store the sum of the two plurality-2 terms? | [16/2](2026-12-15/16/2.md) |
| 16 attempt 1 | At version 1, does this node store the plurality-2 storage mass for one genesis covenant output? | [16/1](2026-12-15/16/1.md) |
| 15 attempt 5 | If one output carries a genesis covenant, does this node price that output at plurality 2? | [15/5](2026-12-15/15/5.md) |
| 15 attempt 4 | When two outputs share one ordinary script, does this node price them by the harmonic of the values? | [15/4](2026-12-15/15/4.md) |
| 15 attempt 3 | If the client commits storage mass 1, does the chain store that 1 or the calculated mass? | [15/3](2026-12-15/15/3.md) |
| 15 attempt 2 | Did the accepted payment land in a chain block, and which storage mass did that block store? | [15/2](2026-12-15/15/2.md) |
| 15 attempt 1 | Does the running node reject a signed zero output, and which storage masses does it reject? | [15/1](2026-12-15/15/1.md) |

## 11 December

The findings map is [FINDINGS.md](../FINDINGS.md). Hour 19 attempt 2 gave the synced node a zero output and an output of 1,000,000 sompi. The zero pay-to-script-hash was rejected with `transaction output 0 has zero value`. The 1,000,000 sompi output on a fake outpoint was rejected as an orphan. No wallet coin was spent. Hour 19 attempt 1 called the isolation check, the sum compare, and the mempool storage check at `01b532e8`. A zero output is `TxOutZero(0)`. Equal totals pass. The published storage masses above 500,000 reject. Nothing was broadcast. Hour 18 attempt 1 compiled one iteration of each `recover_key` loop. The Vault script is 1,352 bytes and 36 `OpBlake3`. The checked-in script stays 7,073 bytes and 966 `OpBlake3`. Nothing was broadcast.

| Pass | Question | Page |
| --- | --- | --- |
| 19 attempt 2 | What does the synced node say for a zero output and for an output of 1,000,000 sompi? | [19/2](2026-12-11/19/2.md) |
| 19 attempt 1 | Does isolation reject a zero output, does the sum compare accept equal totals, and does the mempool storage check reject the published sibling masses? | [19/1](2026-12-11/19/1.md) |
| 18 attempt 1 | Does one iteration of each `recover_key` loop compile, and how many `OpBlake3` does that Vault script contain? | [18/1](2026-12-11/18/1.md) |

## 9 December

The findings map is [FINDINGS.md](../FINDINGS.md). Hours 00 and 01 probed covenant ids and credits in the virtual machine. A one-output `OpTrue` covenant takes a credit with an empty signature script. `verify_vault_genesis` on that signature-free install returns `covenant ID does not commit to this singleton genesis`. Hour 08 ran `shrincs_verify` and `OpCheckSigPq`. Hour 09 fed the open-lineage example to Argent `427df7f`, which rejected it, and ran the ZK checks. Hours 10 through 12 timed the vault script and `OpBlake2b` / `OpBlake3`. One `OpBlake2b` of 135 zero bytes printed a middle of 500 ns. One of 7,073 bytes printed 4,900 ns. One of 2,048 bytes printed 1,700 ns. Nothing was broadcast. The factor of about 16 stays his sentence.

### 9 December, hour 12

| Pass | Question | Page |
| --- | --- | --- |
| 12 attempt 4 | Where does one `OpBlake2b` of 2,048 bytes sit between the 500 ns middle and the 4,900 ns middle? | [12/4](2026-12-09/12/4.md) |
| 12 attempt 3 | At 7,073 bytes, does the `OpBlake3` middle stay under the `OpBlake2b` middle? | [12/3](2026-12-09/12/3.md) |
| 12 attempt 2 | At 135 bytes, does `OpBlake3` print the same middle as `OpBlake2b`? | [12/2](2026-12-09/12/2.md) |
| 12 attempt 1 | Does the middle move when the `OpBlake2b` input grows from 135 bytes to 7,073 bytes? | [12/1](2026-12-09/12/1.md) |

### 9 December, hour 11

| Pass | Question | Page |
| --- | --- | --- |
| 11 attempt 17 | What does one `OpBlake2b` of 135 bytes print on this clock, and does the meter stay 302? | [11/17](2026-12-09/11/17.md) |
| 11 attempt 16 | Is the 135-byte Receipt script the prefix, the state span, and the suffix? | [11/16](2026-12-09/11/16.md) |
| 11 attempt 15 | Are index 6 and index 7 the Receipt template prefix and suffix? | [11/15](2026-12-09/11/15.md) |
| 11 attempt 14 | Do the direct and receipt signature scripts share one opcode-size list? | [11/14](2026-12-09/11/14.md) |
| 11 attempt 13 | When accepts and link-fails alternate across the two modes, do the receipt middle gaps stay above the direct middle gaps? | [11/13](2026-12-09/11/13.md) |
| 11 attempt 12 | When the two accepts alternate, does each receipt middle stay above the direct middle beside it? | [11/12](2026-12-09/11/12.md) |
| 11 attempt 11 | When the receipt walk is clocked first, do the receipt middle gaps still stay above the direct middle gaps? | [11/11](2026-12-09/11/11.md) |
| 11 attempt 10 | In one process, do the receipt middle gaps stay above the direct middle gaps? | [11/10](2026-12-09/11/10.md) |
| 11 attempt 9 | In one run, does the accepting receipt vault stay slower than one link-fail, and does that gap sit with the direct gap? | [11/9](2026-12-09/11/9.md) |
| 11 attempt 8 | In one run, does the accepting direct vault stay slower than one link-fail from that band? | [11/8](2026-12-09/11/8.md) |
| 11 attempt 7 | Does the receipt-mode script clock separate the unit low of that band from the unit high? | [11/7](2026-12-09/11/7.md) |
| 11 attempt 6 | Does the vault-script clock separate the unit low of that band from the unit high? | [11/6](2026-12-09/11/6.md) |
| 11 attempt 5 | Do the native `verify_v2` middles follow the script-unit band of these 26 signatures? | [11/5](2026-12-09/11/5.md) |
| 11 attempt 4 | How wide is the script-unit band when 26 other keys fail one vault input? | [11/4](2026-12-09/11/4.md) |
| 11 attempt 3 | Does a second key's valid signature fail the vault input at one script-unit count? | [11/3](2026-12-09/11/3.md) |
| 11 attempt 2 | What does the part of `verify_v2` outside the 480 chain hashes cost on its own? | [11/2](2026-12-09/11/2.md) |
| 11 attempt 1 | Does a stand-in of `verify_v2` print the same middle as the function? | [11/1](2026-12-09/11/1.md) |

### 9 December, hour 10

| Pass | Question | Page |
| --- | --- | --- |
| 10 attempt 23 | Does a stand-in of `public_key` print the same middle as the function? | [10/23](2026-12-09/10/23.md) |
| 10 attempt 22 | What does a chain of 480 hashes cost, and what do 64 keyed starts plus that chain cost? | [10/22](2026-12-09/10/22.md) |
| 10 attempt 21 | What does the salt-trial body cost outside `sign_v2`, at 66 calls and at 92? | [10/21](2026-12-09/10/21.md) |
| 10 attempt 20 | Does the `sign_v2` clock follow the salt-search length? | [10/20](2026-12-09/10/20.md) |
| 10 attempt 19 | Do 26 receipt-mode vault executes cost more on the clock than 26 direct executes? | [10/19](2026-12-09/10/19.md) |
| 10 attempt 18 | Which release call keeps the minimum under the middle? | [10/18](2026-12-09/10/18.md) |
| 10 attempt 17 | What does a loop of 26 native releases print, and what does a loop of 100 print? | [10/17](2026-12-09/10/17.md) |
| 10 attempt 16 | Inside these 26 direct payments, does the middle follow the script units? | [10/16](2026-12-09/10/16.md) |
| 10 attempt 15 | What do 26 direct vault executes add up to on the clock? | [10/15](2026-12-09/10/15.md) |
| 10 attempt 14 | What does a loop of 26 `verify_v2` calls print, and what does a loop of 100 print? | [10/14](2026-12-09/10/14.md) |
| 10 attempt 13 | Does `verify` cost the same as `verify_v2`? | [10/13](2026-12-09/10/13.md) |
| 10 attempt 12 | What does one release cost when `public_key` and `sign_v2` share a timer? | [10/12](2026-12-09/10/12.md) |
| 10 attempt 11 | Do the receipt-mode refusals carry the same extra units as the accepting receipt? | [10/11](2026-12-09/10/11.md) |
| 10 attempt 10 | What does the direct vault script spend when the signature is refused? | [10/10](2026-12-09/10/10.md) |
| 10 attempt 9 | Where does `verify_v2` spend its time when the signature is refused? | [10/9](2026-12-09/10/9.md) |
| 10 attempt 8 | How long do `public_key` and `sign_v2` take beside `verify_v2`? | [10/8](2026-12-09/10/8.md) |
| 10 attempt 7 | How long does native `verify_v2` take on one accepted signature? | [10/7](2026-12-09/10/7.md) |
| 10 attempt 6 | What does one script cost when it runs 480 chain hashes and then joins the 64 outputs? | [10/6](2026-12-09/10/6.md) |
| 10 attempt 5 | What does it cost to join 64 chunks of 32 bytes with `OpCat`? | [10/5](2026-12-09/10/5.md) |
| 10 attempt 4 | What does one chain of 480 `OpBlake3` calls cost when each hash is the next input? | [10/4](2026-12-09/10/4.md) |
| 10 attempt 3 | What does one `OpBlake3` execute cost, and what does a chain of 15 cost? | [10/3](2026-12-09/10/3.md) |
| 10 attempt 2 | How long does the script engine take to run 480 `OpBlake3` calls, and what does that script use? | [10/2](2026-12-09/10/2.md) |
| 10 attempt 1 | How long does a batch of 480 library BLAKE3 calls take on this machine, next to the vault execute? | [10/1](2026-12-09/10/1.md) |

### 9 December, hour 9

| Pass | Question | Page |
| --- | --- | --- |
| 09 attempt 9 | Across 1,000 fresh executions of each accepted check, what range does the release engine print? | [09/9](2026-12-09/09/9.md) |
| 09 attempt 8 | On one release run of the checked-in pay test, how long did each accepted script check take? | [09/8](2026-12-09/09/8.md) |
| 09 attempt 7 | What do the three Groth16 steps cost at a few public-input counts? | [09/7](2026-12-09/09/7.md) |
| 09 attempt 6 | How do the stateful SHRINCS estimates move from depth 1 to depth 255? | [09/6](2026-12-09/09/6.md) |
| 09 attempt 5 | What does the succinct batch group print for 50 copies at 1, 2, 4, 8, and 16 threads? | [09/5](2026-12-09/09/5.md) |
| 09 attempt 4 | What does a release run of the ZK verification group print on this machine? | [09/4](2026-12-09/09/4.md) |
| 09 attempt 3 | What does one release run of the signature bench print on this machine? | [09/3](2026-12-09/09/3.md) |
| 09 attempt 2 | What does `OpZkPrecompile` use on `pq-checksig`, and which tags does the handler verify? | [09/2](2026-12-09/09/2.md) |
| 09 attempt 1 | Does Argent `427df7f` accept the open-lineage example, and what does a typed lowering of those checks use? | [09/1](2026-12-09/09/1.md) |

### 9 December, hour 8

| Pass | Question | Page |
| --- | --- | --- |
| 08 attempt 1 | Does `shrincs_verify` accept the branch fixture, and what does `OpCheckSigPq` use when the flag is on? | [08/1](2026-12-09/08/1.md) |

### 9 December, hour 1

| Pass | Question | Page |
| --- | --- | --- |
| 01 attempt 9 | If a direct pay also carries a one-byte output bound to the vault input under a fresh genesis id, do both inputs still accept? | [01/9](2026-12-09/01/9.md) |
| 01 attempt 8 | On that signature-free install, what does `verify_vault_genesis` return? | [01/8](2026-12-09/01/8.md) |
| 01 attempt 7 | Can that vault script be installed under the same `OpTrue` covenant when the transaction has no signature? | [01/7](2026-12-09/01/7.md) |
| 01 attempt 6 | Can an empty signature on a one-output `OpTrue` covenant install the vault script under that same id, and does a credit signed to that id pay the new coin? | [01/6](2026-12-09/01/6.md) |
| 01 attempt 5 | Can a one-output `OpTrue` covenant of its own take a credit, with an empty signature script on that input? | [01/5](2026-12-09/01/5.md) |
| 01 attempt 4 | Once a one-byte `OpTrue` output carries the receiver covenant id, can the credit witness pay it with an empty signature script? | [01/4](2026-12-09/01/4.md) |
| 01 attempt 3 | Can the ordinary key install the vault script under the same covenant id, and does one direct witness pay both that coin and the genesis vault? | [01/3](2026-12-09/01/3.md) |
| 01 attempt 2 | Can the ordinary key install a Receipt under the vault covenant id, and can that receipt be claimed without an owner witness? | [01/2](2026-12-09/01/2.md) |
| 01 attempt 1 | Can the same credit witness pay the ordinary coin that shares the receiver covenant id? | [01/1](2026-12-09/01/1.md) |

### 9 December, hour 0

| Pass | Question | Page |
| --- | --- | --- |
| 00 attempt 18 | Can the ordinary output in a vault genesis group authorize a new output under the same covenant id? | [00/18](2026-12-09/00/18.md) |
| 00 attempt 17 | Does one direct witness pay either of two genesis outputs that share a covenant id? | [00/17](2026-12-09/00/17.md) |
| 00 attempt 16 | If the sender continuation and the receiver continuation trade places, do both scripts still accept? | [00/16](2026-12-09/00/16.md) |
| 00 attempt 15 | If an unbound output sits between the continuation and the signed payee, does the vault still pay that payee? | [00/15](2026-12-09/00/15.md) |
| 00 attempt 14 | What used count sits under the allowance on the 1 sompi receiver? | [00/14](2026-12-09/00/14.md) |
| 00 attempt 13 | Does the receipt arm accept when its second output carries a new genesis id? | [00/13](2026-12-09/00/13.md) |
| 00 attempt 12 | When the sender's continuation carries a new genesis id, does the receiver script still accept? | [00/12](2026-12-09/00/12.md) |
| 00 attempt 11 | If the receiver's continuation carries a new genesis id, do the sender and the receiver still accept? | [00/11](2026-12-09/00/11.md) |
| 00 attempt 10 | Does the vault script accept a continuation of 0 sompi when the signed payment is the whole balance? | [00/10](2026-12-09/00/10.md) |
| 00 attempt 9 | What used count sits under the 189,999 and 19,999 figures on the 100,000,000 sompi credit? | [00/9](2026-12-09/00/9.md) |
| 00 attempt 8 | If the direct payee carries a genesis covenant id authorized by the vault input, does a sponsor who signs that binding make the vault accept? | [00/8](2026-12-09/00/8.md) |
| 00 attempt 7 | Does a receiver whose own minimum is 1 sompi accept a signed credit of 1 sompi? | [00/7](2026-12-09/00/7.md) |
| 00 attempt 6 | When the signed credit is 1 sompi, does the sender script accept and the receiver script stop? | [00/6](2026-12-09/00/6.md) |
| 00 attempt 5 | Does the continuation accept the receipt script under the same covenant binding? | [00/5](2026-12-09/00/5.md) |
| 00 attempt 4 | After the receiver rotates its guard, does the sender's original credit witness still pass? | [00/4](2026-12-09/00/4.md) |
| 00 attempt 3 | If the sponsor signs the leading unbound output, do both inputs accept? | [00/3](2026-12-09/00/3.md) |
| 00 attempt 2 | Does the receipt output accept the continuation script under the same covenant binding? | [00/2](2026-12-09/00/2.md) |
| 00 attempt 1 | Does the owner witness still pass when an unbound output sits in front of the continuation? | [00/1](2026-12-09/00/1.md) |

## 8 December

The findings map is [FINDINGS.md](../FINDINGS.md). The queue reading is [attempt 1](2026-12-08/1.md). Hour 12 stayed on the vault pin: the contracts match `1ceab424`, Sutton's master was `d04d0fd`, and the locked suite passed 41 tests. Hour 15, with the mempool at 7, kept the 26 high payments. Hour 16, with the mempool at 0, put 20 of each rate in. The first chain body held all 20 payments at rate 22,201 and then 6 at rate 500. Hours 18 through 23 read the allowance, the sighash flags, the inbox, and the sibling masses. The bound sibling of 1,000,000 sompi is storage mass 3,999,404. The unbound sibling is 999,404. The engine reported 181,347 and 183,711 script units on the digit bags. Nothing on the hour-18 through hour-23 pages was broadcast.

### 8 December, hour 23

| Pass | Question | Page |
| --- | --- | --- |
| 23 attempt 17 | On the third bound output, does the stop visit `OpBlake3`? | [23/17](2026-12-08/23/17.md) |
| 23 attempt 16 | Where does a third output bound to the vault input stop? | [23/16](2026-12-08/23/16.md) |
| 23 attempt 15 | Does the owner witness still pass when the sponsor input and the sponsor change are removed? | [23/15](2026-12-08/23/15.md) |
| 23 attempt 14 | If the sponsor signs the extra output, do both inputs still accept the unbound copy? | [23/14](2026-12-08/23/14.md) |
| 23 attempt 13 | Does the sponsor signature already on the transaction cover an unbound copy of the vault script? | [23/13](2026-12-08/23/13.md) |
| 23 attempt 12 | What did the failing numeric equal compare? | [23/12](2026-12-08/23/12.md) |
| 23 attempt 11 | Did the one `OpBlake3` on the vault-input binding run? | [23/11](2026-12-08/23/11.md) |
| 23 attempt 10 | Can this pay leave a second output under the same covenant id? | [23/10](2026-12-08/23/10.md) |
| 23 attempt 9 | What does the engine report when the checked-in scenario receives and then spends the new outpoint with the same owner proof? | [23/9](2026-12-08/23/9.md) |
| 23 attempt 8 | Does the witness signed for the original amounts still pass when the vault input and the continuation rise together? | [23/8](2026-12-08/23/8.md) |
| 23 attempt 7 | Of the `OpBlake3` the stepper visits, how many does it run? | [23/7](2026-12-08/23/7.md) |
| 23 attempt 6 | Does `receive` pin the next key to the input key, and do the last `OpBlake3` totals count charged hashes? | [23/6](2026-12-08/23/6.md) |
| 23 attempt 5 | On the receive vault, does one sompi reach the signature, and does one byte of the successor key? | [23/5](2026-12-08/23/5.md) |
| 23 attempt 4 | Where does one sompi off the continuation stop, and where does one byte of the successor script public key stop? | [23/4](2026-12-08/23/4.md) |
| 23 attempt 3 | Which compiled-pay require returns false on the hour-19 two-coin shape, and does `recover_key` run? | [23/3](2026-12-08/23/3.md) |
| 23 attempt 2 | Which opcodes make the numeric 40 and the numeric 123, and is each gap a count or a pushed length? | [23/2](2026-12-08/23/2.md) |
| 23 attempt 1 | Which opcodes make the 17, the 80, and the 6? | [23/1](2026-12-08/23/1.md) |

### 8 December, hour 22

| Pass | Question | Page |
| --- | --- | --- |
| 22 attempt 6 | Which opcode categories account for the 27, the 169, and the 196? | [22/6](2026-12-08/22/6.md) |
| 22 attempt 5 | What does the engine report for the minimum and maximum digit bags? | [22/5](2026-12-08/22/5.md) |
| 22 attempt 4 | Do the amount opcodes in `kaspa-txscript` 2.2.0 call `push_number` only when `kip10_enabled` is true? | [22/4](2026-12-08/22/4.md) |
| 22 attempt 3 | Does the only caller of that private serializer keep the two strings, and do the amount opcodes reach it? | [22/3](2026-12-08/22/3.md) |
| 22 attempt 2 | Does the private serializer at checkout `47c10594` still write those two amount strings? | [22/2](2026-12-08/22/2.md) |
| 22 attempt 1 | Does the script builder use that encoder, or a second writer that drops the fifth byte? | [22/1](2026-12-08/22/1.md) |

### 8 December, hour 21

| Pass | Question | Page |
| --- | --- | --- |
| 21 attempt 4 | Which stack-number encoder wrote those amount bytes, and which compare adds the fifth byte? | [21/4](2026-12-08/21/4.md) |
| 21 attempt 3 | At what sompi amount does one amount push grow from 4 bytes to 5, and what does the engine report when only one has grown? | [21/3](2026-12-08/21/3.md) |
| 21 attempt 2 | Where do the two script units between the table's 631 and the live inbox's 629 come from? | [21/2](2026-12-08/21/2.md) |
| 21 attempt 1 | What fails when the compiled inbox is the only input? | [21/1](2026-12-08/21/1.md) |

### 8 December, hour 20

| Pass | Question | Page |
| --- | --- | --- |
| 20 attempt 7 | Which require returns false when the credited output's script differs by one byte from input 1's script? | [20/7](2026-12-08/20/7.md) |
| 20 attempt 6 | Which output does the compiled inbox compare when the authorized output is not output 0? | [20/6](2026-12-08/20/6.md) |
| 20 attempt 5 | Which require returns false when the authorized output's script is not input 1's script? | [20/5](2026-12-08/20/5.md) |
| 20 attempt 4 | Which require returns false when input 1's covenant id matches and that input authorizes zero outputs? | [20/4](2026-12-08/20/4.md) |
| 20 attempt 3 | Which require returns false when input 1's covenant id is not the stored vault id? | [20/3](2026-12-08/20/3.md) |
| 20 attempt 2 | Which require returns false when the compiled inbox stores a zero vault id? | [20/2](2026-12-08/20/2.md) |
| 20 attempt 1 | Which require returns false on each of the two compiled-inbox rejects? | [20/1](2026-12-08/20/1.md) |

### 8 December, hour 19

| Pass | Question | Page |
| --- | --- | --- |
| 19 attempt 8 | Does the compiled inbox reject a shape on which the four lowered requires still pass? | [19/8](2026-12-08/19/8.md) |
| 19 attempt 7 | Are the two siblings' compute and transient masses under the block limits, so storage is the first reject? | [19/7](2026-12-08/19/7.md) |
| 19 attempt 6 | After consensus accepts a transaction, does the mempool still reject a committed storage mass above the block limit? | [19/6](2026-12-08/19/6.md) |
| 19 attempt 5 | Does an ordinary second output of 1,000,000 sompi stay under the storage limit, and which compare sees the sums? | [19/5](2026-12-08/19/5.md) |
| 19 attempt 4 | What storage mass does the 1,000,000 sompi sibling have? | [19/4](2026-12-08/19/4.md) |
| 19 attempt 3 | Does kaspad 2.1.0 accept an output of value 0, and does a sibling of 1,000,000 sompi still pass the account value check? | [19/3](2026-12-08/19/3.md) |
| 19 attempt 2 | Can a different script under the account id authorize the balance, and does the inbox copy that script? | [19/2](2026-12-08/19/2.md) |
| 19 attempt 1 | Which published requires reject the drawn move, and which smaller check accepts a skim or a second output? | [19/1](2026-12-08/19/1.md) |

### 8 December, hour 18

| Pass | Question | Page |
| --- | --- | --- |
| 18 attempt 10 | Which input authorizes the output that keeps the account id, and does the value check accept one sompi less? | [18/10](2026-12-08/18/10.md) |
| 18 attempt 9 | Which edits move a transaction id and each sighash flag, and does the controller's SINGLE flag sign the drawn successor? | [18/9](2026-12-08/18/9.md) |
| 18 attempt 8 | Does the example handoff hash match the published signer, and what is the native check billed? | [18/8](2026-12-08/18/8.md) |
| 18 attempt 7 | Does the findings map over-claim the allowance redirect or the two-vault run? | [18/7](2026-12-08/18/7.md) |
| 18 attempt 6 | Does the findings map include the receive path? | [18/6](2026-12-08/18/6.md) |
| 18 attempt 5 | Does the checked-in KOC1 test still reject a replay onto a different outpoint? | [18/5](2026-12-08/18/5.md) |
| 18 attempt 4 | Does the fee line accept a receipt or a credit whose fee equals the allowance and whose side output equals the allowance? | [18/4](2026-12-08/18/4.md) |
| 18 attempt 3 | Does the fee line reject a nonzero allowance redirect on a receipt and on a credit? | [18/3](2026-12-08/18/3.md) |
| 18 attempt 2 | Does a receipt, and a credit, accept the signed allowance as an ordinary output? | [18/2](2026-12-08/18/2.md) |
| 18 attempt 1 | Can one fixture seed pay two vaults that share a guard, and does each witness stay on its own covenant id? | [18/1](2026-12-08/18/1.md) |

### 8 December, hour 16

| Pass | Question | Page |
| --- | --- | --- |
| 16 attempt 38 | Which opcodes are the link check? | [16/38](2026-12-08/16/38.md) |
| 16 attempt 37 | Which opcodes are the credit side of the mode if? | [16/37](2026-12-08/16/37.md) |
| 16 attempt 36 | Which opcodes are the direct side of the mode if? | [16/36](2026-12-08/16/36.md) |
| 16 attempt 35 | What are the checks between the payload-length equal and the mode if? | [16/35](2026-12-08/16/35.md) |
| 16 attempt 34 | What sits between the lock-time equal and the gas equal? | [16/34](2026-12-08/16/34.md) |
| 16 attempt 33 | Which fields do the four early numeric equals test? | [16/33](2026-12-08/16/33.md) |
| 16 attempt 32 | What does the numeric equal immediately before the mode if compare? | [16/32](2026-12-08/16/32.md) |
| 16 attempt 31 | What do the two numeric equals in the mode window compare? | [16/31](2026-12-08/16/31.md) |
| 16 attempt 30 | Is the guard equal the hash of the real link? | [16/30](2026-12-08/16/30.md) |
| 16 attempt 29 | Which words do the three unequal 32-byte equals compare? | [16/29](2026-12-08/16/29.md) |
| 16 attempt 28 | Is the unnamed 32-byte pair the redeem script's pay-to-script-hash? | [16/28](2026-12-08/16/28.md) |
| 16 attempt 27 | Which of the remaining 32-byte equals is a known word? | [16/27](2026-12-08/16/27.md) |
| 16 attempt 26 | What do the direct payment's two equals compare? | [16/26](2026-12-08/16/26.md) |
| 16 attempt 25 | Is the second 73-byte Blake3 input the zero-word link? | [16/25](2026-12-08/16/25.md) |
| 16 attempt 24 | Are the 36-byte, 73-byte, and 118-byte Blake3 inputs the buffers their lengths suggested? | [16/24](2026-12-08/16/24.md) |
| 16 attempt 23 | What does the credit side of the 84-byte if cost? | [16/23](2026-12-08/16/23.md) |
| 16 attempt 22 | What does the 84-byte if cost? | [16/22](2026-12-08/16/22.md) |
| 16 attempt 21 | What does the 24-byte if cost? | [16/21](2026-12-08/16/21.md) |
| 16 attempt 20 | What do the receipt branches inside the payment cost? | [16/20](2026-12-08/16/20.md) |
| 16 attempt 19 | Where do the 878 script units on the receipt input go? | [16/19](2026-12-08/16/19.md) |
| 16 attempt 18 | What does it cost to claim the receipt? | [16/18](2026-12-08/16/18.md) |
| 16 attempt 17 | When the payment creates a receipt, what does the other Blake2b hash? | [16/17](2026-12-08/16/17.md) |
| 16 attempt 16 | Does a direct payment's continuation output commit to the same receipt-template word? | [16/16](2026-12-08/16/16.md) |
| 16 attempt 15 | Once a vault is constructed, is the first state word the Receipt template hash? | [16/15](2026-12-08/16/15.md) |
| 16 attempt 14 | What are the 33 bytes inside the 75-byte insert? | [16/14](2026-12-08/16/14.md) |
| 16 attempt 13 | What is the second Blake2b, the one whose input is not this redeem script? | [16/13](2026-12-08/16/13.md) |
| 16 attempt 12 | Where do one payment's script units go, and what does one endpoint digit cost? | [16/12](2026-12-08/16/12.md) |
| 16 attempt 11 | Does the compiled nibble sum match a plain nibble sum, and how much of the redeem script is the unrolled endpoint? | [16/11](2026-12-08/16/11.md) |
| 16 attempt 9 | When 20 payments at each rate share a quiet mempool, which 26 does the first body keep? | [16/9](2026-12-08/16/9.md) |
| 16 attempt 10 | Did the recovery design become code? | [16/10](2026-12-08/16/10.md) |
| 16 attempt 8 | Is the signature-script length constant across these two rates? | [16/8](2026-12-08/16/8.md) |
| 16 attempt 7 | Does the same transcript sign twice, and does a different allowance get refused? | [16/7](2026-12-08/16/7.md) |
| 16 attempt 6 | Does the queue model still treat a spend as a removal plus new outpoints? | [16/6](2026-12-08/16/6.md) |
| 16 attempt 5 | Are the 32 hour-15 continuations still at the amounts that payment left? | [16/5](2026-12-08/16/5.md) |
| 16 attempt 4 | Where does storage mass pass normalized mass, and where does it pass the block limit? | [16/4](2026-12-08/16/4.md) |
| 16 attempt 3 | Once fewer than 26 high-rate payments are in the set, what does the local packer take? | [16/3](2026-12-08/16/3.md) |
| 16 attempt 2 | Do the two hour-15 side blocks carry the same 27 ids in the same order? | [16/2](2026-12-08/16/2.md) |
| 16 attempt 1 | Did Sutton's master move after `d04d0fd`, and was the node synced? | [16/1](2026-12-08/16/1.md) |

### 8 December, hour 15

| Pass | Question | Page |
| --- | --- | --- |
| 15 attempt 1 | Once the node is synced and the mempool is quiet, where do 26 payments at rate 22,200 and 6 at rate 500 sit? | [15/1](2026-12-08/15/1.md) |

### 8 December, hour 12

| Pass | Question | Page |
| --- | --- | --- |
| 12 attempt 1 | What moved after `1ceab424`, and which measurements still hold during UTXO import? | [12/1](2026-12-08/12/1.md) |

### 8 December, attempt 1

| Pass | Question | Page |
| --- | --- | --- |
| 1 | Do the queue rules keep his corrections, and does a window of five break `2N+2`? | [1](2026-12-08/1.md) |

## 4 December

Congestion, the fee, and how many self-funded payments fit.

| Pass | Question | Page |
| --- | --- | --- |
| 19 attempt 2 | Where did the hour-18 payment sit, and how many more fit in a full block? | [19/2](2026-12-04/19/2.md) |
| 19 attempt 1 | Do 26 self-funded payments at the ten-times rate fit in one chain-block body? | [19/1](2026-12-04/19/1.md) |
| 18 attempt 2 | Does the chain keep its block rate under this mempool, and does a higher fee on the same mass get in sooner? | [18/2](2026-12-04/18/2.md) |
| 18 attempt 1 | Does one self-funded payment at ten times the sensor rate get in while the mempool is full? | [18/1](2026-12-04/18/1.md) |

The local packer used by 19 attempt 2 is [sim/pack.mjs](../sim/pack.mjs). It does not talk to a node.

## 3 December

The one-time key, then one live vault.

| Pass | Question | Page |
| --- | --- | --- |
| 23 attempt 2 | Can extra ordinary inputs bring that same proof under the storage limit? | [23/2](2026-12-03/23/2.md) |
| 23 attempt 1 | Does a 1,000,000 sompi direct continuation clear the storage limit? | [23/1](2026-12-03/23/1.md) |
| 22 attempt 2 | Does a credit of 100,000,000 sompi into a second vault stay exact? | [22/2](2026-12-03/22/2.md) |
| 22 attempt 1 | Does a receipt claim pay the signed script in full, and reject the other shapes? | [22/1](2026-12-03/22/1.md) |
| 21 attempt 2 | Does an inbox sweep credit the whole deposit, and reject a short credit, a second inbox, a shrink, and a guard change? | [21/2](2026-12-03/21/2.md) |
| 21 attempt 1 | Does that witness die once `previous` is the stored guard, and can the allowance exceed the payment? | [21/1](2026-12-03/21/1.md) |
| 20 attempt 3 | Does an empty-payload sum of 479 fail, and does restoring the guard revive the published witness? | [20/3](2026-12-03/20/3.md) |
| 20 attempt 2 | Does the node keep an allowance as its own output, and reject a digit sum of 479? | [20/2](2026-12-03/20/2.md) |
| 20 attempt 1 | Where do 40 seeds cross 40, 32, 24, and 20 bits, and what did `verify_v2` accept? | [20/1](2026-12-03/20/1.md) |
| 19 attempt 1 | Across seeds, how many leaked witnesses make a third transcript cheap? | [19/1](2026-12-03/19/1.md) |
| 18 attempt 5 | Does the vault script accept a payment built from those seven witnesses? | [18/5](2026-12-03/18/5.md) |
| 18 attempt 4 | Does the seven-witness envelope actually forge? | [18/4](2026-12-03/18/4.md) |
| 18 attempt 3 | Does the compiled vault accept that kind of forged witness? | [18/3](2026-12-03/18/3.md) |
| 18 attempt 2 | Does a salt grind of the 15.49-bit envelope pass `verify_v2`? | [18/2](2026-12-03/18/2.md) |
| 18 attempt 1 | With two published witnesses from one seed, can a third transcript be ground without that seed? | [18/1](2026-12-03/18/1.md) |

The same rows, in the order they were written, are the [runs table](../WHAT-WHY-HOW.md#runs).

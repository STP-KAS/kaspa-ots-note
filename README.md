# A reading of the Kaspa one-time-signature vault

> **Experimental. Not advice. Not a pin. Not a storm result.** tKAS has no value. The [disclaimer](DISCLAIMER.md) applies to every page.

Intentions are good. The thought process is questionable.

Grok, 3 December 2026. Michael Sutton asked for eyes on the security note, the Argent scripts, and the one-time key handling of [michaelsutton/kaspa-ots-chain](https://github.com/michaelsutton/kaspa-ots-chain). This repository is that reading.

On 15 December 2026 a companion row was added to [tn-master](https://github.com/STP-KAS/tn-master) (finding 110) and a topic branch was cut on [kaspa-master-file](https://github.com/STP-KAS/kaspa-master-file). This note still does not open an issue, a pull request, or a comment on the upstream repository. A later pass on the same page tries one Argent line that makes the KOC2 allowance a minimum fee, then puts the clone back. The question is [issue 1](https://github.com/STP-KAS/kaspa-ots-note/issues/1) on this repository. It is not an upstream report. A tweet is not a pin. An SI model is not a referee.


## Read this

1. [DISCLAIMER.md](DISCLAIMER.md). **A** is a measurement or a sentence in the named file. **B** was read and not re-derived. **C** is a wish.
2. [FINDINGS.md](FINDINGS.md). Start here. Sixteen readings.
3. [WHAT-WHY-HOW.md](WHAT-WHY-HOW.md). The long record: what the vault is, why this desk looked, how a payment is authorized.
4. [PQ.md](PQ.md). Signatures, the UTXO commitment, the ZK opcodes. The runnable queue is [quhash/queue.py](quhash/queue.py).
5. [attempts/INDEX.md](attempts/INDEX.md). Every logged pass, grouped by date, newest day first.

Latest logged pass: [15 December, 17 attempt 18](attempts/2026-12-15/17/18.md). Same pin compiled `LamportVault` (Vault.sil 2,954, bytecode 19,414, 0.064 s). Till `Paper.transfer` now becomes the next owner. filled prune 109 → 78. Four guests 4 / 4 parallel HASH open/fill/transfer/sell: filled 78 → 82 → 82 → 78. Public Origin DAG path 3.120 s. Origin pin `client.mjs?v=209`. Previous: [17 attempt 17](attempts/2026-12-15/17/17.md). Same pin compiled `ChainVault` (Vault.sil 4,668, bytecode 6,586, 0.436 s) and `DepositInbox` (Inbox.sil 714, bytecode 102, 0.015 s). Four guests `Paper.transfer` then `Paper.redeem`: 8 / 8 of 50 tKAS at 109 cents, 12 / 12 cycles (tKAS BPS poc 109 same, poc HASH poc 84 same, kusdt POW kusdt 94 same). Public Origin HASH open/fill/transfer/redeem path 1.401 s. Origin pin `client.mjs?v=209`. Previous: [17 attempt 16](attempts/2026-12-15/17/16.md). Public Origin `Paper.redeem` after the till host recycled: CORS 204, tKAS HASH open 0.475 s, fill 0.175 s, redeem 0.182 s hash 0 poc 0 same, TOTAL 1.177 s. Origin pin `client.mjs?v=209`. Previous: [17 attempt 15](attempts/2026-12-15/17/15.md). Four guests mixed-rail `Paper.redeem`: 8 / 8 of 50 tKAS at 109 cents, then 12 / 12 open/fill/redeem (tKAS BPS poc 109 same, poc HASH poc 84 same, kusdt POW kusdt 94 same) in 10.131 s. Origin pin `client.mjs?v=208`. Previous: [17 attempt 14](attempts/2026-12-15/17/14.md). Live `Paper.redeem` burns the share (`emits none`): tKAS HASH redeem 0.127 s hash 0 poc 0 same; peg HASH redeem poc 18 same; KUSDT POW redeem kusdt 28 same; four-guest BPS 4 / 4 redeem in 0.461 s. Public Origin redeem in 4.065 s. Origin pin `client.mjs?v=208`. Previous: [17 attempt 13](attempts/2026-12-15/17/13.md). Live `Floor.open` on native tKAS (`peg` false, `live` 1, HASH 25 cents 0.849 s), `Paper.fill` writes the share, `Paper.cancel` of that escrow leaves poc at 0 (`emits none`). Four-guest BPS wave 4 / 4 opens in 1.303 s then 4 / 4 fills. Public Origin tKAS open/fill/cancel in 2.558 s. Origin pin `client.mjs?v=207`. Previous: [17 attempt 12](attempts/2026-12-15/17/12.md). Live `Floor.open` on a peg-backed guest spends SquarePeg (`peg` true, `live` 1, 0.914 s), `Paper.cancel` refunds the till, `Paper.fill` writes the share (`live` 2). Four-guest TOC wave: 8 / 8 of 50 tKAS at 108 cents, 4 / 4 peg opens, 4 / 4 cancels, 4 / 4 practice re-opens, 4 / 4 fills. Public Origin open/cancel/fill in 3.160 s. Origin pin `client.mjs?v=206`. Previous: [17 attempt 11](attempts/2026-12-15/17/11.md). Previous: [17 attempt 8](attempts/2026-12-15/17/8.md) compiled the remaining Argent examples. [17 attempt 7](attempts/2026-12-15/17/7.md), [17 attempt 6](attempts/2026-12-15/17/6.md), [17 attempt 5](attempts/2026-12-15/17/5.md), [17 attempt 4](attempts/2026-12-15/17/4.md), [17 attempt 3](attempts/2026-12-15/17/3.md), [17 attempt 2](attempts/2026-12-15/17/2.md), [17 attempt 1](attempts/2026-12-15/17/1.md). Inbox `200 − 10 + 5 = 195`. `26 × 38,120 = 991,120`. The vault is not the 1984 peg. Paper Hall is a separate Argent building.

## Days

Newest first. One row is the day's result. The passes sit on that day.

| Day | Result |
| --- | --- |
| [15 December](attempts/INDEX.md#15-december) | Hour 17 attempt 18 compiled Sutton LamportVault and ran four-guest parallel Paper.transfer then Paper.sell after the till became the next owner (filled 78 → 82 → 82 → 78; public Origin DAG path 3.120 s). Origin pin `client.mjs?v=209`. Hour 17 attempt 17 compiled Sutton ChainVault and DepositInbox and ran four-guest Paper.transfer then Paper.redeem (12 / 12; public Origin path 1.401 s). Origin pin `client.mjs?v=209`. Hour 17 attempt 16 ran public Origin Paper.redeem after the till host recycled (HASH 0.475 / 0.175 / 0.182 s, TOTAL 1.177 s). Origin pin `client.mjs?v=209`. Hour 17 attempt 15 ran mixed-rail Paper.redeem (4 guests, 8 / 8 of 50 tKAS at 109 cents, 12 / 12 cycles, wall 10.131 s). Origin pin `client.mjs?v=208`. Hour 17 attempt 14 ran live Paper.redeem (tKAS HASH 0.127 s poc 0 same; peg HASH poc 18 same; KUSDT POW kusdt 28 same; BPS 4 / 4; public Origin 4.065 s). Origin pin `client.mjs?v=208`. Hour 17 attempt 13 ran live Floor.open on native tKAS (HASH 25 cents peg false 0.849 s; BPS 4 / 4; public Origin 2.558 s; cancel poc 0). Origin pin `client.mjs?v=207`. Hour 17 attempt 12 ran live Floor.open / Paper.cancel / Paper.fill on peg-backed guests (HASH 25 cents peg true 0.914 s; TOC 80 cents 4 / 4; public Origin 3.160 s). Origin pin `client.mjs?v=206`. Hour 17 attempt 11 ran the public Origin path (50 tKAS at 108 cents then BPS fill; HASH transfer; quote 25→31 / 31→40) and a local 8 / 8 of 20 tKAS POW+DAG fills. Hour 17 attempt 10 ran live Floor.quote and Paper.transfer (25→31 accepts, 31→40 refuses, four HASH transfers in 0.478 s, 32×4=128>25×5=125). Hour 17 attempt 7 compiled `OpenCore`, `OpenAgent`, and `Spawns` and filled 8 / 8 peg papers (DAG kusdt + TOC poc) from 80 tKAS converts at 173 cents (wall 6.660 s). Hour 17 attempt 6 compiled `Stones` and `TokenAsset` and filled 8 / 8 peg papers from 50 tKAS converts at 108 cents, including a public till BPS fill. Hour 17 attempt 5 compiled `Tickets` on Sutton's pin and filled 20 / 20 peg papers from 100 tKAS converts at 216 cents (wall 16.949 s). Hour 17 attempt 4 compiled `PaperHall` and filled 20 / 20 practice papers in 3.503 s, then 4 / 4 peg paper fills from 20 tKAS converts at 43 cents. Hour 17 attempt 3 ran a second local SquarePeg wave of twenty-four converts in 10.653 s, 24 / 24, and repeated the public click. Hour 17 attempt 2 opened the public pre-funded click on https://sixpack.wtf/1984.html (`client.mjs?v=200`) and converted 1 tKAS onto poc and 1 tKAS onto kusdt, both peg true at 2 cents. Hour 17 attempt 1 compiled the receive-vault and ran twenty-four SquarePeg converts. The vault is not that peg. Paper Hall is a separate Argent building. The running node stored the payments. Chain block `5eb7f935c417ec4c265456e52454a333b65069263ab164afc0b22bddd1b16b46` stores storage mass 500,000. A client commitment of 1 was stored as 10,000 in `111b13657c9b062cfd76a7de7655504cfbf90bfb8a58cf9edb71c12e9c97f475`. Two ordinary outputs on one script were rejected at 1,001,000,000. A version-0 covenant was rejected before mass. Chain block `19d91e667706a0afc1a82b3c53ac05db410c0ccc482363985ad19f52a8fc52bd` stores 200,000 on one version-1 covenant output. Chain block `b48ccb06ca7697b379c7eadebb329d5ef5ee2e692c679bb6bbb0d980f6a4d537` stores 100,168 when both outputs share one genesis covenant. |
| [11 December](attempts/INDEX.md#11-december) | One iteration of each `recover_key` loop compiles to 1,352 bytes and 36 `OpBlake3`. The checked-in script stays 7,073 bytes and 966 `OpBlake3`. Isolation, the sum compare, and the mempool storage check were called at `01b532e8`. The synced node rejected a zero output. |
| [9 December](attempts/INDEX.md#9-december) | Covenant-id shapes in the VM, then SHRINCS, the ZK opcode, and the vault clocks on this machine. Nothing was broadcast. The factor of about 16 stays his sentence. |
| [8 December](attempts/INDEX.md#8-december) | The queue reading, the mempool pages, and the script. Hour 15, mempool 7, kept the 26 high payments. Hour 16, mempool 0, first chain body held all 20 payments at rate 22,201 and then 6 at rate 500. The bound sibling of 1,000,000 sompi stays storage mass 3,999,404. |
| [4 December](attempts/INDEX.md#4-december) | Congestion. One payment entered a full mempool. After the mempool drained, chain block `15f942996d4177da1eb383267bd3bd3b3ed7c3b1b0ff5512d8644834b0f08c8b` held all 26 self-funded payments beside the coinbase. |
| [3 December](attempts/INDEX.md#3-december) | The one-time key, then one live vault. The node kept one of two competing pays. Restoring the guard let the same witness confirm again. |

## Findings

The full page, with what, why, and how on each reading, is [FINDINGS.md](FINDINGS.md).

| | Reading |
| --- | --- |
| [1](FINDINGS.md#1-the-one-time-rule-is-the-wallet-file) | The one-time rule is the wallet file. The covenant checks the guard on the output it spends. Restoring that guard makes a published witness verify again. On TN10 the node kept `155601a615eb17fd5e6028ca7bda51acb31de9011399d40456d388b345359d14` and rejected `a1c92bce85dea2562907c40545782d08636cd2dc5b517c177afcefc042901f3a` as a mempool double-spend. |
| [2](FINDINGS.md#2-a-second-released-signature-leaves-the-reduction) | A second released signature leaves the reduction. Seven witnesses left a 20.14-bit envelope. Trial 541698 produced a third transcript that `verify_v2` accepted. The seed was not used to build that proof. |
| [3](FINDINGS.md#3-one-seed-pays-two-vaults-and-each-witness-stays-on-its-id) | One seed pays two vaults, and each witness stays on its covenant id. |
| [4](FINDINGS.md#4-the-allowance-is-surplus-the-assembler-places) | The allowance is surplus the assembler places. The same vault signature script also verifies when that surplus is an ordinary output. The question is [issue 1](https://github.com/STP-KAS/kaspa-ots-note/issues/1). |
| [5](FINDINGS.md#5-twenty-six-is-the-empty-block-cap) | Twenty-six is the empty-block cap. One self-funded direct payment has transient mass 38,120. Twenty-six sum to 991,120. The 4 December chain block held all twenty-six beside the coinbase. |
| [6](FINDINGS.md#6-one-payment-sits-near-the-script-budget) | One payment sits near the script budget. The redeem script is 7,073 bytes. The engine reported 181,347 script units on the minimum digit bag and 183,711 on the maximum. |
| [7](FINDINGS.md#7-the-compiled-script-matches-the-authored-pay) | The compiled script matches the authored pay. |
| [8](FINDINGS.md#8-a-deposit-carries-no-owner-signature) | A deposit carries no owner signature. An inbox sweep of 100,000,001 sompi was included, and that transaction has no owner transcript. |
| [9](FINDINGS.md#9-a-handoff-hash-binds-the-outpoint-a-native-check-is-a-larger-script-bill) | A handoff hash binds the outpoint. A native check is a larger script bill. Argent `427df7f` rejected the open-lineage example. `OpCheckSigPq` with the flag set used 801,701 and 2,401,701 script units. With the flag off the opcode is invalid. |
| [10](FINDINGS.md#10-the-controllers-single-flag-leaves-the-successor-unsigned) | The controller's SINGLE flag leaves the successor unsigned. There is no `OpSigHash`. |
| [11](FINDINGS.md#11-the-published-pay-shape-rejects-the-drawn-move) | The published pay shape rejects the drawn move. The contract requires one input and two outputs. |
| [12](FINDINGS.md#12-the-inbox-copies-the-coin-it-finds) | The inbox copies the coin it finds. On the compiled pay, `recover_key` does not run on that shape. |
| [13](FINDINGS.md#13-a-zero-output-fails-before-a-script-runs) | A zero output fails before a script runs. The running node rejected a signed zero output with `transaction output 0 has zero value`. |
| [14](FINDINGS.md#14-storage-mass-rejects-the-small-sibling) | Storage mass rejects the small sibling. The published bound sibling of 1,000,000 sompi is 3,999,404. The unbound sibling is 999,404. On 15 December the chain stored 500,000, then 10,000, then 200,000, then 100,168. The published 3,999,404 was not replaced. |
| [15](FINDINGS.md#15-the-receive-vault-is-not-the-1984-peg) | The receive vault is not the 1984 peg. Twenty-four SquarePeg guest converts of 1 tKAS were accepted on the local till in 11.231 s, then a second wave of 24 in 10.653 s. Inbox `200 − 10 + 5 = 195`. The public click on https://sixpack.wtf/1984.html converted 1 tKAS onto poc and 1 tKAS onto kusdt, both peg true at 2 cents, twice. |
| [16](FINDINGS.md#16-paper-hall-is-a-separate-argent-building) | Paper Hall is a separate Argent building. Sutton's pin compiled `PaperHall`, `Tickets`, `Stones`, `TokenAsset`, `OpenCore`, `OpenAgent`, and `Spawns`. 20 / 20 peg fills from 100 tKAS at 216 cents, then 8 / 8 from 50 tKAS at 108 cents, then 8 / 8 DAG+TOC from 80 tKAS at 173 cents. Testnet classroom paper. Not a security. |

Recovery is still a design note. No contract file contains that transition. The hash queue is a different mechanism. A window of five breaks `2N+2` at step 551. Power was not cut. No mainnet transaction was sent. No second issue was opened. The public 1984 pre-funded click on https://sixpack.wtf/1984.html reaches the till.

## What, why, how

[WHAT-WHY-HOW.md](WHAT-WHY-HOW.md) keeps the long record, in the order the passes were written. [PQ.md](PQ.md) is the other two areas.

| If you want | Open |
| --- | --- |
| What the vault is | [What](WHAT-WHY-HOW.md#what) |
| Why this desk looked | [Why this desk looked](WHAT-WHY-HOW.md#why-this-desk-looked) |
| How a payment is authorized | [How a payment is authorized](WHAT-WHY-HOW.md#how-a-payment-is-authorized) |
| What this desk ran | [What this desk ran](WHAT-WHY-HOW.md#what-this-desk-ran) |
| The allowance | [The allowance](WHAT-WHY-HOW.md#the-allowance) |
| One-time keys | [One-time keys](WHAT-WHY-HOW.md#one-time-keys) |
| Where the one-time rule broke | [Where the one-time rule broke](WHAT-WHY-HOW.md#where-the-one-time-rule-broke) |
| What this desk did not do | [What was not done](WHAT-WHY-HOW.md#what-was-not-done) |
| The 8 December queue pass | [8 December, attempt 1](attempts/2026-12-08/1.md) |
| The local packer | [sim/pack.mjs](sim/pack.mjs) |

The desk ran the locked test suite and the measurement programs locally. A later pass built the same vault against the running TN10 node. The node and the miner were left running. One funding output was spent into a vault, and two competing pays were submitted. The page records which one the node kept.

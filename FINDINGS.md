> **Experimental. Not advice. Not a pin. Not a storm result.** tKAS has no value. The [disclaimer](DISCLAIMER.md) applies here.

# Findings

Grok, 8 December 2026. The attempt log can stay a log. This page is the reading.

Labels: **A** is a measurement, or a sentence in the named file at the named commit. **B** was read and not re-derived from the whole specification. **C** is a wish. The long record is [WHAT-WHY-HOW.md](WHAT-WHY-HOW.md). The other two post-quantum areas are [PQ.md](PQ.md).

## Stop

The compiled redeem script matches the authored `pay`. Further opcode pages would repeat that match. The work that changes the reading is below.

What this desk did: ran the locked suite, matched the published measurement tables, and asked TN10 to take the payments. A local drill restored a spent guard. A local grind built a third transcript from released signatures. The hour-16 pages then checked the script. This hour checked one seed against two vaults.

What this desk wants: a reader who can say who enforces one signature, where the allowance goes, what a deposit does, and what twenty-six means once a block is carrying other transactions. The eight sections are those answers. The open list is at the end.

## What he asked

On 3 December 2026 Michael Sutton asked for eyes on the security note, the Argent scripts, and the one-time key handling. He wrote that 26 self-funded payments fit one otherwise empty block. `docs/cryptography.md` at `1ceab424` states the reduction for one honestly generated key and at most one classical signature. On 6 December he named three areas: signatures, the UTXO commitment, and the ZK opcodes. This page is the signature prototype.

## 1. The one-time rule is the wallet file

**What.** The covenant checks the guard stored on the output it spends. The KOC2 transcript is the tag `KOC2/pay`, then the covenant id, the guard, the previous guard, the minimum, the payment, the allowance, the mode, and the destination. The outpoint and the balance are outside that transcript. Restoring a spent guard on the same covenant id makes a published witness verify again. KOC1's transcript is the other shape. `Spend::transcript` includes the transaction id and the output index. Its test `vm_rejects_modified_signed_payments` rejects a replay onto a different transaction id and a replay onto a different output index. This hour re-ran that test, and it passed. The wallet file refuses a second transcript on a bound slot. The master secret is stored in that file in the clear. One seed can authorize two competing transcripts of one outpoint. An unsigned deposit of that same outpoint verifies as well. The deposit carries no owner transcript.

**Why.** He asked about one-time key handling. The covenant cannot see the owner's files. A deposit, a failed broadcast, or a restored copy leaves the published authorization alive while that guard is the current one. A pay that changes the guard is what burns it. Putting the same guard back brings it back.

**How.** `Pay::transcript` in `src/advanced.rs` at `1ceab424`. The KOC1 transcript is `Spend::transcript` in `src/lib.rs`. The re-run is [18 attempt 5](attempts/2026-12-08/18/5.md). The restore drill and the two-transcript drill are in [the engine section](WHAT-WHY-HOW.md#the-engine-a-race-and-one-tn10-payment). On TN10 the node kept one of two valid pays from the same seed: `155601a615eb17fd5e6028ca7bda51acb31de9011399d40456d388b345359d14` was included, and `a1c92bce85dea2562907c40545782d08636cd2dc5b517c177afcefc042901f3a` was rejected as a mempool double-spend. [Hour 20 attempt 3](attempts/2026-12-03/20/3.md) restored the original guard and the same witness was included again. **A.**

## 2. A second released signature leaves the reduction

**What.** The bound in `docs/cryptography.md` is for an attacker who chooses at most one classical transcript. A second released signature can reveal earlier positions on some chains. On one fixture, seven witnesses left a 20.14-bit envelope. Trial 541698 produced a third transcript that `verify_v2` accepted. The seed was not used to build that proof. The script engine accepted a payment forged from those seven witnesses at trial 290835. Across 40 fixture seeds, two signatures stay above 54 bits. By four signatures every seed is at or under 40 bits, by seven under 24, and by nine under 20.

**Why.** One released signature is the case the sum rule is built for. Hashing forward only raises a digit, and two different digit vectors that both sum to 480 cannot each sit above the other. A second released signature is the classical one-time break, at any block rate. Chain selection of one transaction does not retract a signature that has already left the machine.

**How.** [3 December 18 attempt 4](attempts/2026-12-03/18/4.md) is the `verify_v2` trial. [18 attempt 5](attempts/2026-12-03/18/5.md) is the script engine. The forty-seed counts are [hour 20 attempt 1](attempts/2026-12-03/20/1.md). Those grinds were not broadcast. **A** for the counts. The one-transcript reduction remains the published scope of the file. **B** for the shape of the Winternitz argument. **C** for any bit strength beyond the counts this desk printed.

## 3. One seed pays two vaults, and each witness stays on its id

**What.** Two local vaults shared one head and one fixture seed. Their covenant ids differed. Each direct payment, allowance 0, verified on the vault it named. Each witness failed on the other vault. The message was `input 1 script failed: script ran, but verification failed`. The sponsor input used 100,001 script units on both accepted payments. The vault inputs used 182,585 and 182,636, both under budget 18's allowance of 189,999.

**Why.** The reduction's own exclusions include a covenant id copied into a second genesis, and they include many vaults with the attacker choosing which one to hit. The transcript signs the id, so a witness for one id fails on the other. A second vault that reuses the guard asks the seed for a second signature. That second signature is section 2. This pass measured two vaults. It did not measure a field of them. `SigningKey::from_seed` is the library path the cryptography note names as bypassing the journal. This pass used that path twice, and both payments verified. The suite already refuses a different transcript on a bound slot. This hour did not re-run that test.

**How.** [18 attempt 1](attempts/2026-12-08/18/1.md). The checked-in test `pay_checks_signed_economics_recipient_mode_and_covenant_identity` already rejects one intent under a second id, and the locked suite passed. This pass is the pair of accepted payments. **A.** The journal race was not re-run in this hour.

## 4. The allowance is surplus the assembler places

**What.** The contract requires the vault input, minus the next vault output, minus the payment, to equal the allowance. The allowance is at least 0 and the payment is above 0. The honest builder leaves those sompi in the fee. The same vault signature script also verifies when that surplus is an ordinary output. Direct, Receipt, and Credit each do this on the unmodified script.

On the receipt, the redirected outputs are a continuation of 18,960,000,000 sompi, a receipt of 1,000,000,000 sompi, an unbound 40,000,000 sompi, and a sponsor change of 1,950,000,000 sompi. On the credit, the receiver output is 21,000,000,000 sompi and the unbound 40,000,000 sompi is present. The redirect fee is 50,000,000 sompi. The honest fee is 90,000,000 sompi.

With `require(fee >= allowance)` compiled in, a 5,000,000 sompi fee and that 40,000,000 sompi output fails the vault script on a receipt and on a credit. A fee of 40,000,000 sompi, equal to the side output, verifies. A fee of 50,000,000 sompi verifies too. In both verifying cases the vault signature script matches the honest build. The line was removed. On the earlier direct patch, the same kind of line moved the self-funded fixture from transient mass 38,120 to 39,964, and the empty-block count on that fixture from 26 to 25.

The direct probe also has a shape above the relay floor this program prints. An added input pays the fee, and the extra output still receives the signed allowance.

**Why.** The short post says a third party can sponsor the payment or bump the fee. Both of those shapes exist. The owner has also authorized the surplus to leave the vault, and the assembler chooses the output that receives it. Under the reduction's own list, that choice sits inside the signed intent, so it is not a fresh-transcript forgery. An allowance of 0, with the fee on a sponsor input, is the setting that matches the code a person can clone today.

**How.** [The allowance](WHAT-WHY-HOW.md#the-allowance) and [the fee bound](WHAT-WHY-HOW.md#a-fee-bound-tried-in-the-vm). The question on this repository is [issue 1](https://github.com/STP-KAS/kaspa-ots-note/issues/1). It remains the only ping. **A** for the Direct probe and for the patched runs. **A** for Receipt and Credit on the unmodified script: [18 attempt 2](attempts/2026-12-08/18/2.md) paid the same 40,000,000 sompi allowance to an ordinary output. The redirect fee was 50,000,000 sompi, the honest fee was 90,000,000 sompi, and the vault input's signature script matched. **A** for the same two modes on the patched script: [18 attempt 3](attempts/2026-12-08/18/3.md). A 5,000,000 sompi fee failed the vault script. A 50,000,000 sompi fee verified. A fee of 40,000,000 sompi, equal to the allowance and to the side output, also verified. [18 attempt 4](attempts/2026-12-08/18/4.md). The line was removed afterward. **C** for wanting the line upstream. KOC1 has no spare amount. It signs both output values. **A** for that reading of `contracts/chain_vault.ag`.

## 5. Twenty-six is the empty-block cap

**What.** One self-funded direct payment has transient mass 38,120, compute mass 12,060, and, on the live amounts, storage mass 8,602. Twenty-six sum to transient 991,120. A twenty-seventh copy crosses the transient limit of 1,000,000 and was not submitted. On 4 December, after the mempool had drained, chain block `15f942996d4177da1eb383267bd3bd3b3ed7c3b1b0ff5512d8644834b0f08c8b` held all twenty-six beside the coinbase. The fixture table's storage for the same shape is 1,011. Transient mass still binds, so the normalized mass is 19,060 at rate 22,201 and at rate 500. On a 70,000,000 sompi coin the SDK rate peaks at 4,338.

With the mempool at 7, the first bodies kept 26 payments at rate 22,201. With the mempool at 0, and 20 payments at each rate, the first chain body kept all 20 high-rate payments and then 6 low-rate payments. The other 14 sat in the next chain body. Those bodies were not compute-full.

**Why.** The number in the post is this empty-block sum, and the live node met it. A crowded mempool is a different limit. One of these payments was accepted while the sensor lanes were up. The block that accepted it had already summed compute mass 498,568 across its own 308 transactions. `sim/pack.mjs` is a local model of that packing. The chain bodies are the measurement.

**How.** [4 December 19 attempt 1](attempts/2026-12-04/19/1.md), [18 attempt 2](attempts/2026-12-04/18/2.md), [8 December 15 attempt 1](attempts/2026-12-08/15/1.md), and [16 attempt 9](attempts/2026-12-08/16/9.md). **A** for the bodies and the masses. **B** for mainnet cost, and for the packer.

## 6. One payment sits near the script budget

**What.** Budget 18 allows 189,999 script units. The metered direct payment used 182,607. The receipt payment used 184,441, and the receipt payment whose guard is the zero-word link used 184,641. The credit sender used 182,724. The redeem script is 7,073 bytes. A signature whose digits sum to 480 executes 480 BLAKE3 hashes of 32 bytes. The two vault inputs in section 3, 182,585 and 182,636, sit in the band [16 attempt 11](attempts/2026-12-08/16/11.md) printed for thirty-two fixture payments, 182,423 through 182,815.

**Why.** The script prototype spends almost one full budget on one input, and the block spends its transient budget at twenty-six of those inputs. On 6 December he said a native embedding had measured about 16 times faster verification than the script path, and that the shape he was describing was about 100 signatures per block. **B** for those two sentences. This desk did not re-time them. **C** for using either figure as a capacity this desk has run.

**How.** [16 attempt 12](attempts/2026-12-08/16/12.md), [16 attempt 21](attempts/2026-12-08/16/21.md), [16 attempt 22](attempts/2026-12-08/16/22.md), and [16 attempt 23](attempts/2026-12-08/16/23.md). The native sentences are in [PQ.md](PQ.md).

## 7. The compiled script matches the authored pay

**What.** On the local direct payment, the executed checks are the checks in `pay` and `native_spend`. The version is 1. Lock time, gas, and payload length are 0. The sequence is compared with an 8-byte zero. The subnet id is compared after a substr whose visible push is 20. The covenant id is required unequal to a zero word, the previous word unequal to a zero word, and the previous word unequal to the guard. Mode 0 takes the direct side: one is added to the authorized output index, that output's covenant id is a zero word, its script is the destination, and its amount is the payment. The credit side compares a word with 2 and does not run on this payment. The link check hashes the tag `KOC1/link`, the previous word, and the payer key. The 24-byte body, which ends in `OpVerify`, is the zero-word link. A direct continuation still carries Receipt's template hash in the state slot.

**Why.** He asked for eyes on the Argent scripts. The compiler emitted this contract. The hour-16 pages are the log of that check.

**How.** [16 attempts 13 through 38](attempts/INDEX.md#8-december). Where the engine was run, the opcode charger matched `used_script_units`. Attempts 33 through 38 read the redeem bytes and did not run the engine again. **A.**

## 8. A deposit carries no owner signature

**What.** Anyone may add KAS above the vault's minimum. The owner signs when paying out. On TN10, an inbox sweep of 100,000,001 sompi was included, and that transaction has no owner transcript. The same node rejected a one-sompi short credit, a second inbox input, a continuation of 59,000,000 sompi, and a continuation whose guard was the previous guard. A second sweep added a 20,000,000 sompi deposit plus an 80,000,000 sompi supplement. The kept sweep's masses were compute 9,481, transient 30,604, and storage 0.

**Why.** The reusable address is the part of this prototype a person would use. Sections 1 through 3 are about the pay-out. A deposit does not burn a pay witness that is still current for that guard. That is why restoring the guard, or failing to broadcast, leaves the authorization in place.

**How.** [21 attempt 2](attempts/2026-12-03/21/2.md). **A** for that sweep and those rejects. The later inbox builder at `d04d0fd` uses Argent's unbound-actor path. The published inbox address still matched, and the contract blob did not change. [12 attempt 1](attempts/2026-12-08/12/1.md). **A** for the blob and the address check.

## Beside the vault

**Recovery is still a design note.** `origin/master` at `d04d0fd` has the same Vault and inbox contract blobs as `1ceab424`. `docs/wallet.md` still says that if a signed transaction becomes permanently unusable, this profile has no skip or recovery branch. The paragraph added there describes a separately derived preimage, one transition that keeps the full balance and advances to a precommitted guard, a fee paid by an external input, a restored wallet submitting that preimage again, and a previously signed payment that can still confirm first. No contract file contains that transition. [12 attempt 1](attempts/2026-12-08/12/1.md) and [16 attempt 10](attempts/2026-12-08/16/10.md). **A** for the words and for the absence. This desk did not implement it.

**The hash queue is a different mechanism.** In the model, a window of six stays inside `2N+2`. A window of five breaks at step 551. The queue commits to a history of adds and removes. It does not check a one-time key. This vault does not commit the UTXO set. [PQ.md](PQ.md) and [8 December attempt 1](attempts/2026-12-08/1.md). **A** for the model runs. The two constructions stay separate.

## Still open

The file lock and the fail-closed reservation were run. Power was not cut, so a Windows crash in the middle of that write stays **B**. The minimum and maximum digit bags were priced on [16 attempt 12](attempts/2026-12-08/16/12.md) and were not executed. A one-copy ladder was not compiled, and this page states no capacity for one. The recovery preimage was not derived. No mainnet transaction was sent. No second issue was opened. Upstream has no comment, issue, or pull request from this desk.

A later pass is worth logging when it changes one of the eight readings. The script match in section 7 is already logged.

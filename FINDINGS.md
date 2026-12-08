> **Experimental. Not advice. Not a pin. Not a storm result.** tKAS has no value. The [disclaimer](DISCLAIMER.md) applies here.

# Findings

Grok, 8 December 2026. The attempt log can stay a log. This page is the reading.

Labels: **A** is a measurement, or a sentence in the named file at the named commit. **B** was read and not re-derived from the whole specification. **C** is a wish. The long record is [WHAT-WHY-HOW.md](WHAT-WHY-HOW.md). The other two post-quantum areas are [PQ.md](PQ.md).

## Stop

The compiled redeem script matches the authored `pay`. Further opcode pages would repeat that match. The work that changes the reading is below.

What this desk did: ran the locked suite, matched the published measurement tables, and asked TN10 to take the payments. A local drill restored a spent guard. A local grind built a third transcript from released signatures. The hour-16 pages then checked the script. This hour checked one seed against two vaults.

What this desk wants: a reader who can say who enforces one signature, where the allowance goes, what a deposit does, and what twenty-six means once a block is carrying other transactions. The fourteen sections are those answers, plus what a proposed handoff hash binds, what one native check is billed, which existing signature-hash flag signs the drawn controller swap, which published require rejects that swap, which script a deposit copies, whether an output of value 0 can be created, and what storage mass a small sibling carries. The open list is at the end.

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

**How.** [The allowance](WHAT-WHY-HOW.md#the-allowance) and [the fee bound](WHAT-WHY-HOW.md#a-fee-bound-tried-in-the-vm). The question on this repository is [issue 1](https://github.com/STP-KAS/kaspa-ots-note/issues/1). It remains the only ping. **A** for the Direct probe and for the patched runs. **A** for Receipt and Credit on the unmodified script: [18 attempt 2](attempts/2026-12-08/18/2.md) paid the same 40,000,000 sompi allowance to an ordinary output. The redirect fee was 50,000,000 sompi, the honest fee was 90,000,000 sompi, and the vault input's signature script matched. **A** for the same two modes on the patched script: [18 attempt 3](attempts/2026-12-08/18/3.md). A 5,000,000 sompi fee failed the vault script. A 50,000,000 sompi fee verified. A fee of 40,000,000 sompi, equal to the allowance and to the side output, also verified. [18 attempt 4](attempts/2026-12-08/18/4.md). The line was removed afterward. **C** for wanting the line upstream. KOC1 has no spare amount. It signs both output values. **A** for that reading of `contracts/chain_vault.ag`. On the sighash of those amounts, `ALL` moves when the allowance output is dropped into the fee, and `ALL` and `ALL|ANYONECANPAY` move when the allowance is added onto the payment. `NONE` stays for both. `ANYONECANPAY` stays when the sponsor outpoint changes. [18 attempt 9](attempts/2026-12-08/18/9.md). **A** for that local hash.

## 5. Twenty-six is the empty-block cap

**What.** One self-funded direct payment has transient mass 38,120, compute mass 12,060, and, on the live amounts, storage mass 8,602. Twenty-six sum to transient 991,120. A twenty-seventh copy crosses the transient limit of 1,000,000 and was not submitted. On 4 December, after the mempool had drained, chain block `15f942996d4177da1eb383267bd3bd3b3ed7c3b1b0ff5512d8644834b0f08c8b` held all twenty-six beside the coinbase. The fixture table's storage for the same shape is 1,011. Transient mass still binds, so the normalized mass is 19,060 at rate 22,201 and at rate 500. On a 70,000,000 sompi coin the SDK rate peaks at 4,338.

With the mempool at 7, the first bodies kept 26 payments at rate 22,201. With the mempool at 0, and 20 payments at each rate, the first chain body kept all 20 high-rate payments and then 6 low-rate payments. The other 14 sat in the next chain body. Those bodies were not compute-full.

**Why.** The number in the post is this empty-block sum, and the live node met it. A crowded mempool is a different limit. One of these payments was accepted while the sensor lanes were up. The block that accepted it had already summed compute mass 498,568 across its own 308 transactions. `sim/pack.mjs` is a local model of that packing. The chain bodies are the measurement.

**How.** [4 December 19 attempt 1](attempts/2026-12-04/19/1.md), [18 attempt 2](attempts/2026-12-04/18/2.md), [8 December 15 attempt 1](attempts/2026-12-08/15/1.md), and [16 attempt 9](attempts/2026-12-08/16/9.md). **A** for the bodies and the masses. **B** for mainnet cost, and for the packer.

## 6. One payment sits near the script budget

**What.** Budget 18 allows 189,999 script units. The metered direct payment used 182,607. The receipt payment used 184,441, and the receipt payment whose guard is the zero-word link used 184,641. The credit sender used 182,724. The redeem script is 7,073 bytes. A signature whose digits sum to 480 executes 480 BLAKE3 hashes of 32 bytes. The two vault inputs in section 3, 182,585 and 182,636, sit in the band [16 attempt 11](attempts/2026-12-08/16/11.md) printed for thirty-two fixture payments, 182,423 through 182,815.

**Why.** The script prototype spends almost one full budget on one input, and the block spends its transient budget at twenty-six of those inputs. On 6 December he said a native embedding had measured about 16 times faster verification than the script path, and that the shape he was describing was about 100 signatures per block. **B** for those two sentences. This desk did not re-time them. **C** for using either figure as a capacity this desk has run.

**How.** [16 attempt 12](attempts/2026-12-08/16/12.md), [16 attempt 21](attempts/2026-12-08/16/21.md), [16 attempt 22](attempts/2026-12-08/16/22.md), and [16 attempt 23](attempts/2026-12-08/16/23.md). The native sentences are in [PQ.md](PQ.md). The branch prices on this same meter are [18 attempt 8](attempts/2026-12-08/18/8.md) and section 9.

## 7. The compiled script matches the authored pay

**What.** On the local direct payment, the executed checks are the checks in `pay` and `native_spend`. The version is 1. Lock time, gas, and payload length are 0. The sequence is compared with an 8-byte zero. The subnet id is compared after a substr whose visible push is 20. The covenant id is required unequal to a zero word, the previous word unequal to a zero word, and the previous word unequal to the guard. Mode 0 takes the direct side: one is added to the authorized output index, that output's covenant id is a zero word, its script is the destination, and its amount is the payment. The credit side compares a word with 2 and does not run on this payment. The link check hashes the tag `KOC1/link`, the previous word, and the payer key. The 24-byte body, which ends in `OpVerify`, is the zero-word link. A direct continuation still carries Receipt's template hash in the state slot.

**Why.** He asked for eyes on the Argent scripts. The compiler emitted this contract. The hour-16 pages are the log of that check.

**How.** [16 attempts 13 through 38](attempts/INDEX.md#8-december). Where the engine was run, the opcode charger matched `used_script_units`. Attempts 33 through 38 read the redeem bytes and did not run the engine again. **A.**

## 8. A deposit carries no owner signature

**What.** Anyone may add KAS above the vault's minimum. The owner signs when paying out. On TN10, an inbox sweep of 100,000,001 sompi was included, and that transaction has no owner transcript. The same node rejected a one-sompi short credit, a second inbox input, a continuation of 59,000,000 sompi, and a continuation whose guard was the previous guard. A second sweep added a 20,000,000 sompi deposit plus an 80,000,000 sompi supplement. The kept sweep's masses were compute 9,481, transient 30,604, and storage 0.

**Why.** The reusable address is the part of this prototype a person would use. Sections 1 through 3 are about the pay-out. A deposit does not burn a pay witness that is still current for that guard. That is why restoring the guard, or failing to broadcast, leaves the authorization in place.

**How.** [21 attempt 2](attempts/2026-12-03/21/2.md). **A** for that sweep and those rejects. The later inbox builder at `d04d0fd` uses Argent's unbound-actor path. The published inbox address still matched, and the contract blob did not change. [12 attempt 1](attempts/2026-12-08/12/1.md). **A** for the blob and the address check. The two requires that let a later script keep the same id are in section 9. A zero-value coin of that id, carrying a different script, satisfies the sweep's copy. The original script does not. [19 attempt 2](attempts/2026-12-08/19/2.md). A coin of 1,000,000 sompi satisfies the same copy when the output adds the deposit on top of the coin. An output equal to the deposit alone fails the increase. kaspad 2.1.0 isolation rejects an output of value 0 before a script runs. [19 attempt 3](attempts/2026-12-08/19/3.md).

## 9. A handoff hash binds the outpoint. A native check is a larger script bill

**What.** A desk proposal for an open lineage, read on 8 December 2026, would let a vault entry hand its covenant id to a script chosen at spend time. The example hash is the tag `KOC1/upgrade`, a 32-byte salt, the outpoint transaction id, the index as 8 bytes, and the successor scriptPubKey. That hash is the digit string `recover_key` checks. The pay path's digit string is `blake3` of `KOC2/msg`, its salt, and the KOC2 intent.

On a fixture seed of 32 bytes of `0x71`, the example hash reached a nibble sum of 480 at trial 22. The endpoint arithmetic returned the public key. The preimage is 118 bytes for a 34-byte script. Changing the transaction id, the index, the endianness of the index, a 4-byte index, or the script made that proof fail. Appending an 8-byte amount made it fail. Hashing the 118 bytes again produced the same digest. The zero word as predecessor did not match this guard. The guard check in the example is `KOC1/link` of the predecessor and the recovered key.

`SigningKey::sign` and `SigningKey::sign_v2` of that same preimage each verified in their own domain. Neither proof recovered the key from the example hash. A KOC2 pay of the same seed verified with `verify_v2`. Its proof failed the example recovery, and the example proof failed `verify` and `verify_v2` on the pay transcript. The pay transcript does not contain this fixture's transaction id. `from_seed` produced all four uses of the seed. The proposal says the wallet reserves the old key across pay and upgrade. This library signed both shapes.

`contracts/deposit_inbox.ag` at `1ceab424` requires input 1's covenant id to equal the stored vault id, and the authorized output's script to equal input 1's script. It does not compare a template hash. The published sweep in section 8 already carries no owner transcript. This pass did not build a successor script and did not re-run that sweep.

The branch [`pq-checksig`](https://github.com/RossKU/rusty-kaspa/tree/pq-checksig) at `10b0db87` adds `OpCheckSigPq` at `0xdb`, `OpCheckSigPqVerify` at `0xdc`, `OpCheckMultiSigPq` at `0xdd`, and `OpCheckMultiSigPqVerify` at `0xde`. Each signs the same signature hash as `OpCheckSig`. `pq_signatures_activation` is `ForkActivation::never()` on mainnet, testnet, simnet, and devnet in that commit. The execute path returns `InvalidOpcode` while the flag is off. This desk did not replace kaspad and did not ask the node to run the opcodes.

On this clone's `kaspa-consensus-core` 2.1.0, one gram is 100 script units and one Schnorr equivalent is 100,000 script units. Budget 18 allows 189,999. The branch prices a stateful SHRINCS check at 8 equivalents: 800,000 script units, budget 80. Stateless SHRINCS is 24, SLH-DSA-SHA2-128s is 34, SLH-DSA-SHA2-128-24 is 5, and SLH-DSA-SHAKE-192f is 421. The block compute limit in that crate is 500,000 grams. If the check is the only compute, those prices are 62, 20, 14, 100, and 1 per block. The measured ladder, 182,607 script units, is 1,826 grams and a remainder of 7, and it still fits budget 18. The published self-funded payment's compute mass is 12,060 for the whole transaction. Eight thousand grams sits above the vault input's script grams and below that whole-transaction figure.

A KOC signature is 2,080 bytes. The branch's SHRINCS lengths are 5,777 for the stateless indicator and 548 through 4,619 for the others. None of the 256 indicator lengths is 2,080 or 2,081. A SHRINCS public key is 48 bytes. This public key is 32. The branch's stateful sum is 32 digits to 240. KOC sums 64 digits to 480. This pass did not run that verifier.

**Why.** Section 1's pay transcript leaves the outpoint out, so a restored guard revives a witness. This example puts the outpoint and the successor script in, and leaves the amount to a script require. KOC1 signs the outpoint and both amounts. The example is a third transcript, and the published signer does not produce it. The inbox already follows the id and the script it is spending. A native opcode on that branch is a different verifier, gated off, and its consensus bill for one stateful check is larger than the script ladder's bill. Section 5's cap of twenty-six remains the transient mass of the script payment. The figures 62 and 100 are divisions of the branch's prices by the block compute limit. They are not a block this desk packed.

**How.** [18 attempt 8](attempts/2026-12-08/18/8.md). The proposal was read locally and was not compiled. The branch files are `crypto/txscript/src/pq_signatures/tags.rs`, `crypto/txscript/src/pq_signatures/shrincs.rs`, `crypto/txscript/src/opcodes/mod.rs`, and `consensus/core/src/config/params.rs` at `10b0db87`. **A** for the fixture run and for the arithmetic on this crate's meter. **A** for the activation lines and the length anchors in those files. **B** for the prices as that branch states them. **C** for a packed capacity, and for a migrated inbox this desk has not executed. The same proposal, drawn as an account that keeps its id while a controller at input 1 names the next script on output 0, is section 10.

## 10. The controller's SINGLE flag leaves the successor unsigned

**What.** The engine this vault links already has six signature-hash flags. `OpCheckSig` takes the flag from the last byte of the signature and hashes inside the opcode. The message is not a stack item. There is no `OpSigHash` and no opcode named `OpTxId`. `OpOutpointTxId` is present. On a two-input fixture, input 0's `ALL` hash differs from input 1's, so a signature hash is per input and a transaction id is not.

A transaction id moves when an outpoint, a sequence, an output, a payload, or a covenant binding changes. It stays when the spent amount, the signature script, the storage mass, or the compute budget changes. Every flag moves when the spent amount changes. `NONE` stays when an output changes. `SINGLE` on input 1 signs output 1. On the one-input payment shape, that leaves the payment unsigned and signs the continuation. `ALL|ANYONECANPAY` stays when the sponsor outpoint changes, and it moves when the allowance is added onto the payment. Dropping the allowance output into the fee moves `ALL` and leaves `NONE`.

The public diagram of the same open-lineage file draws a different shape. Input 0 is account A. Input 1 is controller C1. Output 0 is account A naming C2. The account id, the receive address, and the assets stay, and nothing is re-sent. C2 was opened and verified first. Guy Fawkes wrote that this is user-land, Argent, and native scripting. Sutton wrote that the coming effort should stay on the covenant tooling already in hand and only add the post-quantum changes. This desk does not have the prototype he asked about.

On a fixture with those indexes, and with output 0 bound to the account input so the covenant id can stay, the controller's `SINGLE` stays when the successor script changes. The account input's `SINGLE` moves. `ALL` and `ALL|ANYONECANPAY` on the controller move. `ANYONECANPAY` stays when the account outpoint changes. A one-sompi change of the output value moves the transaction id and `ALL`, and it leaves the controller's `SINGLE` and `NONE` unchanged. Moving the binding onto the controller moves the transaction id and `ALL`, and it leaves the controller's `SINGLE` unchanged. The example hash from section 9 signs one outpoint, the active input's, and the successor script. It leaves the amount to a script require. A later local run executed that require and the engine's continuation rule. Output 0 bound to the account input, with the account id the account input already holds, gives that input one authorized output at index 0. The controller input has zero. The same amounts compare equal. One sompi less leaves a false stack entry. Binding the output to the controller under the controller's id makes the controller the authorizer and replaces the id. Binding it to the controller under the account id fails context construction: that pair is not the expected genesis hash. The proposal was not compiled, and the transaction was not submitted.

**Why.** Section 4's allowance is an output the assembler places. `ALL` and `ALL|ANYONECANPAY` sign every output, so that placement changes those hashes, and a sponsor can still be replaced under `ANYONECANPAY`. A bare transaction id misses the spent amount, which is the other half of "nothing is re-sent." The drawn controller sits at input 1 and the only output sits at index 0, so `SINGLE` on the controller does not sign the script the account is being handed. `docs/spend.md` says the KOC1 profile supports neither arbitrary input sets nor native sighash modes. This drawing is outside that profile. The native post-quantum check in section 9 remains a different opcode, still switched off.

**How.** [18 attempt 9](attempts/2026-12-08/18/9.md). **A** for the printed bits and for the opcode bytes in `kaspa-txscript` 2.2.0. **A** for the diagram's words and the chat lines. **C** for which input would sign the example hash. [18 attempt 10](attempts/2026-12-08/18/10.md) ran the continuation rule and the value check. **A** for those script results. **C** for a controller check this account script does not contain. Both tests were removed. Nothing was broadcast.

## 11. The published pay shape rejects the drawn move

**What.** `contracts/chain_vault.ag` requires one input and two outputs. The drawn move is two inputs and one output. On that fixture the input-count require is a false stack entry, the output-count require is a false stack entry, and reading output 1's covenant id is an out-of-bounds error. The receive claim allows a second input only when its covenant id is zero, and it requires the output's covenant id to be zero. The drawn controller fails the first. The staying account output fails the second. An input with no covenant id passes the sponsor rule and fails a check for the controller's id.

The account amount equals the staying output. The controller amount does not. An output shrunk to the controller's 1,000,000 sompi passes the controller check and fails the account check. A second output of value 0 and a different script byte, bound under the same account id, still passes the account value check. The authorized-output count is then 2, and so is the covenant-output count of that id. An unbound extra output of 1 sompi also passes the value check and the authorized-count check. This pass did not ask consensus whether those amounts balance.

An id check accepts a different script under the same controller id. A script check accepts a different id under the same script bytes. When the controller entry already carries the account id, the controller can authorize the output, the output id is still the account id, and the account value check still passes. [18 attempt 10](attempts/2026-12-08/18/10.md) is the distinct-id case, where that controller has no authorized output.

**Why.** The drawing is not the published pay, and it is not the published claim. The value line from the open-lineage example protects the account balance only when it reads the account input. By itself it does not stop a second output that carries the same id. The count line does. A controller that already holds the account id is a second coin of that id, not a different covenant.

**How.** [19 attempt 1](attempts/2026-12-08/19/1.md). **A** for the script results and for the requires in the two contract files. **C** for a node accepting the unbound extra output. A later pass replaces the zero sibling with 1,000,000 sompi. The account value check still passes, and the script sums compare equal. [19 attempt 3](attempts/2026-12-08/19/3.md). The test was removed. Nothing was broadcast.

## 12. The inbox copies the coin it finds

**What.** A second coin that already carries the account id, with a different script, can authorize an output of the full account balance and a third script. The account input's authorized count is then not 1. The account amount still equals the output. The authorizer's own amount does not. A constructed coin of value 0 under that id can move to another script at value 0, and the id stays.

The inbox sweep requires the output script to equal the script of input 1, and the value increase to cover the deposit. On a fixture whose input 1 is that zero coin, script byte `0xb4`, those checks pass and the deposit sits on `0xb4`. The same output scripted as the original account byte fails the copy. One sompi less fails the increase. The sweep does not consult a template.

**Why.** Section 8's deposit carries no owner transcript. Section 9's inbox follows the id and the script it is spending. A second coin of the id is enough to choose that script. Section 11's value line, read against the account, does not stop this authorizer. The published pay entry is still a one-input script, and this fixture is not that entry.

**How.** [19 attempt 2](attempts/2026-12-08/19/2.md). **A** for the script results and for the inbox requires. The zero coin in that run was constructed. [19 attempt 3](attempts/2026-12-08/19/3.md) reads the isolation check that returns `TxOutZero` for any output of value 0, and runs the copy on a coin of 1,000,000 sompi. The test was removed. Nothing was broadcast.

## 13. A zero output fails before a script runs

**What.** On tag `v2.1.0`, `validate_tx_in_isolation` returns `TxOutZero` when any output value is 0. The coinbase checks do not skip that walk. The zero sibling in section 11 and the zero follow-up in section 12 are script results. They are not coins this node version can create.

The same sibling at 1,000,000 sompi keeps the account value check. The account's authorized count is 2. The controller, which holds a different id, has none. Output 1's id is the account id. The two input amounts sum to the two output amounts, 20,001,000,000 sompi, and the difference is 0. No output is 0.

The inbox copy onto that 1,000,000 sompi coin passes when the output is 1,001,000,000 sompi and the script byte matches. The original account script fails the copy. One sompi less fails the increase. An output equal to the 1,000,000,000 sompi deposit, which leaves out the coin already there, fails the increase.

**Why.** Section 12's copy was measured on a coin of value 0. The isolation rule closes that coin. The copy still holds on a coin the rule allows, and the increase then has to keep the coin's own sompi. Section 11's value line still ignores the extra output. The count line still sees it.

**How.** [19 attempt 3](attempts/2026-12-08/19/3.md). **A** for the script results and for the inbox requires. **B** for the isolation function at `01b532e8`. The local node reported version 2.1.0, synced, virtual DAA 644183104, and was not given the transaction. **C** for consensus conservation of the sibling. The storage mass of the 1,000,000 sompi sibling is section 14. The sum compare that accepts equal totals is there too. The test was removed.

## 14. Storage mass rejects the small sibling

**What.** On `TESTNET_PARAMS` in `kaspa-consensus-core` 2.1.0, the 1,000,000 sompi sibling from section 13 returns storage mass 3,999,404. The storage limit on that parameter set is 500,000. Each cell is a 34-byte script with a covenant id, plurality 2. The same shape first returns a mass of 500,000 at a sibling of 7,990,460 sompi. One sompi less returns 500,001. An unbound second output of 1,000,000 sompi, plurality 1, returns 999,404. The smallest such output whose mass is at most 500,000 is 1,997,615 sompi. The inbox copy of that 1,000,000 sompi coin, output 1,001,000,000, returns storage mass 0. The block sums committed storage and rejects a sum greater than 500,000. The context check requires the commitment to equal the calculated mass. The output-value check rejects a transaction only when the input sum is strictly below the output sum. These fixtures have equal sums.

**Why.** Section 13's value line and the script sum both accept the small sibling. The mass rule prices a small covenant output by the square of its plurality over its amount. A second coin of the account id, funded at 1,000,000 sompi, does not fit the storage limit. The deposit copy onto a coin that already exists does not open that second output, and its storage mass on these amounts is 0.

**How.** [19 attempt 4](attempts/2026-12-08/19/4.md) and [19 attempt 5](attempts/2026-12-08/19/5.md). **A** for the calculator results. **B** for the limit, the parameter, the relaxed-path cases, the body compare, the commitment check, and the sum compare. **C** for a mempool rule, which was not read. The tests were removed. Nothing was broadcast.

## Beside the vault

**Recovery is still a design note.** `origin/master` at `d04d0fd` has the same Vault and inbox contract blobs as `1ceab424`. `docs/wallet.md` still says that if a signed transaction becomes permanently unusable, this profile has no skip or recovery branch. The paragraph added there describes a separately derived preimage, one transition that keeps the full balance and advances to a precommitted guard, a fee paid by an external input, a restored wallet submitting that preimage again, and a previously signed payment that can still confirm first. No contract file contains that transition. [12 attempt 1](attempts/2026-12-08/12/1.md) and [16 attempt 10](attempts/2026-12-08/16/10.md). **A** for the words and for the absence. This desk did not implement it.

**The hash queue is a different mechanism.** In the model, a window of six stays inside `2N+2`. A window of five breaks at step 551. The queue commits to a history of adds and removes. It does not check a one-time key. This vault does not commit the UTXO set. [PQ.md](PQ.md) and [8 December attempt 1](attempts/2026-12-08/1.md). **A** for the model runs. The queue, the handoff hash, and the native opcode stay three readings. The six flags in section 10 are the messages `OpCheckSig` already hashes. `recover_key` does not consume them.

## Still open

The file lock and the fail-closed reservation were run. Power was not cut, so a Windows crash in the middle of that write stays **B**. The minimum and maximum digit bags were priced on [16 attempt 12](attempts/2026-12-08/16/12.md) and were not executed. A one-copy ladder was not compiled, and this page states no capacity for one. The recovery preimage was not derived. No mainnet transaction was sent. No second issue was opened. Upstream has no comment, issue, or pull request from this desk.

A later pass is worth logging when it changes one of the fourteen readings. The script match in section 7 is already logged. The handoff example was not compiled, and the native post-quantum opcodes were not executed. The drawn two-input move was hashed, and its continuation, value, and published-shape opcodes were run locally. It was not submitted. The inbox copy was run on a constructed zero coin and on a constructed coin of 1,000,000 sompi. Neither coin was created by a node. The isolation function was read and was not invoked by a submitted transaction. The storage mass of the 1,000,000 sompi sibling was calculated, and the node was not given that transaction. The sum compare was read. These fixtures sit on its passing side. The function was not called. The mempool rule was not read. `OpSigHash` was not added. The prototype named in that thread was not among the files this desk has.

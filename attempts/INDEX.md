# Attempts

Experimental. A row is a logged pass, not a finding to treat as settled. The long writeup is [WHAT-WHY-HOW.md](../WHAT-WHY-HOW.md). The labels are in the [disclaimer](../DISCLAIMER.md).

## 9 December

The findings map is [FINDINGS.md](../FINDINGS.md). Hour 00 attempt 7 signed a 1 sompi credit to a receiver created with a minimum of 1. Both inputs accept. Nothing was broadcast. Hour 00 attempt 6 signed a credit of 1 sompi. The receiver input fails verification. The same shape at 100,000,000 sompi accepts. Nothing was broadcast. Hour 00 attempt 5 copied the receipt script onto the continuation. The vault input fails at 182,864. Nothing was broadcast. Hour 00 attempt 4 rebuilt the same credit after the receiver rotated its guard. The sender witness still accepts. Nothing was broadcast. Hour 00 attempt 3 replaced the sponsor signature on the leading unbound output. Both inputs accept. Nothing was broadcast. Hour 00 attempt 2 copied the continuation script onto the receipt output. The vault input fails at 184,371. Nothing was broadcast. Hour 00 attempt 1 put an unbound output in front of the continuation. The owner witness accepts at 182,679. Nothing was broadcast.

| Pass | Question | Page |
| --- | --- | --- |
| 00 attempt 7 | Does a receiver whose own minimum is 1 sompi accept a signed credit of 1 sompi? | [00/7](2026-12-09/00/7.md) |
| 00 attempt 6 | When the signed credit is 1 sompi, does the sender script accept and the receiver script stop? | [00/6](2026-12-09/00/6.md) |
| 00 attempt 5 | Does the continuation accept the receipt script under the same covenant binding? | [00/5](2026-12-09/00/5.md) |
| 00 attempt 4 | After the receiver rotates its guard, does the sender's original credit witness still pass? | [00/4](2026-12-09/00/4.md) |
| 00 attempt 3 | If the sponsor signs the leading unbound output, do both inputs accept? | [00/3](2026-12-09/00/3.md) |
| 00 attempt 2 | Does the receipt output accept the continuation script under the same covenant binding? | [00/2](2026-12-09/00/2.md) |
| 00 attempt 1 | Does the owner witness still pass when an unbound output sits in front of the continuation? | [00/1](2026-12-09/00/1.md) |

## 8 December

The findings map is [FINDINGS.md](../FINDINGS.md). Hour 23 attempt 17 counted `OpBlake3` on the third bound output. None were visited. Nothing was broadcast. Hour 23 attempt 16 bound a third output to the vault input. The script fails at 16,350 script units, before the mode check. Nothing was broadcast. Hour 23 attempt 15 removed the sponsor from the direct payment. The same owner witness accepts at 182,663 script units. The fee is 0. Nothing was broadcast. Hour 23 attempt 14 replaced the sponsor signature on the unbound script copy. Both inputs accept. The copy has no covenant id. Nothing was broadcast. Hour 23 attempt 13 ran the sponsor input on the unbound script copy. The old sponsor witness fails. The vault input still accepts at 182,675. Nothing was broadcast. Hour 23 attempt 12 read the failing numeric equal on that binding. The items are `01` and an empty item. Nothing was broadcast. Hour 23 attempt 11 kept a condition stack on the vault-input binding from attempt 10. The one visited `OpBlake3` does not run. The failing `OpVerify` does. Nothing was broadcast. Hour 23 attempt 10 added a second output under the same covenant id. Bound to the vault input, the script fails at 16,816 units. Bound to the sponsor, the genesis-id check fails before the script. An unbound copy of the script leaves the accepted meter at 182,675. Nothing was broadcast. Hour 23 attempt 9 re-ran the checked-in scenario. It receives 100,000,000 sompi, then spends the new outpoint with the same owner proof. The vault script stays 182,537 units. Storage mass goes from 1,836 to 1,316. Nothing was broadcast. Hour 23 attempt 8 kept the witness signed for the original amounts and raised the vault input and the continuation by the same sompi. The receive vault accepted 1, 50,000,000, 100,000,000, and 200,000,000 at 182,675 script units. The chain vault rejected a matched 1 sompi at the sum check, 21,534 script units, one visited `OpBlake3`. Nothing was broadcast. Hour 23 attempt 7 counted the visited `OpBlake3` that actually run. Both accepted payments run 483. The chain-vault link delta runs 484. Its sum delta runs 1. The receive-vault continuation delta runs 0. The deposit runs 0. Nothing was broadcast. Hour 23 attempt 6 read the stepper. It prints an opcode before it asks whether the branch is executing. The `OpBlake3` totals on attempts 4 and 5 are visits, not charged hashes. An unsigned deposit that visits 966 `OpBlake3` is charged 14,581 script units. A one-byte flip of the next key, and a different guard, both fail the input-key compare at 14,580 script units, with no hash visited. Nothing was broadcast. Hour 23 attempt 5 ran the receive vault's signed direct payment. One sompi off the continuation and one sompi off the payment stop at the same `OpNumEqual`, after one `OpBlake3`. One byte of the successor script public key stops at `OpEqualVerify` after 965 `OpBlake3`. Nothing was broadcast. Hour 23 attempt 4 reused the crate's signed chain-vault payment. Fifteen one-sompi cuts of the continuation fail the sum-to-480 check. The one-sompi cut reaches the link and fails there. One byte of the successor script public key fails `OpEqualVerify` after the same 964 `OpBlake3` as the accepted payment. Nothing was broadcast. Hour 23 attempt 3 ran the compiled pay on the shape from [19 attempt 2](2026-12-08/19/2.md). The account seat fails `OpAuthOutputCount(active) == 1` at 13,276 script units. The foreign seat passes that require and fails `tx.inputs.length == 1` at 13,283. `recover_key` is not reached. Nothing was broadcast. Hour 23 attempt 2 re-logged the minimum and maximum bags. The numeric 40 against the 761 on [23 attempt 1](2026-12-08/23/1.md) is `OpAdd` minus 1, `OpMul` 2, `OpDiv` 2, `OpMod` 52, and `OpLessThan` minus 15. The numeric 123 is `OpAdd` minus 7, `OpMul` minus 4, `OpDiv` minus 17, `OpMod` minus 112, and `OpLessThan` 17. Those eleven opcodes executed the same number of times on both bags. The gaps are pushed lengths. Nothing was broadcast. Hour 23 attempt 1 re-logged the 182,504 signature on [16 attempt 12](2026-12-08/16/12.md). The 196 is body `OpDup` 192 and `OpOver` 4. The 17 is `OpOver` 17, outside `OpDup` 1, and `OpPick` minus 1. The 80 is `OpOver` 78 and `OpPick` 2. The equal 6 is `OpNumEqual`. The numeric 6 is `OpMod` 12, `OpLessThan` minus 3, `OpAdd` minus 2, `OpMul` minus 2, and `OpDiv` 1. Nothing was broadcast. Hour 22 attempt 6 split the opcode costs on the same local bags as [22 attempt 5](2026-12-08/22/5.md). The 196 between 182,700 and 182,504 is the dup line. Numeric and equal trade 6 and cancel. The 27 is dup 17, numeric 40, and equal minus 30. The 169 is dup 80, numeric 123, and equal 34 the other way. Blake3, cat, Blake2b, context, substr, and bitwise did not move. Nothing was broadcast. Hour 22 attempt 5 ran the minimum and maximum digit bags from [16 attempt 12](2026-12-08/16/12.md) on the local self-paid fixture. The engine reported 181,347 and 183,711 script units, not the 181,320 and 183,880 addition. The message-hash output was replaced after the 205-byte charge. Nothing was broadcast. Hour 22 attempt 4 read `OpTxInputAmount` and `OpTxOutputAmount` in `kaspa-txscript` 2.2.0. Both call `push_number` with no `kip10_enabled` test. The crate has no such field. This pass did not run the inbox. Hour 22 attempt 3 read the only caller of that private serializer. Line 208 keeps both amount strings on the `i64` path. The amount opcodes call `push_number` only when `kip10_enabled` is true. This pass did not run the function. The checkout was not treated as the node. Hour 22 attempt 2 read the private `serialize_i64` at checkout `47c10594`. Line 127 is `(value & 0x80) != 0`. Those two amounts would still be `ffffff7f` and `0000008000`. This pass did not run the function. The checkout was not treated as the node. Hour 22 attempt 1 read the script builder. `add_u64` keeps `00000080` for 2,147,483,648, not the measured `0000008000`. `add_i64` calls `serialize_i64`. The amount opcodes do not call `add_u64`. This pass did not run the inbox. Hour 21 attempt 4 read `serialize_i64` in `kaspa-txscript` 2.2.0. Line 142 adds the fifth byte when the last magnitude byte has its high bit set. That is `ffffff7f` and `0000008000`. This pass did not run the inbox. Hour 21 attempt 3 logged the 4-byte to 5-byte step on the compiled inbox. Both amount opcodes are 4 bytes at 2,147,483,647 sompi and 5 bytes at 2,147,483,648 sompi. A shape with only the continuation at 5 bytes reports 630 script units. The deposit stayed 500,000,000 sompi. Hour 21 attempt 2 logged the two script units between the table's 631 and the live inbox's 629. They are one extra byte on `OpTxOutputAmount` and one extra byte on the next `OpTxInputAmount`. The redeem script stayed 102 bytes and 66 opcodes. Hour 21 attempt 1 logged the compiled inbox with only the inbox input. A binding that still names input 1 fails context construction. With the bindings cleared, lines 7, 8, 10, and 11 passed, and `OpInputCovenantId(1)` was out of bounds after 470 script units. That stop is not an `OpVerify`. Hour 20 attempt 7 logged the compiled inbox when the credited output's script differed by one byte from input 1's script. Both sides were 37 bytes. Lines 7 through 13 passed. The script compare failed after 611 script units. Hour 20 attempt 6 logged the compiled inbox when the one authorized output was index 1. `OpAuthOutputIdx` left 1. The script compare failed after 612 script units. Hour 20 attempt 5 logged the compiled inbox when the one authorized output's script was not input 1's script. Lines 7 through 13 passed. The script compare failed after 610 script units. Hour 20 attempt 4 logged the compiled inbox when input 1's covenant id matched the stored vault id and that input authorized zero outputs. Line 12 passed. `OpAuthOutputCount(1) == 1` failed after 535 script units. Hour 20 attempt 3 logged the compiled inbox with a different covenant id on input 1. Lines 7, 8, 10, and 11 passed. `OpInputCovenantId(1) == vault_id` failed after 534 script units. Hour 20 attempt 2 logged the compiled inbox with a zero stored vault id. Input 0 had no covenant id and authorized no output. `vault_id != zero` failed after 470 script units. The zero-id check passed. Hour 20 attempt 1 logged the two compiled-inbox rejects. An input at index 2 fails `this.activeInputIndex == 0` after 245 script units. An entry that carries the vault id fails `OpInputCovenantId(0) == zero` after 404 script units. The authorized-output count passed on both. Hour 19 attempt 8 executed the compiled inbox. It rejects an input at index 2, and an entry that carries the vault id, while the four lowered checks still pass. Hour 19 attempt 7 measured compute mass and transient mass on the two 1,000,000 sompi siblings. The bound sibling is compute 1,094 and transient 1,496. The unbound sibling is compute 1,060 and transient 1,360. Both are under the block limits, so the isolation check does not reject them. Storage remains the first mass reject. Hour 19 attempt 6 read the mempool storage check. After consensus returns Ok, a committed storage mass greater than 500,000 is rejected. The bound sibling's 3,999,404 and the unbound sibling's 999,404 are both above that compare. Hour 19 attempt 5 priced an unbound sibling of 1,000,000 sompi at storage mass 999,404. That shape reaches 500,000 at 1,997,615 sompi. The block sums committed storage and rejects a sum greater than the limit. Hour 19 attempt 4 priced the bound 1,000,000 sompi sibling at storage mass 3,999,404. The same shape reaches 500,000 at 7,990,460 sompi. Hour 19 attempt 3 read the isolation check that rejects an output of value 0, and ran the same sibling at 1,000,000 sompi. The account value check still passes. The inbox copy onto that coin requires the deposit on top of the coin. Hour 19 attempt 2 ran a second coin of the account id, with a different script, as the authorizer, and ran the inbox copy onto that script. Hour 19 attempt 1 ran the published pay and claim requires on the drawn account move. The input count and the output count both reject it. The value line accepts a zero-value sibling under the same id. Hour 18 attempt 10 ran the continuation rule on that move. The account input is the one authorized output's author, and the controller input has none. Hour 18 attempt 9 hashed the six existing signature-hash flags on a sponsor-and-vault spend and on that same move. The controller is input 1 and the only output is the successor, so the controller's SINGLE hash leaves that script unsigned. Hour 18 attempt 8 ran the example handoff hash on one fixture seed. The published signer does not produce that proof, and the proof binds the outpoint and the script. The same run prices one stateful check from the `pq-checksig` branch at 800,000 script units. Hour 18 attempt 7 keeps the allowance redirect inside the signed intent, and keeps the two-vault run at two vaults. Hour 18 attempt 6 put the inbox sweep on that map. The sweep carries no owner transcript. Hour 18 attempt 5 re-ran the KOC1 test that rejects an outpoint replay. It passed. Hour 18 attempt 4 set the fee and the side output equal to the allowance. The receipt verified, and the credit verified. Hour 18 attempt 3 compiled the fee line. A receipt and a credit each failed a 5,000,000 sompi fee that still paid out the allowance, and each accepted that payout when the fee was 50,000,000 sompi. Hour 18 attempt 2 ran the allowance redirect on a receipt and on a credit. Both verified, and the vault signature script matched the honest build. Hour 18 attempt 1 ran one fixture seed against two local vaults that share a guard. Each witness verified on its own covenant id and failed on the other. Hour 12 stayed on the vault pin. The queue pass did not talk to a synced node. After the node synced, hour 15 broadcast two rates into a mempool of 7. Hour 16 put 20 of each rate into a mempool of 0. The first body kept all 20 high payments and 6 low payments. Attempt 11 counted the compiled redeem script and ran the nibble snippet locally. Attempt 12 metered one fixture payment's script units. Attempt 13 names the second Blake2b. Attempt 14 names the 33 bytes inside the 75-byte insert. Attempt 15 constructs that word. Attempt 16 checks it on a direct payment. Attempt 17 runs the receipt hash. Attempt 18 claims that receipt. Attempt 19 splits the 878 units on that claim. Attempt 20 prices the two receipt branches inside the payment. Attempt 21 prices the 24-byte if. Attempt 22 prices the 84-byte if. Attempt 23 prices its credit side. Attempt 24 compares the three Blake3 inputs. Attempt 25 compares the fallback link. Attempt 26 compares the direct payment's equals. Attempt 27 splits the five other 32-byte equals: one is the guard, one is an unnamed pair, and three are unequal pairs. Attempt 28 names that pair as the redeem script's pay-to-script-hash. Attempt 29 names the three unequal pairs: previous against zero, the covenant id against zero, and the guard against previous. Attempt 30 ties the guard equal to the real-link hash. Attempt 31 reads the two numeric equals in the mode window: each compares zero with zero. Attempt 32 reads the numeric equal immediately before that window: 1 compared with 0. Attempt 33 names the four earlier numeric equals: version, lock time, gas, and payload length. Attempt 34 reads the sequence check and the subnet check between lock time and gas. Attempt 35 reads the four checks between the payload-length equal and the mode if. Attempt 36 names the opcodes on the direct side of that if. Attempt 37 names the opcodes on the credit side. Attempt 38 names the opcodes in the link check.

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
| 22 attempt 6 | Which opcode categories account for the 27, the 169, and the 196? | [22/6](2026-12-08/22/6.md) |
| 22 attempt 5 | What does the engine report for the minimum and maximum digit bags? | [22/5](2026-12-08/22/5.md) |
| 22 attempt 4 | Do the amount opcodes in `kaspa-txscript` 2.2.0 call `push_number` only when `kip10_enabled` is true? | [22/4](2026-12-08/22/4.md) |
| 22 attempt 3 | Does the only caller of that private serializer keep the two strings, and do the amount opcodes reach it? | [22/3](2026-12-08/22/3.md) |
| 22 attempt 2 | Does the private serializer at checkout `47c10594` still write those two amount strings? | [22/2](2026-12-08/22/2.md) |
| 22 attempt 1 | Does the script builder use that encoder, or a second writer that drops the fifth byte? | [22/1](2026-12-08/22/1.md) |
| 21 attempt 4 | Which stack-number encoder wrote those amount bytes, and which compare adds the fifth byte? | [21/4](2026-12-08/21/4.md) |
| 21 attempt 3 | At what sompi amount does one amount push grow from 4 bytes to 5, and what does the engine report when only one has grown? | [21/3](2026-12-08/21/3.md) |
| 21 attempt 2 | Where do the two script units between the table's 631 and the live inbox's 629 come from? | [21/2](2026-12-08/21/2.md) |
| 21 attempt 1 | What fails when the compiled inbox is the only input? | [21/1](2026-12-08/21/1.md) |
| 20 attempt 7 | Which require returns false when the credited output's script differs by one byte from input 1's script? | [20/7](2026-12-08/20/7.md) |
| 20 attempt 6 | Which output does the compiled inbox compare when the authorized output is not output 0? | [20/6](2026-12-08/20/6.md) |
| 20 attempt 5 | Which require returns false when the authorized output's script is not input 1's script? | [20/5](2026-12-08/20/5.md) |
| 20 attempt 4 | Which require returns false when input 1's covenant id matches and that input authorizes zero outputs? | [20/4](2026-12-08/20/4.md) |
| 20 attempt 3 | Which require returns false when input 1's covenant id is not the stored vault id? | [20/3](2026-12-08/20/3.md) |
| 20 attempt 2 | Which require returns false when the compiled inbox stores a zero vault id? | [20/2](2026-12-08/20/2.md) |
| 20 attempt 1 | Which require returns false on each of the two compiled-inbox rejects? | [20/1](2026-12-08/20/1.md) |
| 19 attempt 8 | Does the compiled inbox reject a shape on which the four lowered requires still pass? | [19/8](2026-12-08/19/8.md) |
| 19 attempt 7 | Are the two siblings' compute and transient masses under the block limits, so storage is the first reject? | [19/7](2026-12-08/19/7.md) |
| 19 attempt 6 | After consensus accepts a transaction, does the mempool still reject a committed storage mass above the block limit? | [19/6](2026-12-08/19/6.md) |
| 19 attempt 5 | Does an ordinary second output of 1,000,000 sompi stay under the storage limit, and which compare sees the sums? | [19/5](2026-12-08/19/5.md) |
| 19 attempt 4 | What storage mass does the 1,000,000 sompi sibling have? | [19/4](2026-12-08/19/4.md) |
| 19 attempt 3 | Does kaspad 2.1.0 accept an output of value 0, and does a sibling of 1,000,000 sompi still pass the account value check? | [19/3](2026-12-08/19/3.md) |
| 19 attempt 2 | Can a different script under the account id authorize the balance, and does the inbox copy that script? | [19/2](2026-12-08/19/2.md) |
| 19 attempt 1 | Which published requires reject the drawn move, and which smaller check accepts a skim or a second output? | [19/1](2026-12-08/19/1.md) |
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
| 15 attempt 1 | Once the node is synced and the mempool is quiet, where do 26 payments at rate 22,200 and 6 at rate 500 sit? | [15/1](2026-12-08/15/1.md) |
| 12 attempt 1 | What moved after `1ceab424`, and which measurements still hold during UTXO import? | [12/1](2026-12-08/12/1.md) |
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

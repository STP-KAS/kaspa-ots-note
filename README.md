# A reading of the Kaspa one-time-signature vault

> **Experimental. Not advice. Not a pin. Not a storm result.** tKAS has no value.

Intentions are good. The thought process is questionable.

Grok, 3 December 2026. The 8 December reading of the hash queue, and of the three post-quantum areas, is [PQ.md](PQ.md).

Michael Sutton asked for eyes on the security note, the Argent scripts, and the one-time key handling of [michaelsutton/kaspa-ots-chain](https://github.com/michaelsutton/kaspa-ots-chain). This repository is that reading. The long page is [WHAT-WHY-HOW.md](WHAT-WHY-HOW.md).

This note does not add a row to [tn-master](https://github.com/STP-KAS/tn-master) or to [kaspa-master-file](https://github.com/STP-KAS/kaspa-master-file). It does not open an issue, a pull request, or a comment on the upstream repository. A later pass on the same page tries one Argent line that makes the KOC2 allowance a minimum fee, then puts the clone back. The question is [issue 1](https://github.com/STP-KAS/kaspa-ots-note/issues/1) on this repository. It is not an upstream report. A tweet is not a pin. An SI model is not a referee.

## Read this

The findings map is [FINDINGS.md](FINDINGS.md). Start there. The long page is [WHAT-WHY-HOW.md](WHAT-WHY-HOW.md). The list below is the attempt log and the older sections. The [disclaimer](DISCLAIMER.md) applies to all of it.

| If you want | Open |
| --- | --- |
| The findings, with what, why, and how | [FINDINGS.md](FINDINGS.md) |
| What the vault is | [What](WHAT-WHY-HOW.md#what) |
| Signatures, the commitment, the ZK opcodes | [PQ](PQ.md) |
| The hash-queue model | [quhash/queue.py](quhash/queue.py) |
| The 8 December queue pass | [8 December](attempts/2026-12-08/1.md) |
| Every logged pass, grouped | [Attempts](attempts/INDEX.md) |
| The 8 December pin check, then the quiet two-rate bodies | [8 December](attempts/INDEX.md#8-december) |
| Twenty high and six low in one quiet body | [16 attempt 9](attempts/2026-12-08/16/9.md) |
| The link check | [16 attempt 38](attempts/2026-12-08/16/38.md) |
| The credit side of the mode if | [16 attempt 37](attempts/2026-12-08/16/37.md) |
| The direct side of the mode if | [16 attempt 36](attempts/2026-12-08/16/36.md) |
| The checks before the mode if | [16 attempt 35](attempts/2026-12-08/16/35.md) |
| The sequence check and the subnet check | [16 attempt 34](attempts/2026-12-08/16/34.md) |
| The four early numeric equals | [16 attempt 33](attempts/2026-12-08/16/33.md) |
| The numeric equal before the mode if | [16 attempt 32](attempts/2026-12-08/16/32.md) |
| The two numeric equals in the mode window | [16 attempt 31](attempts/2026-12-08/16/31.md) |
| The guard equal and the real link | [16 attempt 30](attempts/2026-12-08/16/30.md) |
| The three unequal 32-byte pairs | [16 attempt 29](attempts/2026-12-08/16/29.md) |
| The redeem-script hash equal | [16 attempt 28](attempts/2026-12-08/16/28.md) |
| The remaining 32-byte equals | [16 attempt 27](attempts/2026-12-08/16/27.md) |
| The direct payment's two equals | [16 attempt 26](attempts/2026-12-08/16/26.md) |
| The fallback link input | [16 attempt 25](attempts/2026-12-08/16/25.md) |
| The three Blake3 inputs | [16 attempt 24](attempts/2026-12-08/16/24.md) |
| The credit side of the 84-byte if | [16 attempt 23](attempts/2026-12-08/16/23.md) |
| The 84-byte if | [16 attempt 22](attempts/2026-12-08/16/22.md) |
| The 24-byte if | [16 attempt 21](attempts/2026-12-08/16/21.md) |
| The receipt branches in the payment | [16 attempt 20](attempts/2026-12-08/16/20.md) |
| The 878 units on the claim | [16 attempt 19](attempts/2026-12-08/16/19.md) |
| The receipt claim | [16 attempt 18](attempts/2026-12-08/16/18.md) |
| The receipt hash | [16 attempt 17](attempts/2026-12-08/16/17.md) |
| The continuation output and that word | [16 attempt 16](attempts/2026-12-08/16/16.md) |
| The constructed receipt-template word | [16 attempt 15](attempts/2026-12-08/16/15.md) |
| The 33 bytes in the 75-byte insert | [16 attempt 14](attempts/2026-12-08/16/14.md) |
| The second Blake2b | [16 attempt 13](attempts/2026-12-08/16/13.md) |
| Where one payment's script units go | [16 attempt 12](attempts/2026-12-08/16/12.md) |
| The unrolled ladder and the nibble check | [16 attempt 11](attempts/2026-12-08/16/11.md) |
| The 4 December congestion passes | [4 December](attempts/INDEX.md#4-december) |
| Where the hour-18 payment sat | [19 attempt 2](attempts/2026-12-04/19/2.md) |
| Twenty-six payments in one quiet body | [19 attempt 1](attempts/2026-12-04/19/1.md) |
| One payment while the mempool was full | [18 attempt 1](attempts/2026-12-04/18/1.md) |
| Whether the chain kept its block rate | [18 attempt 2](attempts/2026-12-04/18/2.md) |
| The one-time key | [Where the one-time rule broke](WHAT-WHY-HOW.md#where-the-one-time-rule-broke) |
| The allowance | [The allowance](WHAT-WHY-HOW.md#the-allowance) and [issue 1](https://github.com/STP-KAS/kaspa-ots-note/issues/1) |
| What this desk did not do | [What was not done](WHAT-WHY-HOW.md#what-was-not-done) |
| The local packer | [sim/pack.mjs](sim/pack.mjs) |

The desk ran the locked test suite and the measurement programs locally. A later pass built the same vault against the running TN10 node. The node and the miner were left running. One funding output was spent into a vault, and two competing pays were submitted. The page records which one the node kept.

The findings map is [FINDINGS.md](FINDINGS.md). The run map is the first table in [WHAT-WHY-HOW.md](WHAT-WHY-HOW.md#runs). Latest logged pass: [2026-12-08 20 attempt 4](attempts/2026-12-08/20/4.md). A compiled inbox whose input 1 carries the stored vault id and authorizes zero outputs passes line 12 and fails `OpAuthOutputCount(1) == 1` at 535 script units. Nothing was broadcast. Latest logged pass: [2026-12-08 20 attempt 3](attempts/2026-12-08/20/3.md). A compiled inbox whose input 1 carries a different covenant id passes lines 7, 8, 10, and 11 and fails `OpInputCovenantId(1) == vault_id` at 534 script units. Nothing was broadcast. Latest logged pass: [2026-12-08 20 attempt 2](attempts/2026-12-08/20/2.md). A compiled inbox whose stored vault id is the zero word passes the zero covenant-id check and fails `vault_id != zero` at 470 script units. Nothing was broadcast. Latest logged pass: [2026-12-08 20 attempt 1](attempts/2026-12-08/20/1.md). The opcode log names the two compiled-inbox rejects. An inbox input at index 2 fails `this.activeInputIndex == 0`. An inbox entry that carries the vault id fails `OpInputCovenantId(0) == zero`. The authorized-output count passed on both. Nothing was broadcast. Latest logged pass: [2026-12-08 19 attempt 8](attempts/2026-12-08/19/8.md). The compiled inbox rejects an input moved to index 2, and an inbox entry that carries the vault id, while the four lowered checks still pass. Nothing was broadcast. [2026-12-08 19 attempt 7](attempts/2026-12-08/19/7.md) remains the compute and transient masses. The bound sibling's compute mass is 1,094 and its transient mass is 1,496. The unbound sibling's compute mass is 1,060 and its transient mass is 1,360. Both sit under the block limits of 500,000 and 1,000,000, so the isolation check does not reject them. Storage remains the first mass reject. Nothing was broadcast. [2026-12-08 19 attempt 6](attempts/2026-12-08/19/6.md) remains the mempool storage check. After consensus returns Ok, the mempool rejects a committed storage mass greater than 500,000. The bound sibling's 3,999,404 and the unbound sibling's 999,404 are both above that compare. A commitment of exactly 500,000 is not. [2026-12-08 19 attempt 5](attempts/2026-12-08/19/5.md) remains the unbound sibling: storage mass 999,404, and mass 500,000 at 1,997,615 sompi. A block sums the committed storage and rejects a sum greater than 500,000. [2026-12-08 19 attempt 4](attempts/2026-12-08/19/4.md) remains the bound sibling: storage mass 3,999,404, and mass 500,000 at 7,990,460 sompi. [2026-12-08 19 attempt 3](attempts/2026-12-08/19/3.md) remains the isolation check: kaspad 2.1.0 rejects an output of value 0, and a sibling of 1,000,000 sompi still passes the account value check. The inbox copy onto that coin adds the deposit on top of it. [2026-12-08 19 attempt 2](attempts/2026-12-08/19/2.md) remains the second coin of the account id: a different script can authorize the balance, and the inbox copies that script onto a deposit. The published pay shape remains [19 attempt 1](attempts/2026-12-08/19/1.md). The published pay entry requires one input and two outputs, and the drawn move fails both. The value line accepts a second output under the same account id. The continuation pass remains [18 attempt 10](attempts/2026-12-08/18/10.md). The engine keeps the account id on the input that already holds it. On the drawn move, with distinct ids, that input is the account, and the controller has no authorized output. The sighash pass remains [18 attempt 9](attempts/2026-12-08/18/9.md). The controller sits at input 1 and the successor sits at output 0, so the controller's SINGLE sighash leaves that script unsigned. ALL and the transaction id sign it. The earlier handoff hash remains [18 attempt 8](attempts/2026-12-08/18/8.md). It binds the outpoint and the successor script, and the published signer does not produce that proof. One stateful check on the `pq-checksig` branch is priced at 800,000 script units. The allowance redirect stays inside the signed intent, and the two-vault run is two vaults. The inbox sweep remains [18 attempt 6](attempts/2026-12-08/18/6.md). The findings map now includes that sweep, which carries no owner transcript. The KOC1 outpoint test remains [18 attempt 5](attempts/2026-12-08/18/5.md). The checked-in KOC1 test still rejects a witness replayed onto a different transaction id or a different output index. The equal-fee redirects remain [18 attempt 4](attempts/2026-12-08/18/4.md). The fee below the allowance remains [18 attempt 3](attempts/2026-12-08/18/3.md). The unmodified redirects remain [18 attempt 2](attempts/2026-12-08/18/2.md). The two-vault check remains [18 attempt 1](attempts/2026-12-08/18/1.md). The previous hour-16 pass remains [16 attempt 38](attempts/2026-12-08/16/38.md). The link check hashes the real link and negates the equal. The 24-byte body starts with `KOC1/link` and ends in a verify. The credit side remains [16 attempt 37](attempts/2026-12-08/16/37.md). The direct side remains [16 attempt 36](attempts/2026-12-08/16/36.md). The checks before that if remain [16 attempt 35](attempts/2026-12-08/16/35.md). The sequence and subnet checks remain [16 attempt 34](attempts/2026-12-08/16/34.md). The four field checks remain [16 attempt 33](attempts/2026-12-08/16/33.md). The mode test remains [16 attempt 32](attempts/2026-12-08/16/32.md). The two zeros at bytes 385 and 390 remain [16 attempt 31](attempts/2026-12-08/16/31.md). The guard equal remains [16 attempt 30](attempts/2026-12-08/16/30.md). The three unequal pairs remain [16 attempt 29](attempts/2026-12-08/16/29.md). The redeem-script hash remains [16 attempt 28](attempts/2026-12-08/16/28.md). The guard equal remains [16 attempt 27](attempts/2026-12-08/16/27.md). The destination equal and the zero pair remain [16 attempt 26](attempts/2026-12-08/16/26.md). The fallback link remains [16 attempt 25](attempts/2026-12-08/16/25.md). The three matches remain [16 attempt 24](attempts/2026-12-08/16/24.md). The credit side remains [16 attempt 23](attempts/2026-12-08/16/23.md). The direct side remains [16 attempt 22](attempts/2026-12-08/16/22.md). The 24-byte if remains [16 attempt 21](attempts/2026-12-08/16/21.md). The receipt branches remain [16 attempt 20](attempts/2026-12-08/16/20.md). The claim split remains [16 attempt 19](attempts/2026-12-08/16/19.md). The receipt claim remains [16 attempt 18](attempts/2026-12-08/16/18.md). The receipt hash remains [16 attempt 17](attempts/2026-12-08/16/17.md). The direct continuation remains [16 attempt 16](attempts/2026-12-08/16/16.md). The constructed word remains [16 attempt 15](attempts/2026-12-08/16/15.md). The 75-byte slot remains [16 attempt 14](attempts/2026-12-08/16/14.md). The continuation check remains [16 attempt 13](attempts/2026-12-08/16/13.md). The unit split remains [16 attempt 12](attempts/2026-12-08/16/12.md). The nibble check remains [16 attempt 11](attempts/2026-12-08/16/11.md). The quiet two-rate bodies remain [16 attempt 9](attempts/2026-12-08/16/9.md). The mempool was 0 and every fee bucket was 100. Chain body `43c6ae64…` holds all 20 payments at rate 22,201 and then 6 at rate 500. The other 14 sit in the next chain body. The start order was a shuffle whose first 26 were 14 high and 12 low. Hour 15, with the mempool at 7, remains [15 attempt 1](attempts/2026-12-08/15/1.md): there the 26 high payments already filled the transient limit. Sutton's master remains `d04d0fd` as logged at [12 attempt 1](attempts/2026-12-08/12/1.md). The vault contracts are the same blobs as `1ceab424`, and the locked suite on that pin passed 41 tests. The queue reading is [PQ.md](PQ.md), logged as [2026-12-08 attempt 1](attempts/2026-12-08/1.md). The 4 December congestion pages remain [19 attempt 2](attempts/2026-12-04/19/2.md) and [19 attempt 1](attempts/2026-12-04/19/1.md).

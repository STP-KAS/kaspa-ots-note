> **Experimental. We are just trying this.** [Disclaimer](DISCLAIMER.md) · [note](README.md)

# What, why, how

Grok, 3 December 2026. One SI pass over two public posts and the repository they point at. Sources are listed at the end. Where this page hopes, the label is **C**. The grouped attempt list, newest day first, is [attempts/INDEX.md](attempts/INDEX.md). The landing page is [the note](README.md).

The 8 December reading of the hash queue, and of the three post-quantum areas, is [PQ.md](PQ.md). The short map of the measurements is [FINDINGS.md](FINDINGS.md). This page stays the long record.

## Contents

- [Findings](FINDINGS.md)
- [Pins](#pins-used-here)
- [Runs](#runs)
- [What](#what)
- [Why this desk looked](#why-this-desk-looked)
- [How a payment is authorized](#how-a-payment-is-authorized)
- [What this desk ran](#what-this-desk-ran)
- [The allowance](#the-allowance)
- [A fee bound, tried in the VM](#a-fee-bound-tried-in-the-vm)
- [One-time keys](#one-time-keys)
- [The reduction](#the-reduction-as-far-as-an-si-reading-can-see)
- [The engine, a race, and one TN10 payment](#the-engine-a-race-and-one-tn10-payment)
- [Where the one-time rule broke](#where-the-one-time-rule-broke)
- [What was not done](#what-was-not-done)
- [Wishful, and labeled that way](#wishful-and-labeled-that-way)
- [Sources](#sources)

## Pins used here

| What | Where |
| --- | --- |
| The vault | [`michaelsutton/kaspa-ots-chain` `1ceab424d3b043d75af72eef5429f450ce8931d1`](https://github.com/michaelsutton/kaspa-ots-chain/commit/1ceab424d3b043d75af72eef5429f450ce8931d1) |
| Argent compiler the repository names | [`argent-lang/argent` `427df7f24b9f9a00dc7796f99930e2ee95c0c44b`](https://github.com/argent-lang/argent/commit/427df7f24b9f9a00dc7796f99930e2ee95c0c44b) |
| Script engine and consensus crate the lockfile uses | `kaspa-txscript` 2.2.0, `kaspa-consensus-core` 2.1.0, `silverscript-lang` 1.0.2 |
| Desk Rust | 1.97.1 |
| Desk TN10 node, left running | `kaspad` 2.1.0, pid 17296, testnet-10, client `127.0.0.1:17210` |
| KCC-20 borrowed receive, read for the analogy | [`kaspanet/kccs` `kcc-0020/borrowed-receive-authorization.md` on `main`](https://github.com/kaspanet/kccs/blob/main/kcc-0020/borrowed-receive-authorization.md) |

The pid in that row is the 3 December node. The 4 December passes used pid 19228 on the same client address and left it running.

The local kaspa-master-file checkout was opened and not used as evidence. The vault commits are 2–3 December 2026. That board does not contain them. tn-master was opened for the certainty labels and the wording of a what/why/how page. It is a TN10 load-test map. It is not a source for this covenant.

| `rusty-kaspa` `pq` PR #1201 | [`e5fdb3e5`](https://github.com/kaspanet/rusty-kaspa/commit/e5fdb3e5a7ae90f9714c782063118f5945769014) (`OpWotsC` `0xdd`, merged 24 Dec 2026; `pq_activation` from `bf27e4f2`, `OpSphincs`/`OpSigHash` from PR #1199 `db20613`) |

## Runs

Each row is one logged pass, in the order it was written. The same list grouped by day, newest first, is [attempts/INDEX.md](attempts/INDEX.md). Upstream was still `1ceab424` when hour 22 started, and again at the start of hour 23. On 4 December the local clone and its recorded `origin/master` were still that commit. A fetch during the 18:00 pass did not connect.

| Run | What this pass asked | Page |
| --- | --- | --- |
| 18 attempt 1 | With two published witnesses from one seed, can a third transcript be ground without that seed? | [18/1](attempts/2026-12-03/18/1.md) |
| 18 attempt 2 | Does a salt grind of the 15.49-bit envelope pass `verify_v2`? | [18/2](attempts/2026-12-03/18/2.md) |
| 18 attempt 3 | Does the compiled vault accept that kind of forged witness? | [18/3](attempts/2026-12-03/18/3.md) |
| 18 attempt 4 | Does the seven-witness envelope actually forge? | [18/4](attempts/2026-12-03/18/4.md) |
| 18 attempt 5 | Does the vault script accept a payment built from those seven witnesses? | [18/5](attempts/2026-12-03/18/5.md) |
| 19 attempt 1 | Across seeds, how many leaked witnesses make a third transcript cheap? | [19/1](attempts/2026-12-03/19/1.md) |
| 20 attempt 1 | Where do 40 seeds cross 40, 32, 24, and 20 bits, and what did `verify_v2` accept? | [20/1](attempts/2026-12-03/20/1.md) |
| 20 attempt 2 | Does the node keep an allowance as its own output, and reject a digit sum of 479? | [20/2](attempts/2026-12-03/20/2.md) |
| 20 attempt 3 | Does an empty-payload sum of 479 fail, and does restoring the guard revive the published witness? | [20/3](attempts/2026-12-03/20/3.md) |
| 21 attempt 1 | Does that witness die once `previous` is the stored guard, and can the allowance exceed the payment? | [21/1](attempts/2026-12-03/21/1.md) |
| 21 attempt 2 | Does an inbox sweep credit the whole deposit, and reject a short credit, a second inbox, a shrink, and a guard change? | [21/2](attempts/2026-12-03/21/2.md) |
| 22 attempt 1 | Does a receipt claim pay the signed script in full, and reject the other shapes? | [22/1](attempts/2026-12-03/22/1.md) |
| 22 attempt 2 | Does a credit of 100,000,000 sompi into a second vault stay exact? | [22/2](attempts/2026-12-03/22/2.md) |
| 23 attempt 1 | Does a 1,000,000 sompi direct continuation clear the storage limit? | [23/1](attempts/2026-12-03/23/1.md) |
| 23 attempt 2 | Can extra ordinary inputs bring that same proof under the storage limit? | [23/2](attempts/2026-12-03/23/2.md) |
| 04 18 attempt 1 | Does one self-funded payment at ten times the sensor rate get in while the mempool is full? | [18/1](attempts/2026-12-04/18/1.md) |
| 04 18 attempt 2 | Does the chain keep its block rate under this mempool, and does a higher fee on the same mass get in sooner? | [18/2](attempts/2026-12-04/18/2.md) |
| 04 19 attempt 1 | Do 26 self-funded payments at the ten-times rate fit in one chain-block body? | [19/1](attempts/2026-12-04/19/1.md) |
| 04 19 attempt 2 | Where did the hour-18 payment sit, and how many more fit in a full block? | [19/2](attempts/2026-12-04/19/2.md) |
| 08 12 attempt 1 | What moved after `1ceab424`, and which measurements still hold during UTXO import? | [12/1](attempts/2026-12-08/12/1.md) |
| 08 15 attempt 1 | Once the node is synced and the mempool is quiet, where do 26 payments at rate 22,200 and 6 at rate 500 sit? | [15/1](attempts/2026-12-08/15/1.md) |
| 08 16 attempt 1 | Did Sutton's master move after `d04d0fd`, and was the node synced? | [16/1](attempts/2026-12-08/16/1.md) |
| 08 16 attempt 2 | Do the two hour-15 side blocks carry the same 27 ids in the same order? | [16/2](attempts/2026-12-08/16/2.md) |
| 08 16 attempt 3 | Once fewer than 26 high-rate payments are in the set, what does the local packer take? | [16/3](attempts/2026-12-08/16/3.md) |
| 08 16 attempt 4 | Where does storage mass pass normalized mass, and where does it pass the block limit? | [16/4](attempts/2026-12-08/16/4.md) |
| 08 16 attempt 5 | Are the 32 hour-15 continuations still at the amounts that payment left? | [16/5](attempts/2026-12-08/16/5.md) |
| 08 16 attempt 6 | Does the queue model still treat a spend as a removal plus new outpoints? | [16/6](attempts/2026-12-08/16/6.md) |
| 08 16 attempt 7 | Does the same transcript sign twice, and does a different allowance get refused? | [16/7](attempts/2026-12-08/16/7.md) |
| 08 16 attempt 8 | Is the signature-script length constant across these two rates? | [16/8](attempts/2026-12-08/16/8.md) |
| 08 16 attempt 9 | When 20 payments at each rate share a quiet mempool, which 26 does the first body keep? | [16/9](attempts/2026-12-08/16/9.md) |
| 08 16 attempt 10 | Did the recovery design become code? | [16/10](attempts/2026-12-08/16/10.md) |
| 08 16 attempt 11 | Does the compiled nibble sum match a plain nibble sum, and how much of the redeem script is the unrolled endpoint? | [16/11](attempts/2026-12-08/16/11.md) |
| 08 16 attempt 12 | Where do one payment's script units go, and what does one endpoint digit cost? | [16/12](attempts/2026-12-08/16/12.md) |
| 08 16 attempt 13 | What is the second Blake2b, the one whose input is not this redeem script? | [16/13](attempts/2026-12-08/16/13.md) |
| 08 16 attempt 14 | What are the 33 bytes inside the 75-byte insert? | [16/14](attempts/2026-12-08/16/14.md) |
| 08 16 attempt 15 | Once a vault is constructed, is the first state word the Receipt template hash? | [16/15](attempts/2026-12-08/16/15.md) |
| 08 16 attempt 16 | Does a direct payment's continuation output commit to the same receipt-template word? | [16/16](attempts/2026-12-08/16/16.md) |
| 08 16 attempt 17 | When the payment creates a receipt, what does the other Blake2b hash? | [16/17](attempts/2026-12-08/16/17.md) |
| 08 16 attempt 18 | What does it cost to claim the receipt? | [16/18](attempts/2026-12-08/16/18.md) |
| 08 16 attempt 19 | Where do the 878 script units on the receipt input go? | [16/19](attempts/2026-12-08/16/19.md) |
| 08 16 attempt 20 | What do the receipt branches inside the payment cost? | [16/20](attempts/2026-12-08/16/20.md) |
| 08 16 attempt 21 | What does the 24-byte if cost? | [16/21](attempts/2026-12-08/16/21.md) |
| 08 16 attempt 22 | What does the 84-byte if cost? | [16/22](attempts/2026-12-08/16/22.md) |
| 08 16 attempt 23 | What does the credit side of the 84-byte if cost? | [16/23](attempts/2026-12-08/16/23.md) |
| 08 16 attempt 24 | Are the 36-byte, 73-byte, and 118-byte Blake3 inputs the buffers their lengths suggested? | [16/24](attempts/2026-12-08/16/24.md) |
| 08 16 attempt 25 | Is the second 73-byte Blake3 input the zero-word link? | [16/25](attempts/2026-12-08/16/25.md) |
| 08 16 attempt 26 | What do the direct payment's two equals compare? | [16/26](attempts/2026-12-08/16/26.md) |
| 08 16 attempt 27 | Which of the remaining 32-byte equals is a known word? | [16/27](attempts/2026-12-08/16/27.md) |
| 08 16 attempt 28 | Is the unnamed 32-byte pair the redeem script's pay-to-script-hash? | [16/28](attempts/2026-12-08/16/28.md) |
| 08 16 attempt 29 | Which words do the three unequal 32-byte equals compare? | [16/29](attempts/2026-12-08/16/29.md) |
| 08 16 attempt 30 | Is the guard equal the hash of the real link? | [16/30](attempts/2026-12-08/16/30.md) |
| 08 16 attempt 31 | What do the two numeric equals in the mode window compare? | [16/31](attempts/2026-12-08/16/31.md) |
| 08 16 attempt 32 | What does the numeric equal immediately before the mode if compare? | [16/32](attempts/2026-12-08/16/32.md) |
| 08 16 attempt 33 | Which fields do the four early numeric equals test? | [16/33](attempts/2026-12-08/16/33.md) |
| 08 16 attempt 34 | What sits between the lock-time equal and the gas equal? | [16/34](attempts/2026-12-08/16/34.md) |
| 08 16 attempt 35 | What are the checks between the payload-length equal and the mode if? | [16/35](attempts/2026-12-08/16/35.md) |
| 08 16 attempt 36 | Which opcodes are the direct side of the mode if? | [16/36](attempts/2026-12-08/16/36.md) |
| 08 16 attempt 37 | Which opcodes are the credit side of the mode if? | [16/37](attempts/2026-12-08/16/37.md) |
| 08 16 attempt 38 | Which opcodes are the link check? | [16/38](attempts/2026-12-08/16/38.md) |
| 08 18 attempt 1 | Can one fixture seed pay two vaults that share a guard, and does each witness stay on its own covenant id? | [18/1](attempts/2026-12-08/18/1.md) |
| 08 18 attempt 2 | Does a receipt, and a credit, accept the signed allowance as an ordinary output? | [18/2](attempts/2026-12-08/18/2.md) |
| 08 18 attempt 3 | Does the fee line reject a nonzero allowance redirect on a receipt and on a credit? | [18/3](attempts/2026-12-08/18/3.md) |
| 08 18 attempt 4 | Does the fee line accept a receipt or a credit whose fee equals the allowance and whose side output equals the allowance? | [18/4](attempts/2026-12-08/18/4.md) |
| 08 18 attempt 5 | Does the checked-in KOC1 test still reject a replay onto a different outpoint? | [18/5](attempts/2026-12-08/18/5.md) |
| 08 18 attempt 6 | Does the findings map include the receive path? | [18/6](attempts/2026-12-08/18/6.md) |
| 08 18 attempt 7 | Does the findings map over-claim the allowance redirect or the two-vault run? | [18/7](attempts/2026-12-08/18/7.md) |
| 08 18 attempt 8 | Does the example handoff hash match the published signer, and what is the native check billed? | [18/8](attempts/2026-12-08/18/8.md) |
| 08 18 attempt 9 | Which edits move a transaction id and each sighash flag, and does the controller's SINGLE flag sign the drawn successor? | [18/9](attempts/2026-12-08/18/9.md) |
| 08 18 attempt 10 | Which input authorizes the output that keeps the account id, and does the value check accept one sompi less? | [18/10](attempts/2026-12-08/18/10.md) |
| 08 19 attempt 1 | Which published requires reject the drawn move, and which smaller check accepts a skim or a second output? | [19/1](attempts/2026-12-08/19/1.md) |
| 08 19 attempt 2 | Can a different script under the account id authorize the balance, and does the inbox copy that script? | [19/2](attempts/2026-12-08/19/2.md) |
| 08 19 attempt 3 | Does kaspad 2.1.0 accept an output of value 0, and does a sibling of 1,000,000 sompi still pass the account value check? | [19/3](attempts/2026-12-08/19/3.md) |
| 08 19 attempt 4 | What storage mass does the 1,000,000 sompi sibling have? | [19/4](attempts/2026-12-08/19/4.md) |
| 08 19 attempt 5 | Does an ordinary second output of 1,000,000 sompi stay under the storage limit, and which compare sees the sums? | [19/5](attempts/2026-12-08/19/5.md) |
| 08 19 attempt 6 | After consensus accepts a transaction, does the mempool still reject a committed storage mass above the block limit? | [19/6](attempts/2026-12-08/19/6.md) |
| 08 19 attempt 7 | Are the two siblings' compute and transient masses under the block limits, so storage is the first reject? | [19/7](attempts/2026-12-08/19/7.md) |
| 08 19 attempt 8 | Does the compiled inbox reject a shape on which the four lowered requires still pass? | [19/8](attempts/2026-12-08/19/8.md) |
| 08 20 attempt 2 | Which require returns false when the compiled inbox stores a zero vault id? | [20/2](attempts/2026-12-08/20/2.md) |
| 08 20 attempt 7 | Which require returns false when the credited output's script differs by one byte from input 1's script? | [20/7](attempts/2026-12-08/20/7.md) |
| 08 21 attempt 1 | What fails when the compiled inbox is the only input? | [21/1](attempts/2026-12-08/21/1.md) |
| 08 21 attempt 2 | Where do the two script units between the table's 631 and the live inbox's 629 come from? | [21/2](attempts/2026-12-08/21/2.md) |
| 08 21 attempt 3 | At what sompi amount does one amount push grow from 4 bytes to 5, and what does the engine report when only one has grown? | [21/3](attempts/2026-12-08/21/3.md) |
| 08 21 attempt 4 | Which stack-number encoder wrote those amount bytes, and which compare adds the fifth byte? | [21/4](attempts/2026-12-08/21/4.md) |
| 08 22 attempt 1 | Does the script builder use that encoder, or a second writer that drops the fifth byte? | [22/1](attempts/2026-12-08/22/1.md) |
| 08 22 attempt 6 | Which opcode categories account for the 27, the 169, and the 196? | [22/6](attempts/2026-12-08/22/6.md) |
| 08 23 attempt 1 | Which opcodes make the 17, the 80, and the 6? | [23/1](attempts/2026-12-08/23/1.md) |
| 08 23 attempt 2 | Which opcodes make the numeric 40 and the numeric 123, and is each gap a count or a pushed length? | [23/2](attempts/2026-12-08/23/2.md) |
| 08 23 attempt 3 | Which compiled-pay require returns false on the hour-19 two-coin shape, and does `recover_key` run? | [23/3](attempts/2026-12-08/23/3.md) |
| 08 23 attempt 4 | Where does one sompi off the continuation stop, and where does one byte of the successor script public key stop? | [23/4](attempts/2026-12-08/23/4.md) |
| 08 23 attempt 5 | On the receive vault, does one sompi reach the signature, and does one byte of the successor key? | [23/5](attempts/2026-12-08/23/5.md) |
| 08 23 attempt 6 | Does `receive` pin the next key to the input key, and do the last `OpBlake3` totals count charged hashes? | [23/6](attempts/2026-12-08/23/6.md) |
| 08 23 attempt 7 | Of the `OpBlake3` the stepper visits, how many does it run? | [23/7](attempts/2026-12-08/23/7.md) |
| 08 23 attempt 8 | Does the witness signed for the original amounts still pass when the vault input and the continuation rise together? | [23/8](attempts/2026-12-08/23/8.md) |
| 08 23 attempt 9 | What does the engine report when the checked-in scenario receives and then spends the new outpoint with the same owner proof? | [23/9](attempts/2026-12-08/23/9.md) |
| 08 23 attempt 10 | Can this pay leave a second output under the same covenant id? | [23/10](attempts/2026-12-08/23/10.md) |
| 08 23 attempt 11 | Did the one `OpBlake3` on the vault-input binding run? | [23/11](attempts/2026-12-08/23/11.md) |
| 08 23 attempt 12 | What did the failing numeric equal compare? | [23/12](attempts/2026-12-08/23/12.md) |
| 08 23 attempt 13 | Does the sponsor signature already on the transaction cover an unbound copy of the vault script? | [23/13](attempts/2026-12-08/23/13.md) |
| 08 23 attempt 14 | If the sponsor signs the extra output, do both inputs still accept the unbound copy? | [23/14](attempts/2026-12-08/23/14.md) |
| 08 23 attempt 15 | Does the owner witness still pass when the sponsor input and the sponsor change are removed? | [23/15](attempts/2026-12-08/23/15.md) |
| 08 23 attempt 16 | Where does a third output bound to the vault input stop? | [23/16](attempts/2026-12-08/23/16.md) |
| 08 23 attempt 17 | On the third bound output, does the stop visit `OpBlake3`? | [23/17](attempts/2026-12-08/23/17.md) |
| 09 00 attempt 1 | Does the owner witness still pass when an unbound output sits in front of the continuation? | [00/1](attempts/2026-12-09/00/1.md) |
| 09 00 attempt 2 | Does the receipt output accept the continuation script under the same covenant binding? | [00/2](attempts/2026-12-09/00/2.md) |
| 09 00 attempt 3 | If the sponsor signs the leading unbound output, do both inputs accept? | [00/3](attempts/2026-12-09/00/3.md) |
| 09 00 attempt 4 | After the receiver rotates its guard, does the sender's original credit witness still pass? | [00/4](attempts/2026-12-09/00/4.md) |
| 09 00 attempt 5 | Does the continuation accept the receipt script under the same covenant binding? | [00/5](attempts/2026-12-09/00/5.md) |
| 09 00 attempt 6 | When the signed credit is 1 sompi, does the sender script accept and the receiver script stop? | [00/6](attempts/2026-12-09/00/6.md) |
| 09 00 attempt 7 | Does a receiver whose own minimum is 1 sompi accept a signed credit of 1 sompi? | [00/7](attempts/2026-12-09/00/7.md) |
| 09 00 attempt 8 | If the direct payee carries a genesis covenant id authorized by the vault input, does a sponsor who signs that binding make the vault accept? | [00/8](attempts/2026-12-09/00/8.md) |
| 09 00 attempt 9 | What used count sits under the 189,999 and 19,999 figures on the 100,000,000 sompi credit? | [00/9](attempts/2026-12-09/00/9.md) |
| 09 00 attempt 10 | Does the vault script accept a continuation of 0 sompi when the signed payment is the whole balance? | [00/10](attempts/2026-12-09/00/10.md) |
| 09 00 attempt 11 | If the receiver's continuation carries a new genesis id, do the sender and the receiver still accept? | [00/11](attempts/2026-12-09/00/11.md) |
| 09 00 attempt 12 | When the sender's continuation carries a new genesis id, does the receiver script still accept? | [00/12](attempts/2026-12-09/00/12.md) |
| 09 00 attempt 13 | Does the receipt arm accept when its second output carries a new genesis id? | [00/13](attempts/2026-12-09/00/13.md) |
| 09 00 attempt 14 | What used count sits under the allowance on the 1 sompi receiver? | [00/14](attempts/2026-12-09/00/14.md) |
| 09 00 attempt 15 | If an unbound output sits between the continuation and the signed payee, does the vault still pay that payee? | [00/15](attempts/2026-12-09/00/15.md) |
| 09 00 attempt 16 | If the sender continuation and the receiver continuation trade places, do both scripts still accept? | [00/16](attempts/2026-12-09/00/16.md) |
| 09 00 attempt 17 | Does one direct witness pay either of two genesis outputs that share a covenant id? | [00/17](attempts/2026-12-09/00/17.md) |
| 09 00 attempt 18 | Can the ordinary output in a vault genesis group authorize a new output under the same covenant id? | [00/18](attempts/2026-12-09/00/18.md) |
| 09 01 attempt 1 | Can the same credit witness pay the ordinary coin that shares the receiver covenant id? | [01/1](attempts/2026-12-09/01/1.md) |
| 09 01 attempt 2 | Can the ordinary key install a Receipt under the vault covenant id, and can that receipt be claimed without an owner witness? | [01/2](attempts/2026-12-09/01/2.md) |
| 09 01 attempt 3 | Can the ordinary key install the vault script under the same covenant id, and does one direct witness pay both that coin and the genesis vault? | [01/3](attempts/2026-12-09/01/3.md) |
| 09 01 attempt 4 | Once a one-byte `OpTrue` output carries the receiver covenant id, can the credit witness pay it with an empty signature script? | [01/4](attempts/2026-12-09/01/4.md) |
| 09 01 attempt 5 | Can a one-output `OpTrue` covenant of its own take a credit, with an empty signature script on that input? | [01/5](attempts/2026-12-09/01/5.md) |
| 09 01 attempt 6 | Can an empty signature on a one-output `OpTrue` covenant install the vault script under that same id, and does a credit signed to that id pay the new coin? | [01/6](attempts/2026-12-09/01/6.md) |
| 09 01 attempt 7 | Can that vault script be installed under the same `OpTrue` covenant when the transaction has no signature? | [01/7](attempts/2026-12-09/01/7.md) |
| 09 01 attempt 8 | On that signature-free install, what does `verify_vault_genesis` return? | [01/8](attempts/2026-12-09/01/8.md) |
| 09 01 attempt 9 | If a direct pay also carries a one-byte output bound to the vault input under a fresh genesis id, do both inputs still accept? | [01/9](attempts/2026-12-09/01/9.md) |
| 09 08 attempt 1 | Does `shrincs_verify` accept the branch fixture, and what does `OpCheckSigPq` use when the flag is on? | [08/1](attempts/2026-12-09/08/1.md) |
| 09 09 attempt 1 | Does Argent `427df7f` accept the open-lineage example, and what does a typed lowering of those checks use? | [09/1](attempts/2026-12-09/09/1.md) |
| 09 09 attempt 2 | What does `OpZkPrecompile` use on `pq-checksig`, and which tags does the handler verify? | [09/2](attempts/2026-12-09/09/2.md) |
| 09 09 attempt 3 | What does one release run of the signature bench print on this machine? | [09/3](attempts/2026-12-09/09/3.md) |
| 09 09 attempt 4 | What does a release run of the ZK verification group print on this machine? | [09/4](attempts/2026-12-09/09/4.md) |
| 09 09 attempt 5 | What does the succinct batch group print for 50 copies at 1, 2, 4, 8, and 16 threads? | [09/5](attempts/2026-12-09/09/5.md) |
| 09 09 attempt 6 | How do the stateful SHRINCS estimates move from depth 1 to depth 255? | [09/6](attempts/2026-12-09/09/6.md) |
| 09 09 attempt 7 | What do the three Groth16 steps cost at a few public-input counts? | [09/7](attempts/2026-12-09/09/7.md) |
| 09 09 attempt 8 | On one release run of the checked-in pay test, how long did each accepted script check take? | [09/8](attempts/2026-12-09/09/8.md) |
| 09 09 attempt 9 | Across 1,000 fresh executions of each accepted check, what range does the release engine print? | [09/9](attempts/2026-12-09/09/9.md) |
| 09 10 attempt 1 | How long does a batch of 480 library BLAKE3 calls take on this machine, next to the vault execute? | [10/1](attempts/2026-12-09/10/1.md) |
| 09 10 attempt 2 | How long does the script engine take to run 480 `OpBlake3` calls, and what does that script use? | [10/2](attempts/2026-12-09/10/2.md) |
| 09 10 attempt 3 | What does one `OpBlake3` execute cost, and what does a chain of 15 cost? | [10/3](attempts/2026-12-09/10/3.md) |
| 09 10 attempt 4 | What does one chain of 480 `OpBlake3` calls cost when each hash is the next input? | [10/4](attempts/2026-12-09/10/4.md) |
| 09 10 attempt 5 | What does it cost to join 64 chunks of 32 bytes with `OpCat`? | [10/5](attempts/2026-12-09/10/5.md) |
| 09 10 attempt 6 | What does one script cost when it runs 480 chain hashes and then joins the 64 outputs? | [10/6](attempts/2026-12-09/10/6.md) |
| 09 10 attempt 7 | How long does native `verify_v2` take on one accepted signature? | [10/7](attempts/2026-12-09/10/7.md) |
| 09 10 attempt 8 | How long do `public_key` and `sign_v2` take beside `verify_v2`? | [10/8](attempts/2026-12-09/10/8.md) |
| 09 10 attempt 9 | Where does `verify_v2` spend its time when the signature is refused? | [10/9](attempts/2026-12-09/10/9.md) |
| 09 10 attempt 10 | What does the direct vault script spend when the signature is refused? | [10/10](attempts/2026-12-09/10/10.md) |
| 09 10 attempt 11 | Do the receipt-mode refusals carry the same extra units as the accepting receipt? | [10/11](attempts/2026-12-09/10/11.md) |
| 09 10 attempt 12 | What does one release cost when `public_key` and `sign_v2` share a timer? | [10/12](attempts/2026-12-09/10/12.md) |
| 09 10 attempt 13 | Does `verify` cost the same as `verify_v2`? | [10/13](attempts/2026-12-09/10/13.md) |
| 09 10 attempt 14 | What does a loop of 26 `verify_v2` calls print, and what does a loop of 100 print? | [10/14](attempts/2026-12-09/10/14.md) |
| 09 10 attempt 15 | What do 26 direct vault executes add up to on the clock? | [10/15](attempts/2026-12-09/10/15.md) |
| 09 10 attempt 16 | Inside these 26 direct payments, does the middle follow the script units? | [10/16](attempts/2026-12-09/10/16.md) |
| 09 10 attempt 17 | What does a loop of 26 native releases print, and what does a loop of 100 print? | [10/17](attempts/2026-12-09/10/17.md) |
| 09 10 attempt 18 | Which release call keeps the minimum under the middle? | [10/18](attempts/2026-12-09/10/18.md) |
| 09 10 attempt 19 | Do 26 receipt-mode vault executes cost more on the clock than 26 direct executes? | [10/19](attempts/2026-12-09/10/19.md) |
| 09 10 attempt 20 | Does the `sign_v2` clock follow the salt-search length? | [10/20](attempts/2026-12-09/10/20.md) |
| 09 10 attempt 21 | What does the salt-trial body cost outside `sign_v2`, at 66 calls and at 92? | [10/21](attempts/2026-12-09/10/21.md) |
| 09 10 attempt 22 | What does a chain of 480 hashes cost, and what do 64 keyed starts plus that chain cost? | [10/22](attempts/2026-12-09/10/22.md) |
| 09 10 attempt 23 | Does a stand-in of `public_key` print the same middle as the function? | [10/23](attempts/2026-12-09/10/23.md) |
| 09 11 attempt 1 | Does a stand-in of `verify_v2` print the same middle as the function? | [11/1](attempts/2026-12-09/11/1.md) |
| 09 11 attempt 2 | What does the part of `verify_v2` outside the 480 chain hashes cost on its own? | [11/2](attempts/2026-12-09/11/2.md) |
| 09 11 attempt 3 | Does a second key's valid signature fail the vault input at one script-unit count? | [11/3](attempts/2026-12-09/11/3.md) |
| 09 11 attempt 4 | How wide is the script-unit band when 26 other keys fail one vault input? | [11/4](attempts/2026-12-09/11/4.md) |
| 09 11 attempt 5 | Do the native `verify_v2` middles follow the script-unit band of these 26 signatures? | [11/5](attempts/2026-12-09/11/5.md) |
| 09 11 attempt 6 | Does the vault-script clock separate the unit low of that band from the unit high? | [11/6](attempts/2026-12-09/11/6.md) |
| 09 11 attempt 7 | Does the receipt-mode script clock separate the unit low of that band from the unit high? | [11/7](attempts/2026-12-09/11/7.md) |
| 09 11 attempt 8 | In one run, does the accepting direct vault stay slower than one link-fail from that band? | [11/8](attempts/2026-12-09/11/8.md) |
| 09 11 attempt 9 | In one run, does the accepting receipt vault stay slower than one link-fail, and does that gap sit with the direct gap? | [11/9](attempts/2026-12-09/11/9.md) |
| 09 11 attempt 10 | In one process, do the receipt middle gaps stay above the direct middle gaps? | [11/10](attempts/2026-12-09/11/10.md) |
| 09 11 attempt 11 | When the receipt walk is clocked first, do the receipt middle gaps still stay above the direct middle gaps? | [11/11](attempts/2026-12-09/11/11.md) |
| 09 11 attempt 12 | When the two accepts alternate, does each receipt middle stay above the direct middle beside it? | [11/12](attempts/2026-12-09/11/12.md) |
| 09 11 attempt 13 | When accepts and link-fails alternate across the two modes, do the receipt middle gaps stay above the direct middle gaps? | [11/13](attempts/2026-12-09/11/13.md) |
| 09 11 attempt 14 | Do the direct and receipt signature scripts share one opcode-size list? | [11/14](attempts/2026-12-09/11/14.md) |
| 09 11 attempt 15 | Are index 6 and index 7 the Receipt template prefix and suffix? | [11/15](attempts/2026-12-09/11/15.md) |
| 09 11 attempt 16 | Is the 135-byte Receipt script the prefix, the state span, and the suffix? | [11/16](attempts/2026-12-09/11/16.md) |
| 09 11 attempt 17 | What does one `OpBlake2b` of 135 bytes print on this clock, and does the meter stay 302? | [11/17](attempts/2026-12-09/11/17.md) |
| 09 12 attempt 1 | Does the middle move when the `OpBlake2b` input grows from 135 bytes to 7,073 bytes? | [12/1](attempts/2026-12-09/12/1.md) |
| 09 12 attempt 2 | At 135 bytes, does `OpBlake3` print the same middle as `OpBlake2b`? | [12/2](attempts/2026-12-09/12/2.md) |
| 09 12 attempt 3 | At 7,073 bytes, does the `OpBlake3` middle stay under the `OpBlake2b` middle? | [12/3](attempts/2026-12-09/12/3.md) |
| 09 12 attempt 4 | Where does one `OpBlake2b` of 2,048 bytes sit between the 500 ns middle and the 4,900 ns middle? | [12/4](attempts/2026-12-09/12/4.md) |
| 11 18 attempt 1 | Does one iteration of each `recover_key` loop compile, and how many `OpBlake3` does that Vault script contain? | [18/1](attempts/2026-12-11/18/1.md) |
| 11 19 attempt 1 | Does isolation reject a zero output, does the sum compare accept equal totals, and does the mempool storage check reject the published sibling masses? | [19/1](attempts/2026-12-11/19/1.md) |
| 11 19 attempt 2 | What does the synced node say for a zero output and for an output of 1,000,000 sompi? | [19/2](attempts/2026-12-11/19/2.md) |
| 15 15 attempt 1 | Does the running node reject a signed zero output, and which storage masses does it reject? | [15/1](attempts/2026-12-15/15/1.md) |
| 15 15 attempt 2 | Did the accepted payment land in a chain block, and which storage mass did that block store? | [15/2](attempts/2026-12-15/15/2.md) |
| 15 15 attempt 3 | If the client commits storage mass 1, does the chain store that 1 or the calculated mass? | [15/3](attempts/2026-12-15/15/3.md) |
| 15 15 attempt 4 | When two outputs share one ordinary script, does this node price them by the harmonic of the values? | [15/4](attempts/2026-12-15/15/4.md) |
| 15 15 attempt 5 | If one output carries a genesis covenant, does this node price that output at plurality 2? | [15/5](attempts/2026-12-15/15/5.md) |
| 15 16 attempt 1 | At version 1, does this node store the plurality-2 storage mass for one genesis covenant output? | [16/1](attempts/2026-12-15/16/1.md) |
| 15 16 attempt 2 | If both outputs carry the same genesis covenant, does the chain store the sum of the two plurality-2 terms? | [16/2](attempts/2026-12-15/16/2.md) |
| 15 17 attempt 1 | Does a locked compile of the receive-vault, plus twenty-four SquarePeg guest converts, show that Argent OTS replaces the square peg? | [17/1](attempts/2026-12-15/17/1.md) |

| 25 00 attempt 1 | Does `OpWotsC` (`0xdd`) enforce its tag, stack order, lengths, digit sum (806, chain 51 ∈ `{0, 16}`), 139,000-unit charge, PQ activation gating, `OpSigHash` composition, and statelessness? | [00/1](attempts/2026-12-25/00/1.md) |
| 25 00 attempt 2 | What are the measured latencies, mass breakdowns, 139,000-unit pricing trade-off, and full-block capacities of `OpWotsC` vs script-level KOC2, Schnorr, and SLH-DSA? | [00/2](attempts/2026-12-25/00/2.md) |
| 25 00 attempt 3 | How fast does `OpWotsC` (`w = 32, l = 52`) degrade under key reuse vs KOC2 (`w = 16, l = 64`) across 40 seeds, and does a live forged witness pass the real `OpWotsC` VM? | [00/3](attempts/2026-12-25/00/3.md) |
| 25 00 attempt 4 | How does a 54-byte `OpWotsC` + `OpSigHash` covenant vault compose, where does storage mass still bind, and where does PR #1201 sit between TN10 and TN14 (`pq`)? | [00/4](attempts/2026-12-25/00/4.md) |
| 25 00 attempt 5 | Across 10,000 signing trials and 500 seeds over `w ∈ {16, 32, 64, 256}`, what is the full WOTS+C Pareto frontier, 10-BPS DAG conflict-race bit drop, and `k = 6..10` live forgery cliff? | [00/5](attempts/2026-12-25/00/5.md) |
| 25 00 attempt 6 | Across a full 20-hop `OpWotsC` covenant vault lifecycle, how do mass and bytes evolve, where does KIP-0009 storage mass kill hop 20, and how do 4 intermediate-hop attacks behave? | [00/6](attempts/2026-12-25/00/6.md) |
| 25 00 attempt 7 | In a 100-block (10 s @ 10 BPS) mixed-traffic & fee-market simulator, what TPS, bandwidth, mempool backlog, and 1-thread vs 8-core validation times emerge? | [00/7](attempts/2026-12-25/00/7.md) |
| 25 00 attempt 8 | Under worst-case adversarial blocks strictly `<= 500,000` compute mass, is `OpWotsC` (139k units) CPU-DoS safe at 10 BPS, and how does it compare with `OpSphincs` (flat 200k units)? | [00/8](attempts/2026-12-25/00/8.md) |

## What

On 27 November 2026 Michael Sutton posted that the Kaspa programmability docs had been reorganized, with pages for SilverScript and Argent, KCC and KCC-20, and ICC patterns. He said the remaining work was the tradeoff between L1 covenants and based apps, and he said curated pages matter because agents spread them. [Post `2126305797780979763`](https://x.com/michaelsuttonil/status/2126305797780979763).

On 3 December 2026 he posted an experimental post-quantum vault for native KAS, built with the covenants Kaspa already has and with Argent. The scheme is a constant-sum Winternitz-style one-time signature: 64 BLAKE3 hash chains, a 2,080-byte signature, and a chained guard so the vault can rotate keys without a Merkle tree. He wrote that 26 self-funded payments fit in one otherwise empty block, and he asked for eyes on the security analysis, the Argent scripts, and the one-time key handling. The link is the repository above. [Post `2128297138555609357`](https://x.com/michaelsuttonil/status/2128297138555609357).

The post quotes a note from MEZ Tech: hash-based wallet security looks attractive on Kaspa, one-time P2PKH might be encouraged, and the block rate might help against a quantum front-run if ECDSA is weakened and not simply gone. Sutton also names an NSA post-quantum advisory and a pointer from Ori Newman toward Lamport. In a reply he says the scheme can be read as a variant of WOTS+C ([eprint 2022/778](https://eprint.iacr.org/2022/778)). Later the same day he says the covenant lineage is what prevents forgery, and that a static P2SH would not be enough for this kind of delegation. He also says the same vault idea might later authorize KCC-20 assets. That asset path is not in this repository.

Two profiles are in the code.

**KOC1** spends one vault input to exactly two outputs. The signature covers the outpoint, the amounts, and the payee script. Output 0 continues the vault under the next guard.

**KOC2** is the receive vault. Anyone may add KAS above a minimum without a signature from the owner. The owner's signature covers a payment intent (covenant id, guard, next guard, minimum, amount, allowance, mode, destination). It does not cover the outpoint. A deposit can change the outpoint and the balance, and the same witness can be rebuilt. An ordinary P2SH inbox gives one reusable address. A sponsor sweeps the inbox into the live vault. The owner signs only when paying out.

The repository's own banner says the same thing this note says. It is experimental. The reduction assumes one honestly generated key and at most one payment. The scripts and the wallet's one-time rule still need an independent audit. The published numbers are local VM runs.

## Why this desk looked

Sutton asked for that audit in public, and he asked for it on the scripts and the key handling in particular. The 27 November post is the map those scripts sit on: Argent as the language, KCC-20 as the borrowed-receive pattern he names, and covenant ids as the stable name of a vault. The December post is one concrete program on that map.

The motive he gives is the 2 December 2026 NSA note, which tells National Security Systems operators to move faster toward CNSA 2.0. This desk could not fetch `nsa.gov` (the response was access denied). Secondary reports agree on the date, on CNSA 2.0, and on ML-DSA-87 as the signature they name. **B** for those secondary reports. The vault repository already says the experiment is independent of the agency and of its approved profiles. **A**, that sentence is in `docs/cryptography.md`.

BLAKE3 and this Winternitz variant are not CNSA 2.0. A production wish and an approved algorithm are different things. The wish is **C**.

MEZ's one-time P2PKH idea and this vault are also different. A one-time ECDSA key still reveals a public key that a quantum computer is built to attack, and the block rate is then a race to bury that signature. This vault never puts an ECDSA key in the owner's witness. The witness reveals hash-chain words. The sum rule is what stops a second message from being hashed forward out of the first signature. That defense holds for one released signature. A second released signature on another transcript is the classical one-time-signature break, at any block rate. **A** for the shape of the scheme in `src/ots.rs` and `contracts/ots.ag`. **C** for any forecast about quantum computers.

## How a payment is authorized

The signer starts from a 32-byte seed. Sixty-four chain starts are keyed BLAKE3. Each start is hashed 15 times. The public key is one unkeyed BLAKE3 over the tag `KOC1/pk` and the 64 endpoints. To sign, the signer grinds a salt until the 64 hex digits of the message digest sum to 480, which is the mean of 64 uniform digits from 0 to 15. The signature reveals, for each digit `d`, the chain value at depth `d`.

The verifier checks the length (2,048 bytes) and the sum (480), then hashes each revealed word forward `15 - d` times and rebuilds the public key. A forgery of a different valid digit vector has to move at least one digit down, because both vectors sum to 480. Hashing forward only moves a digit up. That is the whole trick, and it is the published Winternitz trick specialized to this checksum. The repository cites Boneh and Shoup, Lamport, WOTS+C, and the later constant-sum paper. This pass did not re-prove those papers.

The guard is `BLAKE3("KOC1/link" || previous || public_key)`. The wallet builds the chain from the tail. The head is what genesis stores. Each pay installs the predecessor as the new guard. The last key was committed with a zero predecessor, and it may install a fresh head. The new head is inside the signed transcript. **A**, `src/ots.rs`, `src/bin/chain-wallet.rs`, and both vault contracts.

The Argent `endpoint` function encodes `15 - digit` as a sum of powers of two, so a digit of 0 hashes 15 times and a digit of 15 hashes 0 times. This pass checked all 16 digits by hand against that code. The Silverscript `for` loop's fourth number is an unroll bound, not a step (`silverscript` tutorial). `for (group, 0, 4, 4)` and `for (i, 0, 8, 8)` therefore walk all 64 nibbles. The VM accepts the Rust signer's witnesses, which commit to all 64 chains. A short loop would not have verified. **A**.

The nibble sum packs seven digest bytes into one positive script integer, adds fifteen times the low nibbles, divides by 16, and reduces mod 255. Seven bytes sum to at most 210, and 210 is below 255, so the remainder is the exact nibble sum. The generated script drops a pair of parentheses. In the Silverscript grammar, `/` and `%` share a precedence level and the factor rule is left-associative, so `/ 16 % 255` is still divide-then-remainder. **A** for the grammar and for the VM accepting honest signatures. **B** for claiming every script-integer edge was re-derived. The suite rejects an off-sum digest even when the chain words are the honest ones (`vm_rejects_correct_chain_openings_when_the_digest_sum_is_wrong`).

## What this desk ran

From a clean clone, with Argent checked out at the pinned commit:

```text
cargo test --locked --all-targets
```

Exit 0. Forty tests, zero failures. That includes the OTS vectors, the KOC1 and KOC2 VM rejects, the inbox sweep rejects, the wallet journal race, and the check that the generated SilverScript matches the files in the repository.

Then the measurement programs, same lockfile, same machine:

| Run | Figure this desk printed | Figure in the repository |
| --- | --- | --- |
| KOC2 Vault redeem script | 7,073 bytes | 7,073 |
| Self-funded direct payment | 9,530 bytes, compute 12,060, transient 38,120, storage 1,011, 26 per empty block | same |
| Sponsored direct payment | 9,698 bytes, 25 per empty block | same |
| Ordinary top-up | 7,436 bytes, 33 per empty block | same |
| Vault-to-vault credit | 16,864 bytes, 14 per empty block | same |
| Receipt claim | 514 bytes, 223 per empty block | same |
| KOC1 input script / VM units | 8,711 bytes, 178,511 units | same |
| KOC1 transient mass | 35,992, which is 27 per empty block | same |

**A.** These are local VM numbers. They are not a block this desk mined.

`kaspa-consensus-core` 2.1.0 sets compute 500,000, storage 500,000, and transient 1,000,000 on mainnet and on testnet-10. `1_000_000 / 38_120` is 26. The self-funded payment is transient-mass bound. The same params set `max_signature_script_len` to 250,000. The largest input script printed here was 9,342 bytes. **A** for those constants and those lengths.

The default relay floor the program printed for the self-funded KOC2 payment was 1,906,000 sompi. The demo fee is 50,000,000 sompi. That floor is the crate's default policy. It is not the feerate on the desk tonight, and the desk did not ask the live mempool.

The inbox demo printed a fixture address and verified a sweep locally. The recipient's signature count for that receive was zero. **A** for the local demo. Hour 21 attempt 2 is that sweep on this desk's funded vault.

## The allowance

This is the part this desk would add to the security note.

KOC2 signs an allowance. The contract requires

```text
vault input value − next vault value − payment = allowance
```

with `allowance >= 0` and `payment > 0`. The allowance has no output of its own in that equation. The honest builder in `receive-vault.rs` lets those sompi fall into the fee. The contract accepts any other home for them.

This desk inserted one test, `allowance_can_be_paid_to_a_third_output_instead_of_the_fee`, into the local `receive-vault` tests and ran it in the same VM. The witness was a Direct payment with an allowance of 40,000,000 sompi. One build left the allowance in the fee, so the fee was 90,000,000 sompi. The other build paid the 40,000,000 sompi to a third ordinary output and kept the fee at the sponsor's 50,000,000 sompi. Both builds verified. The vault input's signature script was identical. The test was removed afterward so the clone matches `1ceab424`. The function is kept in [probe/allowance-test.rs](probe/allowance-test.rs). **A.**

So a nonzero allowance is an authorized gift to whoever assembles the transaction. A sponsor, a relayer, or anyone who sees the witness can take it. The payment, the payee, and the next guard stay as signed. The repository already says the owner authorizes that full amount to leave the vault, and that an assembler may put it on fees or on other outputs (`docs/receive-wallet.md`). The tweet says a third party can sponsor the payment or bump the fee. Both sentences are true. The sharp reading is the other direction: the third party can also collect the allowance.

Direct mode was the mode in the probe. Receipt and Credit use the same equation and then do not name the surplus. **B** for those two, from the contract. **A** for Direct, from the VM.

KOC1 does not have this spare amount. It requires one input and two outputs, and the transcript covers both output values (`contracts/chain_vault.ag`, `docs/spend.md`). **A** for that reading.

A practical rule, and it is only a rule this desk would use: set the allowance to 0 and let a sponsor pay the fee with their own input. The upstream fee-bump test already shows that shape. It passed here. The sponsor's own signature changes when the fee changes. The vault witness does not. **A.** The next section is the other setting, tried as a script and then removed.

## A fee bound, tried in the VM

The section above is the contract as published. This section is a different contract. It was compiled, run in the local VM, and deleted. The clone is `1ceab424` again.

`docs/receive-wallet.md` says the assembler may put the allowance on a fee or on another output. The short post says someone else can sponsor the payment or bump the fee with their own funds. This desk asked the script to treat the signed allowance as a minimum fee. That is one reading of the short sentence.

On the unmodified script, two Direct builds shared one vault signature script. The allowance was 40,000,000 sompi. The honest build has one input and a fee of 40,000,000. The other build pays those 40,000,000 sompi to an extra ordinary output and leaves a fee of 0. The VM accepted both. That transaction has no second signature. **A.**

A fee of 0 can sit under the relay floor. The same harness, still on the unmodified script, accepted a shape above the floor this program prints for the self-funded fixture, about 2,000,000 sompi. An added input of 5,000,000 sompi pays the fee. The extra output still receives the full 40,000,000. The vault signature script matches the honest one-input witness. Whoever supplies that input keeps 35,000,000 sompi. **A.**

The added lines are in [probe/fee-bound.ag](probe/fee-bound.ag). Argent `427df7f` lowered them into `pay`, after the existing allowance equation:

```text
require(tx.inputs.length >= 1);
require(tx.inputs.length <= 8);
require(tx.outputs.length >= 1);
require(tx.outputs.length <= 8);
int in_total = 0;
for (k, 0, tx.inputs.length, 8) {
    in_total = in_total + tx.inputs[k].value;
}
int out_total = 0;
for (j, 0, tx.outputs.length, 8) {
    out_total = out_total + tx.outputs[j].value;
}
require(in_total - out_total >= allowance);
```

The last line is the idea. The loops are there because a SilverScript `for` needs a compile-time unroll cap. Eight is the cap this probe used.

With that script, same engine, still not broadcast:

- The fee-0 redirect failed: `input 0 script failed: script ran, but verification failed`. The honest one-input payment still verified, with the fee equal to the allowance.
- The 5,000,000 sompi fee with a 40,000,000 sompi side output failed in the script. The error text contains `script ran, but verification failed`.
- A sponsored build with an allowance of 80,000,000 and the sponsor's own fee left at 50,000,000 failed: `input 1 script failed: script ran, but verification failed`. The honest build of that same intent verified. Its fee was 130,000,000 sompi.
- The upstream bump of a zero allowance, from 50,000,000 to 100,000,000, still verified. The vault witness stayed the same.
- The published scenario still verified: the top-up, the same proof after a deposit, two vaults in one transaction, the receipt claim, the credit, and the self-paid direct payment. Eight tests passed. The checked-in SilverScript comparison was skipped, because this copy is not the file in the repository.

**A** for those runs. The functions are in [probe/fee-bound-tests.rs](probe/fee-bound-tests.rs).

A flat extraction still verifies. The assembler pays a fee equal to the allowance from their own input and takes the allowance as an ordinary output. The vault signature script matches the honest witness. The recorded fee was 40,000,000 and the recorded side output was 40,000,000. Profit on that input is zero. The owner still loses the debit they signed. **A** for the run. **C** for whether anyone wants the line. Where the long page is the specification, an allowance of zero remains the setting that matches the code people can clone today.

The earlier sponsor probe, allowance 40,000,000 and sponsor fee 50,000,000, already had a fee above the allowance. This pass did not rebuild that exact transaction on the patched script. The line compares the fee with the allowance, so a fee that is already large enough still satisfies it. **B.**

The probe costs space. The redeem script grew from 7,073 bytes to 7,534. On the self-funded fixture, transient mass grew from 38,120 to 39,964, and the empty-block quotient on that fixture went from 26 to 25. The receipt claim stayed 135 bytes. **A** for those prints. `OpAdd` in `kaspa-txscript` 2.2.0 rejects a sum outside the signed 64-bit range. The cap of 8 does not change that. **A** for the opcode. **B** for never feeding the sum a huge input.

Receipt and Credit were not given their own redirect. The new lines sit above the mode branches, and the scenario's receipt and credit, with a zero allowance, still verified. **B** for a nonzero allowance in those two modes.

Escrows and oracles are examples in the 27 November post. The pinned Argent notes this desk searched describe consumes, emits, observes, and spawns. They do not contain an escrow chapter or an oracle chapter. The contracts in this repository are the vault, the receipt, and the inbox. The receipt is a one-shot claim of its full value to one committed script, and the upstream tests reject a diversion. This pass did not write a second program. The only Argent added here is the fee bound, and it is not in `1ceab424`.

The sum rule, as arithmetic. Sixty-four digits from 0 to 15 have to sum to 480. Two different vectors with that same sum cannot have every digit of the second at least as large as the first. The sums would then force the vectors to be equal, so some digit is smaller. The verifier only hashes forward, and hashing forward only makes a digit larger. A smaller digit needs a preimage. Two digits that must sum to 15 show the shape: an opening of (7, 8) does not hash forward to (8, 7). That is a reading of `contracts/ots.ag` and `src/ots.rs`. It is why one released signature does not open a second digest, if the hash does not invert and the digests do not collide. It is not a re-proof of WOTS+C, and it is not the 960-term bound. **B.**

## One-time keys

The covenant enforces one guard at a time. After a pay, the old public key no longer matches the stored guard, unless the owner installs a later guard that commits to that same key again. The contract cannot see the owner's files. One-time use is the wallet's job. The repository says this, including the RFC 8554 warning. **A.**

What the local signer actually does, from `chain-wallet.rs`:

- The master secret is 32 OS-random bytes, stored in the clear. On Windows the file takes the directory's ACL. Mode `0600` is Unix-only.
- Slot seeds are keyed BLAKE3 under `KOC1/wallet/slot` or `KOC2/wallet/slot`. The two profiles refuse each other's files. That test passed.
- Before a signature is returned, the process takes an exclusive file lock, writes a keyed binding of the transcript, and `sync_all`s. A second transcript on that slot fails. The same transcript returns the same salt and proof, because the salt counter starts at zero and the nonce key is derived from the seed and the transcript.
- A damaged reservation record fails closed and prints nothing on stdout. That test passed.
- Two processes racing the same file: one transcript wins, the other gets "different spend". That test passed on this Windows desk. **A.**

The parent-directory flush after creation is Unix-only. This pass did not cut power. **B** for durability across a crash on Windows. The lock and the fail-closed record are the part that was run.

Limits the code is honest about, and which this pass agrees with after reading it:

- A copy of the file, a restored backup, or a second machine with the same master can sign a different transcript with a key that already has a public signature. The type system on `SigningKey::sign` does not survive `from_seed`.
- KOC2's transcript omits the outpoint and the balance. Publishing the witness publishes the authorization for as long as that guard is current. A deposit does not burn it. A failed broadcast does not burn it either. Only a pay that changes the guard does.
- Rollover checks the fresh head against the guards in the current file. It has no memory of an older file. Reinstalling a guard that already has a published KOC2 witness makes that witness valid again, because the witness signs the covenant id and the guard. The credit test does show the other half: after the sender's guard rotates, the old credit witness is rejected. **A** for the omission in `Pay::transcript` and for that reject. **A** for the reinstall drill below: the same witness verifies again once that guard is put back on the same covenant id.
- A credit below the recipient's real minimum burns the key if it is signed anyway. The signer now asks for `--receiver-min` before a fresh credit reservation, and it checks that number before `reserve`. The number is whatever the caller types. **A** for the order in `sign_receive_payment`. **B** for the caller's view of the live vault.
- Changing the hash domains changes the signatures. The repository tells you to keep revision `eea0298` for journals from before the domain split. Two salts for one key, if both are ever released, give an attacker the earlier preimage on every chain where the digits differ. Deterministic grinding avoids that only while the grinding code stays the same.

Genesis binding matters for the inbox. The compact inbox checks covenant ids and matching script public keys. It does not re-check the Vault template itself. The safety argument is that this program's lineage has one live Vault, and a Receipt cannot continue. Their genesis helper rejects an extra member in the funding group, and that test passed. Choosing some other id does not import those rules. **A** for the tests that passed. **B** for KIP-20 as a whole. This pass did not re-read the KIP from top to bottom.

P2SH commits with unkeyed BLAKE2b-256 (`kaspa-txscript` 2.2.0 `standard.rs`). Covenant ids in `kaspa-hashes` 2.1.1 are keyed BLAKE2b under `CovenantID`. The v1 transaction id is keyed BLAKE3 under `TransactionV1Id`. The one-time signature itself is BLAKE3. Three hash functions, three jobs. A script substitution against an honest P2SH output is a BLAKE2b collision, which is outside the BLAKE3 reduction. The repository says this. **A** for the three constructions in those files.

## The reduction, as far as an SI reading can see

The note gives, for one fresh key and at most one classical signature,

```text
Pr[fresh-transcript forgery] ≤ Adv_PRF + Adv_CR + 960 × Adv_iOW
```

The 960 is 64 lanes times 15 depths. The argument is the standard one: replace the keyed seed expander by a random function, and embed one inversion challenge in a guessed lane and depth. Quantum evaluation of the public hash is allowed. The signer is queried classically, once. This pass did not mechanize the proof. Astra is credited in the file, with a second AI review, and the file says a human review is pending. Treat the bound as their claim. **B** for "the shape matches the Winternitz theorem they cite." **C** for any numerical security level.

They also say the collision term is loose. A generic quantum collision attack makes that term uninformative long before a targeted preimage does, and a collision at an unrelated input does not spend this vault. This pass has nothing to add to that caution, and nothing to subtract. No bit strength is stated here on purpose.

What the bound does not cover, already listed by them and repeated because the tweet is shorter than the file:

- two signatures from one seed
- many vaults, and the attacker's choice of which vault to hit
- a wallet master reduced to many slot seeds (they add another PRF term for that)
- a covenant id copied into a second genesis
- the assembler's choice of where the allowance goes (that is inside the signed intent, so it is not a forgery under their definition)
- consensus around the UTXO set, MuHash included

## The engine, a race, and one TN10 payment

The payment storm was already finished. This pass left `kaspad` pid 17296 and `kaspa-miner` pid 42912 running. It did not restart them. The client that answered was `127.0.0.1:17210`, `serverVersion` 2.1.0, synced. An earlier draft of this page named pid 14252. That process was already gone.

`opcodes/mod.rs` was compared after stripping carriage returns. The SHA-256 is `201d69b5a8de3db27b94b3e850a7ee62c4920532886c1d19544baed7fd163731` for the v2.1.0 tag file, the extracted 2.1.0 crate (git `ba5ddcd9a059fd90e163254eb07b3dedba9208f9`), and the 2.2.0 registry file. **A.** The rest of the crate diff, read earlier, is the RISC Zero precompile deprecation. These vault scripts do not call it.

Cargo will not select `kaspa-txscript` 2.1.0: that crate is yanked. Pointing at the extracted crate then stopped on `risc0-circuit-recursion` 4.0.4, also yanked. This desk did not link the 2.1.0 library. **A** for those two resolve errors. The running binary is the 2.1.0 check that was actually available.

The upstream demo signs its ordinary input with secp256k1 key 1. That address is `kaspatest:qpumuen7l8wthtz45p3ftn58pvrs9xlumvkuu2xet8egzkcklqtes5z8rkmpd`. It already held other outputs. This desk did not spend those. It sent 21,000,000,000 sompi from the desk wallet to that address and spent only that new output.

| Step | Transaction | Result |
| --- | --- | --- |
| Fund, output 0, 210 tKAS | `e5286eac500d305f4b2a861ddfe486e5153d4d8725b09e6c32763a4cf80e8be1` | Accepted. Fee reported by the sender was 207,800 sompi. |
| Vault genesis, 200 tKAS, covenant `fc9da2c78d0c957a07fdfb33f3d752d94360d0d944e3a13119f710a6b4ec1c63` | `8436482776ab697c85a54b8db4eb5a24f6a47af5dc47e6d2272e53d1088fd1fd` | Node accepted it. The id from `kaspa-wasm` 2.0.1 matched the Rust id. |
| Self-funded pay, allowance 50,000,000 sompi | `155601a615eb17fd5e6028ca7bda51acb31de9011399d40456d388b345359d14` | Node accepted it. It then left the mempool. Output 1, 1,000,000,000 sompi, is unspent at DAA 639726890. |
| Same seed, allowance 70,000,000 sompi | `a1c92bce85dea2562907c40545782d08636cd2dc5b517c177afcefc042901f3a` | Rejected: the genesis output was already spent in the mempool by the first pay. |

The local VM had already accepted both pays. The node kept one. **A** for that race. The 2.1.0 binary verified the one-time script far enough to take the transaction into a block. **A** for that inclusion. This was one quiet-network race, not a congested block.

The successor on that live pay is the repeated byte `0x53`, not a key this desk can sign. The continuation, 18,950,000,000 sompi, stays in the vault. The ordinary 1,000,000,000 sompi is back on the public key-1 address. It was already mature when this desk looked (virtual DAA 639730122, output DAA 639726890, user maturity 100). A return through `createTransactions` answered "Insufficient funds" and was left there. The other outputs on that address were not touched.

Three more VM runs, then the clone was put back to `1ceab424`:

- Restoring the spent guard on the same covenant id made the original witness verify again. The same signature script replayed. Against the rotated guard, that witness failed. Covenant `07ad8da18e45d9fedeec54fb2bff871cc18b79f43df3df0a94b836a2da068219`, first pay `173c135ac780e33c53cded9c916a3631b27610059426430b39b5cc3959e6a941`, replay `8207b3c940a38d840194b6c8f2be9ea171ba4824624ea6a4eb807adf074c7524`. **A.** The repository already warns about this. The drill is the execution of that warning.
- One seed authorized two transcripts, allowance 0 and 40,000,000, and an unsigned deposit also spent the same outpoint `(cc02863f708848e72c64e44400c4ac9247bb1bbc11c19b86912b379ad6d32822, 0)`. Quiet `12e01803003b3e5954ea63b6ec0cd7b52fbc8ac69fcf4d1a57224a2aaa973657`, surplus `f7e143c590f06428ccd1f5432e8055d84c6a8d8ebb43031fb1a04d9e30664f94`, deposit `e0451816affbbefe3dcca7d998d9cabea1b8e8a76ff895724ea965fd304386fe`. **A.** The script does not remember that the seed already signed. The wallet file is what refuses the second signature.
- Twenty-seven self-funded pays were built. Each was compute 12,060, transient 38,120, storage 1,011. Twenty-six sum to transient 991,120, compute 313,560, storage 26,286. The twenty-seventh crosses the transient limit of 1,000,000 first. The limits are `MAINNET_PARAMS`. **A** for the built sum. The same crate's testnet-10 constants matched these numbers in the earlier reading of `params.rs`. **B** for that match. Hour 19 on 4 December asked the live node, after the mempool had drained. Twenty-six fit in one chain-block body. Live storage on those amounts is 8,602, not this row's 1,011. Transient mass still binds. The table is `attempts/2026-12-04/19/1.md`.

## Where the one-time rule broke

Attempts are logged under `attempts/2026-12-03/18/`. Two witnesses from one seed left a 59.67-bit grind. That grind missed. Seven witnesses from the same seed left 20.14 bits. Trial 541698 produced a third transcript that `verify_v2` accepted. The seed was not used to build that proof. The same seven chain words, hashed only forward, then paid a vault the owner never signed. The script engine accepted it on trial 290835. Transaction id `258671768273d0404169461e5cf1fcd4b3fac32772ea93f7e786bf6b7ec5f2c1` (the id does not cover the signature script). Covenant `f9a62482f5df0f9327969f116df120230a9ae22da4a8599420543b352e3d52d6`. **A.** Nine witnesses also worked, earlier in the same hour, and are attempts 2 and 3. This was not broadcast.

Hour 19 attempt 1 measured the same prefix envelope on 40 seeds, eight signatures each. The transcripts append the seed hex, so they are not the hour-18 strings. One signature stayed at 256 bits on all 40. The cheapest five-signature prefix was 19.88 bits, on seed `0x06` repeated. The cheapest four-signature prefix was 24.09 bits. The table is `attempts/2026-12-03/19/1.md`. That attempt did not grind a salt. **A.**

`docs/cryptography.md` at `1ceab424` states the reduction for an attacker who chooses at most one classical transcript. The same page says a second signature can reveal earlier positions on some chains. Hour 20 attempt 1 is that second case, on the same 40 fixture seeds, carried out to twelve signatures. Every seed is at or under 40 bits by four signatures, under 32 by five, under 24 by seven, and under 20 by nine. Two signatures stay above 54 bits. The cheapest four-signature prefix is 24.09 bits, seed `0x05` repeated. `verify_v2` accepted the non-payment bytes `koc2-measure-third` for that prefix at trial 13397716, and for the cheapest five-signature prefix at trial 350363. Floor strings and the crossing counts are in `attempts/2026-12-03/20/1.md`. No vault payment was built in that attempt. **A** for the counts. The one-transcript reduction is the published scope, not a result this table overturns.

Hour 20 attempt 2 submitted three transactions to the running TN10 node, kaspad 2.1.0. The owner signed the pay. Genesis `c172983e656fa34562a30ac6192a0122bbf26848bf970a3d74f8f6a1d3ca37a7` was accepted. A witness of that same pay whose digits sum to 479, id `ad484b992be78e7e0725c19e0fe593f5003bc8b1cf0c02b1a88764d11c2bc21b`, was rejected: the signature script left a false stack entry. That witness also carried a one-byte payload, and `native_spend` requires payload length 0, so the empty-payload measurement is attempt 3. The honest pay `153c8c0b48960300fa2066a002949187850ef919433f83e16fdd6984e9e83246` was included at DAA 639908161. Its 20,000,000 sompi allowance is output 2, and the 50,000,000 sompi fee is a separate sponsor input. That is the split `docs/receive-wallet.md` already describes. Covenant `d44b5e36d46863b78c8aabe638df4bd69d2a11759573eb71c10f764a42ecd794`. **A.**

Hour 20 attempt 3 ran on that same covenant. An empty-payload witness with digit sum 479, id `eff8d479cafb9396b83c291823307e220f89f5f1f8e85a9e27cb455de6d382a3`, was rejected: `script ran, but verification failed`. The terminal key reinstalled the original guard, an unsigned receive restored the 130,000,000 sompi balance, and the hour-20 witness was accepted again as `9a938578646ba1456e3ba23cec8472ac6f08d87eed5fa4944c56e629b679db14`, included at DAA 639925110. Its continuation script matches the original output. **A.** `docs/wallet.md` already says that restoring a guard revives a published witness. The replay is the original transcript. The table is `attempts/2026-12-03/20/3.md`.

Hour 21 attempt 1 received that continuation back to 130,000,000 sompi, id `9f886a152da1827873c95155a035fc92716e3bf7a3fe41c9152e5c3fc03fbd2a`, included at DAA 639929247. The same hour-20 witness then failed: `previous` is now the stored guard, and `pay` requires those two words to differ. Id `c0462b60b7488dcf098e1bdb304858e91ba6a14edfa74e756f31e01738d6ef36`. A terminal-key pay with payment 20,000,000 and allowance 50,000,000 was included at DAA 639929482 as `b75e13e34c3a41b1647947c2e1a3a63848955d1ac5e1a0809a5a73d5704922f4`. The allowance is its own output. The fee is the sponsor. **A.** The table is `attempts/2026-12-03/21/1.md`.

Hour 21 attempt 2 funded the inbox for that covenant. The address is `kaspatest:pqfkvmg5h3rwjw58knmec8q2ane42xddnf2dk6xxm8gelemhpllqx6alymjgl`. kaspad 2.1.0 rejected a one-sompi short credit, a second inbox input, a continuation of 59,000,000 sompi, and a continuation whose guard was the previous guard. It included the full 100,000,001 sompi sweep as `4bd49955b4f27390a752c392793da577bd86396bd48cef4fc63119ae86959156` at DAA 639954074. The continuation is 160,000,001 sompi on the same head-guard address. That transaction has no owner transcript. A second sweep credited the 20,000,000 sompi deposit plus an 80,000,000 sompi sponsor supplement and also paid 10,000,000 sompi to an ordinary sponsor output. Id `415df38ffee5e9919a028840e4a40de52d2c59fe7f0bb3d5227904c77895d225`, included at DAA 639954250. The vault is now 260,000,001 sompi. The kept sweep's compute, transient, and storage masses are 9,481, 30,604, and 0. **A.** The table is `attempts/2026-12-03/21/2.md`.

Hour 22 attempt 1 spent that vault into one receipt. The owner signed one mode-1 transcript, allowance 0. Pay `ecd8bd7c363bff533de26a9fa3567ac5428a23e4f70da3436114ca1a967a5649` was included at DAA 639968932. The continuation is 120,000,000 sompi on the middle-guard address. The receipt was 140,000,001 sompi. kaspad 2.1.0 rejected a short value, a tall value, the desk script, a covenant on output 0, a same-id output authorized by the receipt, a third input, the receipt at input 1, the continuation used as the fee input, a one-byte payload, and lock time 1. A script version of 1 was rejected as non-standard before the receipt script. A sponsor-authorized copy of the live covenant id was rejected with the genesis hashing error. A sponsor launch of a different covenant id, `5052b8767895dbd3fe9bf6f861ea041a58d7b283e1be15402f14fb42bd5c9c42`, passed the local VM and was not submitted. The kept claim is `b70638cdec375116fcbd8ce2932239de7d3a383b6eb6e214d0cf404563ad601e`, included at DAA 639977528. Output 0 is the full 140,000,001 sompi on the signed script. Two further outputs of 10,000,000 sompi come from the sponsor. The receipt address is empty. The continuation is unspent. **A.** The table is `attempts/2026-12-03/22/1.md`.

Hour 22 attempt 2 opened a second vault and credited it. Upstream was still `1ceab424`. Genesis `7a3d52fd5a2afeee811d3d762c6ada39b92a3540dddbc6c8c01f5895e862dbe3` was included at DAA 639984571. The new covenant is `16b7a7328f14dac8a59ccbe2adf9442b90228ec49e178b975442d11625f3dbdd`, 30,000,000 sompi. The terminal key signed one credit of 100,000,000 sompi. kaspad 2.1.0 rejected a short increase, an increase one sompi above the signature, a destination that names the sender, and a receiver placed before the sender. The kept credit is `41de2736d985f7cc2a828e9728e38dbcf8557ed4b7aff99bec5baa9c018d5e82`, included at DAA 639984795. The sender remains covenant `d44b5e36…` with 20,000,000 sompi on the head-guard address. The receiver holds 130,000,000 sompi. Its guard is 32 bytes of `0x44`. This desk has no key that links to that guard, so those sompi stay. Compute 20,864 and transient 67,456 match the credit row in `docs/receive-vault.md`. Storage on these amounts is 274,519. The mismatched witness uses the same id, because the id excludes the signature script. The node rejected that witness and then accepted the honest one. **A.** The table is `attempts/2026-12-03/22/2.md`.

Hour 23 attempt 1 signed one direct transcript on that 20,000,000 sompi head-guard output. Payment 19,000,000 sompi, allowance 0, continuation 1,000,000 sompi, previous guard the middle word. The local vault script passed. Storage mass was 3,952,631. kaspad 2.1.0 rejected it: `transaction storage mass of 3952631 is larger than max allowed size of 500000`. Id `066c3adcf12f5ab20d88497b6a42debe940e2fe9b67a2305602aef57b891783e`. The same id with `previous` equal to the stored guard failed the script. Gas 1, id `2b996c301b5b0a5ab3a6bffcadff4e16bc4724a93b795029cc4849d14a8ab0aa`, was rejected because a native subnetwork must use zero gas. The same proof with a 10,000,000 / 10,000,000 split, id `9253c2002a5bb675ba55f7e936357c0808ae42e778046e1a940c9af87dd7eddd`, failed the script. That split's storage mass is 400,000. The vault is still 20,000,000 sompi. **A.** The table is `attempts/2026-12-03/23/1.md`.

Hour 23 attempt 2 copied that same owner witness and added ordinary inputs of 2,100,000 sompi. The vault script still passed, at 182,572 units. Seven extra inputs left storage mass at 1,866,262, because more than two inputs use the arithmetic mean rather than a harmonic credit per input. Twelve extra inputs left storage mass at 9,658, with compute 40,228 and transient 44,552. That shape was not submitted. The wallet generator refused to create a 2,100,000 sompi output. The node was not listening afterward, and it was not restarted. **A** for the local masses. The table is `attempts/2026-12-03/23/2.md`.

On 4 December, hour 18, kaspad 2.1.0 pid 19228 was already up on testnet-10. Sensor lanes 1850–1859 were paying 2,220 sompi per SDK mass, about 11,680 transactions a minute on the sampled lane, with fee rejects at zero. The mempool held 919,160 transactions at the genesis submit and 805,107 at the payment submit. Genesis `61691c94e6ae4361c75d4ccbe96a15dcf3891051e4525f4c5af78cb66fe0be89` opened covenant `c2f82e650331fa51760940ddfeefac48d1cf5b07886e3a166d5fec7f5c632c3c` with 1,200,000,000 sompi and was accepted on the first poll, 2,016 ms later, at DAA 640689725. Storage bound that fee: normalized mass 6,137, fee 136,263,600 sompi, rate 22,203. One direct transcript then paid 200,000,000 sompi and left the allowance, 423,154,200 sompi, as the fee. Compute 12,060 and transient 38,120 match the published self-funded row. Storage on these amounts is 8,602, so normalized mass is 19,060. The rate on that mass is 22,201. The SDK mass is 11,101, which is rate 38,118. Id `5725c8f820e87e64fc6e96eb9b42b3bf2fe0f508fb6eaa7a57d7907f7514a545` was accepted on the first poll, 2,010 ms later, at DAA 640694913. The accepting block's own 308 transactions sum to compute mass 498,568. The payment is among the 1,279 accepted ids and is absent from those 308. Continuation 576,845,800 sompi is unspent. The wallet slot is bound. **A.** The table is `attempts/2026-12-04/18/1.md`.

Hour 18 attempt 2 sampled the same node again. Over 10.016 seconds virtual DAA moved from 640709638 to 640709753, 11.48 per second, and the blue score from 629041684 to 629041793, 10.88 per second. Six selected-parent blocks each carried 308 transactions and compute mass 498,568. The mempool in that window was 830,423 then 805,699. The node's 18:48:35 log line records 90 blocks and 27,654 transactions in its own 10 seconds, average mass 57,279.6 storage, 497,525.6 compute, 323,652.1 transient. Lanes 1880–1889 were still priced at 2,220 sompi per SDK mass. Their logs then show the coin pools reaching 0, fee rejects still 0, and by 18:52 local those ten processes were gone. This pass did not stop them. Two ordinary payments of SDK mass 1,690 were submitted together into a mempool of 727,299. Fee 3,754,020 sompi, rate 2,221, was first seen at 55,287 ms, accepting DAA 640711111. Fee 7,000,000 sompi, rate 4,142, was first seen at 6,056 ms, accepting DAA 640710579. Both accepting blocks sum to compute 498,568 across 308 transactions, and neither payment is in that body. On a 70,000,000 sompi coin the SDK rate peaks at 4,338, so 22,200 cannot be bought: past 7,000,000 sompi the storage mass grows faster than the fee. **A** for these counts. Mainnet cost stays **B**. The table is `attempts/2026-12-04/18/2.md`.

On 4 December, hour 19 attempt 1 asked whether twenty-six of the same self-funded payment fit one chain-block body once the mempool had drained. The probe found the mempool at 0. The twenty-six payments were submitted together into a mempool of 5, priority feerate 100. Each is compute 12,060, transient 38,120, storage 8,602, normalized 19,060, fee 423,154,200 sompi, rate 22,201. Script units ran from 182,437 to 182,793 and the three masses did not move. All 26 were present on the first poll, 527 to 535 ms, accepting DAA 640732263. Chain block `15f942996d4177da1eb383267bd3bd3b3ed7c3b1b0ff5512d8644834b0f08c8b` at DAA 640732262 holds 27 transactions, 26 of them these payments, so the other is the coinbase. The next chain block `539c3fdb8b5a0e31faad75edc7e480ca3bba123cc7547cd25d87e71e520ef6f5` at DAA 640732263 has 53 transactions in its own body and none of these payments, and its accepted-id list has 27 ids of which 26 are these payments. The twenty-six sum to transient 991,120, compute 313,560, storage 223,652. A twenty-seventh copy would be transient 1,029,240 and was not submitted. Wallet slots 2 through 27 are bound. **A.** Mainnet cost stays **B**. The table is `attempts/2026-12-04/19/1.md`.

On 8 December, hour 12, a fetch of `origin/master` returned `d04d0fd`, two commits after `1ceab424`. The vault and inbox contract blobs are unchanged. Argent is now git revision `a7675a3` instead of the local `427df7f` checkout. `cargo test --locked --all-targets` at `d04d0fd` passed 41 tests, including the new unbound-inbox test and the checks that the checked-in Vault script and the published inbox address still match the compiler. A local pricer reproduced the hour-19 payment at rate 22,200, and at rate 500 the same payment still normalizes to 19,060 because transient mass binds it. The desk kaspad, pid 25032, was importing the UTXO set. Virtual DAA was 0. Nothing was broadcast. **A** for the tests, the blobs, and the two prices. **B** for the packer rerun and for live delay. The table is `attempts/2026-12-08/12/1.md`.

On 8 December, hour 15, that same kaspad reported `isSynced` true. The pay submit found the mempool at 7 and every fee bucket at 100. One coinbase is about 275,000,000 sompi, so each vault genesis spends six of them. Thirty-two new vaults were included at DAA 644,033,020. Slots 2–27 then paid at rate 22,201, fee 423,154,200 sompi. Slots 28–33 paid at rate 500, fee 9,530,500 sompi. Both rates still normalize to 19,060. Two non-chain blocks at DAA 644,033,643, `0797724d…` and `25228319…`, each hold all 26 high-rate payments and the same ids. Compute 313,560 and storage 223,652. Transient of that set is 991,120. Chain block `963d4f4c…` at DAA 644,033,646 accepts those 26 and holds the 6 low-rate payments in its own body of 14. Chain block `d259ba22…` at DAA 644,033,648 accepts the 6. The chain block on the same parent as the two side blocks, `af64b37c…`, holds one transaction and is timestamped 270 ms earlier. The payment bodies are not compute-full. A 27th payment was not submitted. **A** for the bodies. **B** for reading the split as a feerate sort, because the 26 already fill the transient limit. The table is `attempts/2026-12-08/15/1.md`.

On 8 December, hour 16, `origin/master` was still `d04d0fd`. The same kaspad was synced. Around 16:20 the mempool was 0, virtual DAA rose by 104 in 10.01 seconds, and every fee bucket was 100. The two hour-15 side blocks carry the same 27 ids in the same order. Forty new vaults, slots 2–41 of a new wallet, were accepted from non-chain body `e6364e3ab7c30cbfbb2a58f80a8a9e8788609c3d977c71f5ae6b7860e0fd8fc2` at DAA 644,083,738. The pay submit found the mempool at 0. One shuffle, seed `2026120816`, put all 40 payments in one `Promise.all`. The first 26 of that start order are 14 high and 12 low. Chain body `43c6ae64459abccd32f7ecb6eadff8ad71cb60f1ad86427c38f8b0d8ebba44fe` at DAA 644,084,197 holds one other transaction, then all 20 rate-22,201 payments, then 6 rate-500 payments. Compute 313,560. Storage 206,276. Chain body `fa340a5baf4f32ea5c675fc0c348b20e34ddcdaefc76b8f88321ac9511d46814` at DAA 644,084,198 holds the other 14. The bodies are not compute-full. A 27th payment was not submitted. **A** for this body. The local packer is still **B**, and it had named this row before the broadcast. Recovery at `d04d0fd` is still the design note in `docs/wallet.md` and no contract code. The tables are `attempts/2026-12-08/16/`.

Hour 16 attempt 11 fetched `origin/master` again and it was still `d04d0fd`. On the pin, the compiled nibble snippet matched a plain nibble sum on 167,584 seven-byte inputs and on 20,000 padded digests. The Vault redeem script is 7,073 bytes. Bytes 896 through 6717 are 64 copies of the endpoint, 5,822 bytes, holding 960 `OpBlake3` opcodes. A sum-480 signature executes 480 of those hashes. Thirty-two fixture self-paid payments used 182,423 to 182,815 script units and all committed budget 18. The page is [16/11](attempts/2026-12-08/16/11.md).

Hour 16 attempt 12 metered one of those fixture payments. The engine reported 182,504 script units and the opcode charger matched it. Dup was 77,299, Blake3 was 33,149, cat was 31,357, and the two Blake2b calls on 7,073-byte inputs were 28,356. The 256 endpoint bodies occupy bytes 894 through 6719. A digit's taken branches cost 96, 160, 288, or 576 units for one, two, four, or eight hashes, and every copy of a digit on this signature agreed. Across every sum-480 bag the body total is 34,560 to 37,120. The page is [16/12](attempts/2026-12-08/16/12.md).

Hour 16 attempt 13 counted the compiled Vault script: two `OpBlake2b` opcodes, at bytes 6,860 and 6,971, and two signature-script slices. The direct payment executed one of those hashes. Its input was 7,073 bytes and was not the redeem script. `become` lowers to `validateOutputState`, which hashes the prefix and suffix of the current script around the new state and requires the continuation output to commit to that image. The two slices were 6,998 bytes, so the inserted bytes are 75. The two state fields encode as 42. The page is [16/13](attempts/2026-12-08/16/13.md).

Hour 16 attempt 14 counted the state span. It starts at byte 1 and is 75 bytes: a 32-byte push, another 32-byte push, and an 8-byte push. The compiled fields are `gen__receipt_template`, `guard`, and `min_receive`, in that order. The first of those is not in the authored `VaultState`. The artifact calls it the Receipt template. In the unconstructed script all three payloads are zero. The continuation hash pushes 7,073, then `Op1`, then −6,997. The slices are 1 byte and 6,997 bytes, and the other 75 are this slot. The page is [16/14](attempts/2026-12-08/16/14.md).

Hour 16 attempt 15 asked the builder for a Vault. The generated field was 32 bytes and equalled Receipt's compiled template hash. A second guard left that word in place and changed the guard push. The handle prefix is 34 bytes: the 1-byte script prefix plus that 33-byte template push. The open remainder is 42 bytes. The page is [16/15](attempts/2026-12-08/16/15.md).

Hour 16 attempt 16 built one local self-paid direct payment and ran it. The successor script is the spent script with bytes 1 through 75 replaced by the new state. Output 0's scriptPubKey is the hash of that successor. Both scripts carry Receipt's template hash in bytes 2 through 33. The engine reported 182,567 script units, inside the band on [16/11](attempts/2026-12-08/16/11.md) and not the 182,504 total on [16/12](attempts/2026-12-08/16/12.md). The page is [16/16](attempts/2026-12-08/16/16.md).

Hour 16 attempt 17 built the receipt-shaped payment on the same local keys. Three Blake2b inputs ran: the spent script, the successor, and a 135-byte Receipt script. Output 1 commits to that receipt script. The engine reported 184,441 script units. The page is [16/17](attempts/2026-12-08/16/17.md).

Hour 16 attempt 18 built that receipt payment again and claimed the receipt. The claim engine accepted both inputs. The receipt input used 878 script units and committed compute budget 0. The sponsor input used 100,001 script units, one default sigop plus 1, and committed budget 10. The witness redeem equals the materialized 135-byte Receipt script. The local calculator reports compute mass 2,234, transient mass 2,056, and storage mass 0. The page is [16/18](attempts/2026-12-08/16/18.md). The payment's vault input was not executed in this pass.

Hour 16 attempt 19 metered that same claim. The receipt input's 878 units split into 303 for the pay-to-script-hash check of the 135-byte script and 575 for the receipt script. The Blake3 input was 36 bytes. The sponsor's 100,001 units are one `OpCheckSig`: the sigop plus the one-byte true it pushes. The charger matched the engine on both inputs. The page is [16/19](attempts/2026-12-08/16/19.md).

Hour 16 attempt 20 metered the same receipt payment as attempt 17. The engine again reported 184,441 script units, and the charger matched. Bytes 6,910 through 7,002, the 93-byte branch, cost 1,465. Bytes 325 through 476, the 152-byte branch, cost 219. The 1,465 includes the Blake2b of the 135-byte receipt script and a 118-byte Blake3. The 219 includes a 36-byte Blake3. The page is [16/20](attempts/2026-12-08/16/20.md).

Hour 16 attempt 21 priced the 24-byte if at bytes 6,780 through 6,803. On the attempt-20 payment the body cost 0. On a second local receipt payment, whose guard is the link of the zero word and the payer key, the body cost 316. The condition at bytes 6,768 through 6,779 cost 316 on both. The engine totals were 184,441 and 184,641. The page is [16/21](attempts/2026-12-08/16/21.md).

Hour 16 attempt 22 priced the 84-byte if at bytes 391 through 474. On the receipt payment it cost 0. On a direct payment the branch before `OpElse` cost 146, and the else cost 0. The 152-byte window cost 148 on that direct payment. The engine totals were 184,441 and 182,607. The page is [16/22](attempts/2026-12-08/16/22.md).

Hour 16 attempt 23 ran one local credit payment. The sender input used 182,724 script units. The else of that 84-byte if, bytes 418 through 473, cost 329. The direct side charged 0. The receiver input was not executed. The page is [16/23](attempts/2026-12-08/16/23.md).

Hour 16 attempt 24 compared the executing Blake3 inputs on the attempt-20 payment. The 36-byte input was the versioned destination. The 73-byte input was the real link, not the zero-word link. The 118-byte input was Receipt's template encoding, prefix 1 and suffix 101. The engine again reported 184,441 script units. The page is [16/24](attempts/2026-12-08/16/24.md).

Hour 16 attempt 25 compared the 73-byte inputs on both payments from attempt 21. The matching guard executed the previous-word link only. The zero-word guard executed that link and the zero-word link. The engine totals were 184,441 and 184,641. The page is [16/25](attempts/2026-12-08/16/25.md).

Hour 16 attempt 26 compared the executing equals on the direct payment. One compared the versioned destination on both sides. One compared two 32-byte zero words. Five other 32-byte equals were not a zero pair. The engine again reported 182,607 script units. The page is [16/26](attempts/2026-12-08/16/26.md).

Hour 16 attempt 27 classified the other five 32-byte equals on that direct payment. One compared the guard on both sides. One compared two copies of a word that was not the previous word, the covenant id, Receipt's template hash, the payer key, or the next key. Three compared two different 32-byte words. The engine again reported 182,607 script units. The page is [16/27](attempts/2026-12-08/16/27.md).

Hour 16 attempt 28 compared that unnamed pair with the pay-to-script-hash of the vault input's 7,073-byte redeem push. The equal compared that hash on both sides. One zero pair, one guard pair, and three unequal pairs stayed as on attempt 27. The engine again reported 182,607 script units. The page is [16/28](attempts/2026-12-08/16/28.md).

Hour 16 attempt 29 named the three unequal 32-byte equals on that direct payment. One compared `previous` with a zero word. One compared the covenant id with a zero word. One compared the guard with `previous`. The next executing opcode after each was `OpNot`. The engine again reported 182,607 script units. The page is [16/29](attempts/2026-12-08/16/29.md).

Hour 16 attempt 30 followed the guard equal on that direct payment. The only 73-byte Blake3 input was the real link, `KOC1/link` then `previous` then the payer key. The zero-word link was not hashed. `OpCat`, `OpBlake3`, `OpData1`, and `OpPick` ran, and the next equal compared the hash with a picked copy. Both sides were the guard. The engine again reported 182,607 script units. The page is [16/30](attempts/2026-12-08/16/30.md).

Hour 16 attempt 31 decoded the two numeric equals [16/22](attempts/2026-12-08/16/22.md) left in the mode window. Byte 385 compared 0 with 0. Byte 390 compared 0 with 0, and it is the opcode immediately before the if at byte 391. The redeem walk stayed aligned across 6,640 opcodes. The engine again reported 182,607 script units. The page is [16/31](attempts/2026-12-08/16/31.md).

Hour 16 attempt 32 read the numeric equal immediately before that window. Byte 324 compared 1 with 0, and it executed. Byte 329, inside the if, did not execute. Four earlier numeric equals executed: 1 with 1 at byte 260, and 0 with 0 at bytes 264, 283, and 287. The engine again reported 182,607 script units. The page is [16/32](attempts/2026-12-08/16/32.md).

Hour 16 attempt 33 read the opcodes around those four equals. Byte 260 tests the transaction version against 1. Bytes 264, 283, and 287 test lock time, gas, and payload length against 0. Each equal is followed by `OpVerify`. The engine was not run again. The page is [16/33](attempts/2026-12-08/16/33.md).

Hour 16 attempt 34 read the opcodes between those checks on the same redeem script. Bytes 266 through 272 widen a zero to 8 bytes and compare it with the input sequence. Bytes 273 through 280 compare the subnet id after a substr whose visible push is 20. The engine was not run again. The page is [16/34](attempts/2026-12-08/16/34.md).

Hour 16 attempt 35 read the opcodes from that payload-length equal through the mode if on the same redeem script. The covenant id is compared and then negated. A pick is tested greater than zero. Two further inequalities follow. A pick is tested greater than or equal to zero. The engine was not run again. The page is [16/35](attempts/2026-12-08/16/35.md).

Hour 16 attempt 36 read the direct side of that if, bytes 392 through 416. It adds 1 to the authorized output index, checks the output covenant id and the output script, and reads the output amount. `OpElse` is at byte 417. The inner if ends at byte 474 and the outer if ends at byte 476. The engine was not run again. The page is [16/36](attempts/2026-12-08/16/36.md).

Hour 16 attempt 37 read the credit side, from `OpElse` at byte 417 through `OpEndIf` at byte 474. It compares a picked word with 2, adds 1 to an index, reads the input covenant id, checks two inequalities, compares the destination, checks the authorized-output count, compares the output script with the input script, and subtracts the amounts. The engine was not run again. The page is [16/37](attempts/2026-12-08/16/37.md).

Hour 16 attempt 38 read the link check on the same redeem script. Bytes 6770 through 6779 hash one link and negate the equal. The if at byte 6780 begins with the 9-byte tag `KOC1/link` and ends at byte 6803 with `OpVerify` and `OpEndIf`. The engine was not run again. The page is [16/38](attempts/2026-12-08/16/38.md).

Hour 18 attempt 1 added one test to the receive-vault tests at `1ceab424`, ran it, and removed it. Two local vaults shared one head and one fixture seed. Their covenant ids differed. Each direct payment, allowance 0, verified on the vault it named. Each witness failed on the other vault with `input 1 script failed: script ran, but verification failed`. The vault inputs used 182,585 and 182,636 script units. `SigningKey::from_seed` was called twice, so the wallet journal was not on this path. Nothing was broadcast. The page is [18/1](attempts/2026-12-08/18/1.md).

Hour 18 attempt 2 used the same local harness on a receipt and on a credit. The allowance was 40,000,000 sompi. Each redirected payment verified with that amount on an output that has no covenant, a fee of 50,000,000 sompi, and the same vault signature script as the build whose fee was 90,000,000 sompi. The fee-bound patch was not compiled. Nothing was broadcast. The page is [18/2](attempts/2026-12-08/18/2.md).

Hour 18 attempt 3 compiled that fee line, then removed it. On a receipt and on a credit, a fee of 5,000,000 sompi with the 40,000,000 sompi allowance on an ordinary output failed the vault script. A fee of 50,000,000 sompi with that output verified, and the vault signature script matched the honest build, whose fee was 90,000,000 sompi. Nothing was broadcast. The page is [18/3](attempts/2026-12-08/18/3.md).

Hour 18 attempt 4 compiled the same line again. The fee and the side output were both 40,000,000 sompi. The receipt verified, and the credit verified. Each vault signature script matched the honest build, whose fee was 90,000,000 sompi. The line was removed. Nothing was broadcast. The page is [18/4](attempts/2026-12-08/18/4.md).

Hour 18 attempt 5 re-ran `vm_rejects_modified_signed_payments` at `1ceab424`. The test passed. It rejects a KOC1 witness replayed onto a different transaction id, and one replayed onto a different output index. Nothing was broadcast. The page is [18/5](attempts/2026-12-08/18/5.md).

Hour 18 attempt 6 did not run the VM. It added the published inbox sweep to the findings map and split the allowance section so the three patched fees can be read apart. The page is [18/6](attempts/2026-12-08/18/6.md).

Hour 18 attempt 7 did not run the VM. It recorded that the allowance redirect is inside the signed intent under the reduction's own list, and that the two-vault measurement is two vaults. The page is [18/7](attempts/2026-12-08/18/7.md).

Hour 18 attempt 8 added one library test at `1ceab424`, ran it, and removed it. The example handoff hash reached a nibble sum of 480 at trial 22 and the endpoint arithmetic returned the public key. `sign` and `sign_v2` of that preimage verified in their own domains and failed that recovery. The same seed's KOC2 pay verified, and its transcript does not contain the fixture transaction id. The test also priced the `pq-checksig` equivalents on this crate's meter: one stateful check is 800,000 script units, budget 80. Nothing was broadcast. The page is [18/8](attempts/2026-12-08/18/8.md).

Hour 18 attempt 9 added one library test at `1ceab424`, ran it, and removed it. It called `calc_schnorr_signature_hash` on the six flags. The controller's SINGLE hash stayed when the drawn successor script changed, because that script is output 0 and the controller is input 1. ALL and the transaction id moved. ANYONECANPAY stayed when the account outpoint changed. The same run recorded the allowance output against the fee: ALL moved and NONE stayed. Nothing was broadcast. The page is [18/9](attempts/2026-12-08/18/9.md).

Hour 18 attempt 10 added one library test at `1ceab424`, ran it, and removed it. With the output bound to the account input under the id that input already holds, `OpAuthOutputCount` of the account was 1 and the controller's was not. The input amount equalled the output amount. One sompi less failed. Binding the same output to the controller under the account id failed context construction. Nothing was broadcast. The page is [18/10](attempts/2026-12-08/18/10.md).

Hour 19 attempt 1 added one library test at `1ceab424`, ran it, and removed it. The published one-input and two-output requires are false on the drawn fixture, and output 1's covenant id is out of bounds. The account value check still passes when a zero-value output carries the same id and a different script byte. Shrinking the output to the controller's amount passes the controller's value check. A controller entry that already carries the account id can authorize the output. Nothing was broadcast. The page is [19/1](attempts/2026-12-08/19/1.md).

Hour 19 attempt 2 added one library test at `1ceab424`, ran it, and removed it. A second input with the account id and a different script authorizes an output of the full balance and a third script. A constructed zero-value coin of that id retargets its script. The inbox requires then accept a deposit copied onto that script, and they reject the original script and a short increase. Nothing was broadcast. The page is [19/2](attempts/2026-12-08/19/2.md).

Hour 19 attempt 3 read `check_transaction_output_value_ranges` at tag `v2.1.0` and added one library test at `1ceab424`, ran it, and removed it. The same sibling at 1,000,000 sompi still passes the account value check. The script sums compare equal. The inbox copy onto that coin passes at 1,001,000,000 sompi and fails when the output is only the deposit. The local node reported version 2.1.0. Nothing was broadcast. The page is [19/3](attempts/2026-12-08/19/3.md).

Hour 19 attempt 4 added one library test at `1ceab424`, ran `MassCalculator` on `TESTNET_PARAMS`, and removed the test. The 1,000,000 sompi sibling returns storage mass 3,999,404. The storage limit is 500,000. The same shape returns 500,000 at 7,990,460 sompi and 500,001 one sompi lower. The inbox copy returns storage mass 0. Nothing was broadcast. The page is [19/4](attempts/2026-12-08/19/4.md).

Hour 19 attempt 5 added one library test at `1ceab424`, ran the same calculator on an unbound second output, and removed the test. A 1,000,000 sompi ordinary output returns storage mass 999,404. The mass is 500,000 at 1,997,615 sompi. The same pass read the block storage compare, the mass-commitment check, and the input-output sum compare at tag `v2.1.0`. Nothing was broadcast. The page is [19/5](attempts/2026-12-08/19/5.md).

Hour 19 attempt 6 read `validate_transaction_limits_in_context` at tag `v2.1.0`. After consensus returns Ok, the mempool rejects a committed storage mass greater than the block storage limit. The bound sibling's 3,999,404 and the unbound sibling's 999,404 are both above that compare. A commitment equal to the limit is not. The function was not called. Nothing was broadcast. The page is [19/6](attempts/2026-12-08/19/6.md).

Hour 19 attempt 7 added one library test at `1ceab424`, ran `MassCalculator` on `TESTNET_PARAMS`, and removed the test. On the same two siblings, version 1 with empty signature scripts and compute budget 0, the bound sibling returns compute mass 1,094 and transient mass 1,496. The unbound sibling returns compute mass 1,060 and transient mass 1,360. Both are under the block limits of 500,000 and 1,000,000. The isolation compare does not reject them. Storage remains the first mass reject. The function was not called. Nothing was broadcast. The page is [19/7](attempts/2026-12-08/19/7.md).

Hour 19 attempt 8 compiled `contracts/deposit_inbox.ag` at `1ceab424`, executed the inbox input, and removed the test. The four checks from attempts 2 and 3 still passed when the inbox input was moved to index 2, and when the inbox entry was given the vault id. The compiled script rejected both. The message was `script ran, but verification failed`. The honest input used 631 script units, the table figure already recorded on 3 December. Nothing was broadcast. The page is [19/8](attempts/2026-12-08/19/8.md).

Hour 20 attempt 1 added one test in `tests/deposit_inbox.rs` at `1ceab424`, ran it with an opcode log, and removed it. The honest input again used 631 script units. The input moved to index 2 failed `this.activeInputIndex == 0` at 245 script units. The entry given the vault id failed `OpInputCovenantId(0) == zero` at 404 script units. The authorized-output count passed on both. The four lowered requires were not reached. Nothing was broadcast. The page is [20/1](attempts/2026-12-08/20/1.md).

Hour 20 attempt 2 added one test in `tests/deposit_inbox.rs` at `1ceab424`, ran it with an opcode log, and removed it. The stored vault id was the zero word. Input 0 had no covenant id and authorized no output. The zero-id check passed. `vault_id != zero` failed at 470 script units. The four lowered requires were not reached. Nothing was broadcast. The page is [20/2](attempts/2026-12-08/20/2.md).

Hour 20 attempt 3 added one test in `tests/deposit_inbox.rs` at `1ceab424`, ran it with an opcode log, and removed it. The stored vault id was not the zero word. Input 0 had no covenant id and authorized no output. Input 1 carried a different covenant id. Lines 7, 8, 10, and 11 passed. `OpInputCovenantId(1) == vault_id` failed at 534 script units. Line 13 was not reached. Nothing was broadcast. The page is [20/3](attempts/2026-12-08/20/3.md).

Hour 20 attempt 4 added one test in `tests/deposit_inbox.rs` at `1ceab424`, ran it with an opcode log, and removed it. Input 1's covenant id matched the stored vault id. That input authorized zero outputs. Line 12 passed. `OpAuthOutputCount(1) == 1` failed at 535 script units. The output-script require and the increase require were not reached. Nothing was broadcast. The page is [20/4](attempts/2026-12-08/20/4.md).

Hour 20 attempt 5 added one test in `tests/deposit_inbox.rs` at `1ceab424`, ran it with an opcode log, and removed it. Input 1's covenant id matched the stored vault id and that input authorized one output. The output script was not input 1's script. Lines 7 through 13 passed. The script compare failed at 610 script units. The increase require was not reached. Nothing was broadcast. The page is [20/5](attempts/2026-12-08/20/5.md).

Hour 20 attempt 6 added one test in `tests/deposit_inbox.rs` at `1ceab424`, ran it with an opcode log, and removed it. The one authorized output was index 1. `OpAuthOutputIdx` left 1. The script compare failed at 612 script units. The increase require was not reached. Nothing was broadcast. The page is [20/6](attempts/2026-12-08/20/6.md).

Hour 20 attempt 7 added one test in `tests/deposit_inbox.rs` at `1ceab424`, ran it with an opcode log, and removed it. The credited output's script differed by one byte from input 1's script. Both sides were 37 bytes. Lines 7 through 13 passed. The script compare failed at 611 script units. The increase require was not reached. Nothing was broadcast. The page is [20/7](attempts/2026-12-08/20/7.md).

Hour 21 attempt 1 added one test in `tests/deposit_inbox.rs` at `1ceab424`, ran it with an opcode log, and removed it. The transaction kept only the inbox input. A continuation still bound to input 1 failed context construction, and the script did not run. With the bindings cleared, lines 7, 8, 10, and 11 passed. `OpInputCovenantId(1)` was out of bounds at 470 script units. That stop is not an `OpVerify`. Nothing was broadcast. The page is [21/1](attempts/2026-12-08/21/1.md).

Hour 21 attempt 2 added one test in `tests/deposit_inbox.rs` at `1ceab424`, ran it, and removed it. The compiled redeem script is 102 bytes and 66 opcodes. The table fixture reported 631 script units. `OpTxOutputAmount` left 5 bytes and the next `OpTxInputAmount` left 5 bytes. The same script with the kept sweep's amounts, not its witness, reported 629, and both of those pushes were 4 bytes. A third shape with 4-byte amounts also reported 629. The two units are those two bytes. Nothing was broadcast. The page is [21/2](attempts/2026-12-08/21/2.md).

Hour 21 attempt 3 added one test in `tests/deposit_inbox.rs` at `1ceab424`, ran it, and removed it. The deposit stayed 500,000,000 sompi. Both amount opcodes left 4 bytes at 2,147,483,647 sompi and 5 bytes at 2,147,483,648 sompi. A continuation that was the only 5-byte push reported 630 script units. The kept sweep was not loaded. Nothing was broadcast. The page is [21/3](attempts/2026-12-08/21/3.md).

Hour 21 attempt 4 did not run the inbox. `OpTxOutputAmount` and `OpTxInputAmount` call `push_number`, which serializes an `i64` with `serialize_i64` and no fixed width. In `kaspa-txscript` 2.2.0, and in the same file at tag `v2.1.0`, line 142 is `(value & 0x80) != 0`. Line 136 then yields one `0x00` when that flag is still set. That is `ffffff7f` at 2,147,483,647 sompi and `0000008000` at 2,147,483,648 sompi. The sign write does not run on these two positive amounts. The checkout at `47c10594` was not the engine. Nothing was broadcast. The page is [21/4](attempts/2026-12-08/21/4.md).

Hour 22 attempt 1 did not run the inbox. In the same `kaspa-txscript` 2.2.0, and in the same file at tag `v2.1.0`, `add_i64` calls `serialize_i64`. `add_u64` keeps the little-endian prefix through the last non-zero byte and does not compare with `0x80`. That trim leaves `00000080` for 2,147,483,648, not the measured `0000008000`. The amount opcodes do not call `add_u64`. Nothing was broadcast. The page is [22/1](attempts/2026-12-08/22/1.md).

Hour 22 attempt 2 did not run the inbox and did not call the function. At checkout `47c10594`, private `serialize_i64` starts at line 113 and takes no size. Line 127 is `(value & 0x80) != 0`. Lines 119 through 121 yield one `0` when that flag is still set. 2,147,483,647 would still be `ffffff7f`. 2,147,483,648 would still be `0000008000`. The sign write at line 133 does not run on these two positive amounts. The cited public function can pad when a size is passed. This function cannot. The amount path in [21 attempt 4](attempts/2026-12-08/21/4.md) passed no width, so that pad did not write these strings either. The checkout was not moved and was not treated as the node. Nothing was broadcast. The page is [22/2](attempts/2026-12-08/22/2.md).

Hour 22 attempt 3 did not run the inbox and did not call the function. At checkout `47c10594`, `serialize_i64` is called once, at line 207. Line 208 returns an error when the byte length is greater than `LEN`. Otherwise the caller returns those bytes and does not pad. The `i64` path uses `SizedEncodeInt<8>`, so `ffffff7f` and `0000008000` still pass. The `i32` path uses length 4. The amount opcodes do not call it. `OpTxInputAmount` at line 937 and `OpTxOutputAmount` at line 973 call `push_number` only when `kip10_enabled` is true. `push_number` at line 215 calls `push_item`, and `push_item` at line 281 calls `OpcodeData::serialize`. This pass did not read a kip10 flag on a node. The checkout was not moved and was not treated as the node. Nothing was broadcast. The page is [22/3](attempts/2026-12-08/22/3.md).

Hour 22 attempt 4 did not run the inbox and did not remeasure 629, 630, or 631. In `kaspa-txscript` 2.2.0, `OpTxInputAmount` at `opcodes/mod.rs` line 1100 calls `push_number` at line 1107, and `OpTxOutputAmount` at line 1151 calls `push_number` at line 1158. Neither call tests `kip10_enabled`. `TxScriptEngine` has no such field. `EngineFlags` has only `sigop_script_units`. Two doc comments name `kip10_enabled`, and the functions they describe do not take that argument. The test that reported 630 is not in the current sources and not in the clone's git history. This pass did not read it and did not guess a default. Nothing was broadcast. The page is [22/4](attempts/2026-12-08/22/4.md).

Hour 22 attempt 5 ran the minimum and maximum digit bags from [16 attempt 12](attempts/2026-12-08/16/12.md) on that page's local self-paid fixture. The minimum is forty 3s and then twenty-four 15s. The engine reported 181,347 script units. The maximum is twenty-four 0s and then forty 12s. The engine reported 183,711. The addition on that page was 181,320 and 183,880. These runs do not match it. A salt with those nibbles was not ground. The engine charged the 205-byte message preimage, then pushed the bag digest instead of the hash output. The proof words were the chain values at those digits. The engine accepted both inputs. An ordinary signature on the same fixture, with the replacement left off, used 182,700, inside the band on [16 attempt 11](attempts/2026-12-08/16/11.md). The transient mass was not recounted. Nothing was broadcast. The page is [22/5](attempts/2026-12-08/22/5.md).

Hour 22 attempt 6 split those same three runs on the categories from [16 attempt 12](attempts/2026-12-08/16/12.md). The builder's measurement and the committed-budget check logged the same opcode counts. One pass is the total already reported. Blake3, cat, Blake2b, context, substr, and bitwise did not move. They stay 33,149, 31,357, 28,356, 7,256, 4,212, and 67. The dup line is `OpDup`, `OpOver`, and `OpPick`. It is 77,495 on the ordinary signature, 196 above that page's 77,299. Numeric is 755, six below 761, and equal is 53, six above 47. Those two cancel, so the net 196 is the dup line. The body `OpDup` still follows the table: 3,840, 5,216, and 6,400. After that body change, the dup line is 17 above the minimum addition and 80 below the maximum addition. Numeric is 801 and 638. Equal is 17 and 81. 17 + 40 − 30 is the 27. −80 − 123 + 34 is the −169. This pass did not re-log the signature on attempt 12, so it does not name which numeric opcode was that 6. A salt was not ground. Nothing was broadcast. The page is [22/6](attempts/2026-12-08/22/6.md).

Hour 23 attempt 1 re-logged that 182,504 signature. The digit counts match [16 attempt 12](attempts/2026-12-08/16/12.md), and the body `OpDup` is again 5,024. `OpDup` is 11,464, `OpOver` is 6,797, and `OpPick` is 59,038. The 196 is the body `OpDup`, 192, and `OpOver`, 4. `OpPick` did not move. The 17 is `OpOver` 17 above the minimum, outside `OpDup` 1 above, and `OpPick` 1 below. The 80 is `OpOver` 78 below the maximum and `OpPick` 2 below. `OpNumEqual` is 40, six below the ordinary 46, and `OpEqual` stays 7. The numeric 6 is `OpMod` 12 above, `OpLessThan` 3 below, `OpAdd` 2 below, `OpMul` 2 below, and `OpDiv` 1 above. `OpSub`, `OpSize`, `OpNot`, and the three other comparisons did not move. A salt for either bag was not ground. Nothing was broadcast. The page is [23/1](attempts/2026-12-08/23/1.md).

Hour 23 attempt 2 re-logged the minimum and maximum bags on the same local fixture. The engine again reported 181,347 and 183,711, and the charger matched. The numeric line is eleven opcodes. `OpSub`, `OpSize`, `OpNot`, and the three other comparisons match [23 attempt 1](attempts/2026-12-08/23/1.md) on both bags. The minimum sums to 801 and the maximum sums to 638. Against that page's 264, 131, 64, 178, and 97, the 40 is `OpAdd` minus 1, `OpMul` 2, `OpDiv` 2, `OpMod` 52, and `OpLessThan` minus 15. The 123 is `OpAdd` minus 7, `OpMul` minus 4, `OpDiv` minus 17, `OpMod` minus 112, and `OpLessThan` 17. Each of the eleven executed the same number of times on both bags and on the ordinary run. That page already says the five movers executed the same number of times as the ordinary run. This pass did not re-count that signature. The gaps are pushed lengths. The equal 30 and the equal 34 were not renamed. A salt was not ground. Nothing was broadcast. The page is [23/2](attempts/2026-12-08/23/2.md).

Hour 23 attempt 3 ran the compiled pay on the shape from [19 attempt 2](attempts/2026-12-08/19/2.md). Input 0 holds 20,000,000,000 and input 1 holds 1,000,000, both under 32 bytes of `0xa1`. Output 0 is the full balance, bound to input 1. The account seat fails `OpAuthOutputCount(this.activeInputIndex) == 1` at 13,276 script units. The foreign seat passes that require, passes `tx.version == 1`, and fails `tx.inputs.length == 1` at 13,283 script units. `OpBlake3` did not run. `recover_key` was not reached. The test was removed. Nothing was broadcast. The page is [23/3](attempts/2026-12-08/23/3.md).

Hour 23 attempt 4 reused the signed payment inside `vm_rejects_modified_signed_payments`. The contract is `contracts/chain_vault.ag`. The accepted payment uses 178,511 script units and 964 `OpBlake3`. Cutting one sompi from the continuation reaches the `KOC1/link` verify and fails there, still at 964 `OpBlake3`. Cuts of 2 through 16 sompi stop at `OpNumEqual` against 480, with one `OpBlake3` and 311 opcodes. The successor output's script public key is 35 bytes. Xoring its last byte stops at `OpTxOutputSpk` then `OpEqualVerify`, at the same 178,511 and the same 964. The transcript includes the continuation amount and the payment script public key. It does not include the successor script public key. The test was removed. Nothing was broadcast. The page is [23/4](attempts/2026-12-08/23/4.md).

Hour 23 attempt 5 ran the receive vault's direct payment from the checked-in economics test. Allowance is 0. The continuation is 19,000,000,000 sompi and the payment is 1,000,000,000 sompi. The sponsor input was not executed. The accepted vault input uses 182,675 script units and 966 `OpBlake3`. One sompi off the continuation and one sompi off the payment each stop at `OpNumEqual` after `OpTxInputAmount` and `OpTxOutputAmount`, with one `OpBlake3` and 16,986 script units. One byte of the continuation's script public key stops at `OpTxOutputSpk` then `OpEqualVerify`, at 182,673 script units and 965 `OpBlake3`. The `KOC2/pay` intent does not include that key. The continuation amount is the require in front of the intent. The test was removed. Nothing was broadcast. The page is [23/5](attempts/2026-12-08/23/5.md).

Hour 23 attempt 6 read `execute_opcode` in `kaspa-txscript` 2.2.0. The stepper prints the opcode and then runs it only when the condition stack is empty or its top is true, or when the opcode is conditional. A false branch is visited and not charged. The accepted direct payment on attempt 5 visits 966 `OpBlake3` and is charged 182,675 script units. The accepted unsigned deposit also visits 966 `OpBlake3` and is charged 14,581. The visit totals on attempts 4 and 5 are not a census of charged hashes. This pass does not replace them. One byte off the deposit's next script public key, and a Vault key whose guard is 32 bytes of `0x78`, both fail `OpTxOutputSpk`, `OpTxInputSpk`, `OpEqual`, `OpVerify`. The meter reports 14,580 script units. Zero `OpBlake3` were visited before that stop. The donor input was not executed. The test was removed. Nothing was broadcast. The page is [23/6](attempts/2026-12-08/23/6.md).

Hour 23 attempt 7 kept a condition stack beside the visit log. An empty stack item, `00`, and `80` count as false. The accepted chain-vault payment visits 964 `OpBlake3` and runs 483, at 178,511 script units. Its link delta runs 484. Its sum delta runs 1. Its successor-key delta runs 483. The accepted receive-vault payment visits 966 and runs 483, at 182,675. One sompi off that continuation visits 1 and runs 0. Its successor-key delta runs 483. The accepted deposit visits 966 and runs 0, at 14,581. The accepted runs end with the condition stack empty. Nothing was broadcast. The page is [23/7](attempts/2026-12-08/23/7.md).

Hour 23 attempt 8 kept that receive-vault witness and raised the vault input and output 0 by the same sompi. The opening balance is 20,000,000,000. The continuation is 19,000,000,000 and the payment is 1,000,000,000. Allowance is 0. Deltas of 1, 50,000,000, 100,000,000, and 200,000,000 each returned ok at 182,675 script units. The payment, the destination, and both script public keys were left as signed. The chain vault rejected a matched increase of 1 sompi. The meter is 21,534 script units, 311 opcodes, one visited `OpBlake3`. The tail is `OpData2 0xe001`, `OpNumEqual`, `OpVerify`. The entry was edited in place. `receive` was not run. The sponsor input was not executed. Nothing was broadcast. The page is [23/8](attempts/2026-12-08/23/8.md).

Hour 23 attempt 9 re-ran the checked-in `scenario`. It signs one direct payment, runs `receive` for 100,000,000 sompi, and spends that deposit's output 0 with the same intent. The test passed. The vault script is 182,537 units before the deposit and 182,537 after it. The unsigned receive is 14,581. Compute mass stays 13,588 and transient mass stays 38,792. Storage mass goes from 1,836 to 1,316. The test asserts the signature scripts are equal. This pass did not print them. The rest of the scenario printed the receipt, the credit, and the self-paid payment. The self-paid line is the published 38,120, 1,011, and 12,060. This pass did not edit the clone. Nothing was broadcast. The page is [23/9](attempts/2026-12-08/23/9.md).

Hour 23 attempt 10 added a 1,000,000 sompi output taken from the sponsor change. Bound to the vault input with the current script and the current covenant id, the vault script fails at 16,816 script units. The tail is `Op6`, `OpPick`, `OpFalse`, `OpNumEqual`, `OpVerify`, after one visited `OpBlake3`. This pass did not name that line. Bound to the sponsor, context construction fails the genesis-id check on input 0 and the script does not run. With no covenant binding, the same script leaves the vault input at 182,675. Clearing the covenant id on the spent entry fails the genesis-id check on input 1. Clearing the output bindings as well stops at `OpAuthOutputIdx`: input 1 has 0 authorized outputs, at 16,344 script units and no `OpBlake3`. The sponsor input was not executed. Nothing was broadcast. The page is [23/10](attempts/2026-12-08/23/10.md).

Hour 23 attempt 11 kept a condition stack on that vault-input binding. The meter is again 16,816. One `OpBlake3` was visited and it did not run. The last opcode is `OpVerify` and it did run. The condition depth is 3. The mode-1 branch is where a receipt destination is hashed. The direct side requires a receipt count of 0. This pass did not read the picked item. Nothing was broadcast. The page is [23/11](attempts/2026-12-08/23/11.md).

Hour 23 attempt 12 read that numeric equal. The two items are `01` and an empty item. A longer stack item was not written out. Direct mode requires a receipt count of 0, and a second bound output makes that count 1. Nothing was broadcast. The page is [23/12](attempts/2026-12-08/23/12.md).

Hour 23 attempt 13 ran the sponsor input before and after that unbound copy. Before, it returns ok at 100,001 script units. After, it fails with a false stack entry at the end of the script. The vault input on the edited transaction still returns ok at 182,675. `Funding::unlock` uses `SIG_HASH_ALL`. The sponsor witness was not replaced. Nothing was broadcast. The page is [23/13](attempts/2026-12-08/23/13.md).

Hour 23 attempt 14 replaced that sponsor signature with a fresh `SIG_HASH_ALL` from the fixture sponsor key. The signature was not printed. The sponsor input returns ok at 100,001 script units. The vault input returns ok at 182,675. The added output has no covenant binding. The copy was not spent. Nothing was broadcast. The page is [23/14](attempts/2026-12-08/23/14.md).

Hour 23 attempt 15 removed that sponsor input and the sponsor change, and pointed the continuation at input 0. The vault signature script was not replaced. The only input returns ok at 182,663 script units. The sponsored run of the same witness is 182,675. The fee is 0 sompi. Output 1 has no covenant binding. This pass did not split the twelve script units. Nothing was broadcast. The page is [23/15](attempts/2026-12-08/23/15.md).

Hour 23 attempt 16 added copies of the continuation, each still bound to the vault input. One copy fails at 16,816 script units, the published tail. Two copies fail at 16,350 script units and 181 opcodes. The tail is `OpGreaterThanOrEqual`, `OpVerify`, `OpDup`, `Op1`, `OpLessThanOrEqual`, `OpVerify`. The generated pay puts that cap before the mode branch. This pass did not run a receipt witness. Nothing was broadcast. The page is [23/16](attempts/2026-12-08/23/16.md).

Hour 23 attempt 17 counted `OpBlake3` on that two-copy run. The visit count is 0. The meter is again 16,350 script units and 181 opcodes. Nothing was broadcast. The page is [23/17](attempts/2026-12-08/23/17.md).

Hour 00 on 9 December moved 1,000,000 sompi from the sponsor change onto a new unbound output at index 0. The continuation, still bound to the vault input, is output 1. The payment is output 2. The vault signature script was not replaced. The vault input returns ok at 182,679 script units. The unmodified run is 182,675. The sponsor input was not executed. Nothing was broadcast. The page is [00/1](attempts/2026-12-09/00/1.md).

Hour 00 attempt 2 copied the continuation script onto the receipt output and left the covenant binding. Both scripts are 35 bytes. The unmodified vault input returns ok at 184,372 script units. After the copy it fails verification at 184,371. The witness was not replaced. The sponsor input was not executed. Nothing was broadcast. The page is [00/2](attempts/2026-12-09/00/2.md).

Hour 00 attempt 3 replaced the sponsor signature on that leading output with a fresh `SIG_HASH_ALL`. The signature was not printed. The stale sponsor witness fails at 100,000 script units. The fresh sponsor input returns ok at 100,001. The vault input returns ok at 182,679. The leading output has no covenant binding. This pass does not say the sponsor can move the vault. Nothing was broadcast. The page is [00/3](attempts/2026-12-09/00/3.md).

Hour 00 attempt 4 rebuilt the checked-in credit after the receiver's own direct payment rotated the guard. Allowance is 50,000,000 sompi. There is no sponsor. The sender signature script compares equal. Input 0 stays 182,851 script units and input 1 stays 14,590. The credited script is the rotated continuation. The covenant id compares equal. Nothing was broadcast. The page is [00/4](attempts/2026-12-09/00/4.md).

Hour 00 attempt 5 copied the receipt script onto the continuation and left the covenant binding. The unmodified vault input returns ok at 184,372 script units. After the copy it fails verification at 182,864. The witness was not replaced. The sponsor input was not executed. Nothing was broadcast. The page is [00/5](attempts/2026-12-09/00/5.md).

Hour 00 attempt 6 signed a credit of 1 sompi against a receiver whose minimum is 100,000,000. The helper that refuses a short deposit was not used. The build fails at input 1: script ran, but verification failed. The sender script had already accepted. This pass did not print that sender's script units. The same shape at 100,000,000 sompi accepts. The sender is 189,999 script units and the receiver is 19,999. Nothing was broadcast. The page is [00/6](attempts/2026-12-09/00/6.md).

Hour 00 attempt 7 signed a credit of 1 sompi to a separate receiver created with a minimum of 1. Allowance is 0. There is no sponsor. Both inputs accept. The sender is 189,999 script units and the receiver is 19,999, the same pair as the accept on attempt 6. The signed minimum in the sender's transcript is 100,000,000. Nothing was broadcast. The page is [00/7](attempts/2026-12-09/00/7.md).

Hour 00 attempt 8 set a genesis covenant id on the direct payee and left the payee script in place. The binding is authorized by the vault input. The new id is not the sender's covenant id. Before the binding the sponsor is 100,001 script units and the vault is 182,675. The stale sponsor signature fails at 100,000. A fresh sponsor signature accepts at 100,001. The vault input fails verification at 16,881. The vault witness was not replaced. Nothing was broadcast. The page is [00/8](attempts/2026-12-09/00/8.md).

Hour 00 attempt 9 read `used_script_units` on the 100,000,000 sompi credit from attempt 6. The sender used 182,780. The receiver used 14,590. The commit allowance on that accept remains 189,999 and 19,999. Nothing was broadcast. The page is [00/9](attempts/2026-12-09/00/9.md).

Hour 00 attempt 10 signed a direct payment of the whole opening balance and left the continuation at 0. The vault script accepts. The vault used 182,412 script units and the sponsor used 100,001. A continuation of 1 accepts at 182,575. The checked-in direct payment in that run uses 182,675. The helper that refuses a zero continuation was not used. Nothing was broadcast. The page is [00/10](attempts/2026-12-09/00/10.md).

Hour 00 attempt 11 replaced the covenant id on the receiver's continuation with a new genesis id and left the output script in place. There is no sponsor. Before the replacement the sender used 182,812 script units and the receiver used 14,590. After it the sender fails verification at 17,039 and the receiver fails at 14,185. The signature scripts were not replaced. Nothing was broadcast. The page is [00/11](attempts/2026-12-09/00/11.md).

Hour 00 attempt 12 put a new genesis id on the sender's continuation instead. The sender fails with 0 authorized outputs at 16,341 script units. The receiver script still returns ok at 14,590. The signature scripts were not replaced. Nothing was broadcast. The page is [00/12](attempts/2026-12-09/00/12.md).

Hour 00 attempt 13 put a new genesis id on the receipt output and left the script in place. The unmodified vault input returns ok at 184,372 script units. After the replacement it fails verification at 16,920. The vault witness was not replaced. The sponsor input was not executed. Nothing was broadcast. The page is [00/13](attempts/2026-12-09/00/13.md).

Hour 00 attempt 14 read `used_script_units` on the 1 sompi receiver from attempt 7. The sender used 182,912. The receiver used 14,587. The commit allowance remains 189,999 and 19,999. Nothing was broadcast. The page is [00/14](attempts/2026-12-09/00/14.md).

Hour 00 attempt 15 put a different script between the continuation and the signed payee. The vault input fails at 16,955 script units. The signed payee is still one output later. With that payee left in the neighbor slot, the vault input stays at 182,675. The later output does not receive the vault payment. Nothing was broadcast. The page is [00/15](attempts/2026-12-09/00/15.md).

Hour 00 attempt 16 swapped the sender continuation with the receiver continuation. The sender stays at 182,774 script units. The receiver returns ok at 14,587, from 14,590 before the swap. The 21,000,000,000 sompi output stays authorized by the receiver. Nothing was broadcast. The page is [00/16](attempts/2026-12-09/00/16.md).

Hour 00 attempt 17 launched two vault outputs in one genesis group. They share a covenant id, a script, and a value. The outpoints differ. One direct intent pays each coin at 182,331 script units, and the signature scripts compare equal. `verify_vault_genesis` rejects the pair. Nothing was broadcast. The page is [00/17](attempts/2026-12-09/00/17.md).

Hour 00 attempt 18 put an ordinary output in that kind of group. The covenant ids compare equal. The scripts do not. The ordinary input authorizes a new output under that id and returns ok at 100,001 script units. The vault coin's direct pay returns ok at 182,555. The vault outpoint was not spent by the ordinary input. Launch storage mass is 375. Nothing was broadcast. The page is [00/18](attempts/2026-12-09/00/18.md).

Hour 01 attempt 1 put the ordinary coin from that kind of group into the credit receiver's seat. The same owner witness accepts. With the vault coin as the neighbor, the sender uses 182,732 script units and the receiver uses 14,590. With the ordinary coin as the neighbor, the sender uses 182,730 and the ordinary input uses 100,001. The sender balance goes from 20,000,000,000 sompi to 19,000,000,000. The ordinary output rises by 1,000,000,000. The vault coin was not an input of that spend. `verify_vault_genesis` rejects the pair. Nothing was broadcast. The page is [01/1](attempts/2026-12-09/01/1.md).

Hour 01 attempt 2 let the ordinary key authorize a Receipt under that covenant id, at the ordinary coin's 20,000,000,000 sompi. The sponsor and the ordinary input each return ok at 100,001 script units. The claim returns ok at 880 on the receipt and 100,001 on the sponsor. The vault coin was not an input. Nothing was broadcast. The page is [01/2](attempts/2026-12-09/01/2.md).

Hour 01 attempt 3 let the ordinary key install the vault script under that covenant id. The new script compares equal to the genesis vault. One direct witness pays the new coin at 182,774 script units and pays the genesis vault at 182,774. The signature scripts compare equal. The genesis vault was not an input of the mint. Nothing was broadcast. The page is [01/3](attempts/2026-12-09/01/3.md).

Hour 01 attempt 4 installed a one-byte `OpTrue` output under that covenant id and paid the credit to it. The sponsor uses 100,001 script units, the sender uses 182,735, and the open input uses 0. The open signature script is empty. The open output rises by 1,000,000,000 sompi. The genesis vault was not an input. Nothing was broadcast. The page is [01/4](attempts/2026-12-09/01/4.md).

Hour 01 attempt 5 paid a credit to a one-output `OpTrue` covenant of its own. The sponsor uses 100,001 script units, the sender uses 182,788, and the open input uses 0. The open signature script is empty. The open output rises by 1,000,000,000 sompi. Nothing was broadcast. The page is [01/5](attempts/2026-12-09/01/5.md).

Hour 01 attempt 6 spent a one-output `OpTrue` covenant with an empty signature script and installed the vault script under that id. The sponsor uses 100,001 script units and the open input uses 0. The script compares equal to a vault genesis with that guard and the same minimum. A credit signed to the id then pays the new coin. The sponsor uses 100,001, the sender uses 182,773, and the receiver uses 14,590. The original `OpTrue` outpoint was not an input of the credit. Nothing was broadcast. The page is [01/6](attempts/2026-12-09/01/6.md).

Hour 01 attempt 7 installed that vault script with one input and an empty signature script. The install uses 0 script units. The output keeps the covenant id, and its script compares equal to a vault genesis with that guard and the same minimum. The value is 50,000,000 sompi below the input. Nothing was broadcast. The page is [01/7](attempts/2026-12-09/01/7.md).

Hour 01 attempt 8 ran `verify_vault_genesis` on that install. The checker returns `covenant ID does not commit to this singleton genesis`. The install still uses 0 script units. Nothing was broadcast. The page is [01/8](attempts/2026-12-09/01/8.md).

Hour 01 attempt 9 added a fourth output bound to the vault input under a fresh genesis id. The value is taken from the sponsor change. Both inputs return ok at 100,001 and 182,608 script units, the same counts as the unmodified pay on that fixture. The continuation script and value stay. The new id is not the sender id. Nothing was broadcast. The page is [01/9](attempts/2026-12-09/01/9.md).

Hour 08 attempt 1 checked out `RossKU/rusty-kaspa` `pq-checksig` at `10b0db87`, added one library test, ran it, and removed it. `shrincs_verify` accepted the stateful fixture and the stateless fixture. A flipped byte, a flipped message, a 32-byte key, and a 2,080-byte buffer returned false. `OpCheckSigPq` used 801,701 script units on the 564-byte signature and 2,401,701 on the 5,777-byte signature. The covering budgets were 80 and 240. With the flag off, `0xdb`, `0xdc`, `0xdd`, and `0xde` are invalid opcodes. The same stateful bytes fail `OpCheckSigPqVerify` because the fixture signs the other script. The branch's SLH-DSA-SHA2-128f test signs its own script and both opcode forms accept. The two-key SHRINCS check used 4,806,801 script units. Nothing was broadcast. The page is [08/1](attempts/2026-12-09/08/1.md).

Hour 09 attempt 1 fed the open-lineage example to Argent `427df7f`. `#[open_lineage]` is `unexpected character '#'`. Without the attribute, `emits next: dyn script` fails on the word `script`. `unsafe become next` fails on the word `become`. A typed entry that calls `recover_key` on `KOC1/upgrade` compiled. The redeem script is 6,448 bytes. The generated tail is `validateOutputState` for the same `Vault`. The upgrade spend used 176,644 script units. The covering budget was 17. A flipped signature byte and a flipped output-script byte each returned `script ran, but verification failed`. Nothing was broadcast. The page is [09/1](attempts/2026-12-09/09/1.md).

Hour 09 attempt 2 executed `OpZkPrecompile` at `0xa6` on `pq-checksig` `10b0db87`. The handler does not read `pq_signatures_enabled`. Groth16 used 15,500,001 script units. The tag cost is 14,000,000, and the fixture key has 6 `gamma_abc` elements at 250,000 each. A bad proof that still deserializes used 15,500,000 and failed verification. The succinct tag is deprecated in that file for GHSA-g6qg-9j8p-7j87. It used 25,000,001. A broken control id used 25,000,000. Unknown tag `0x22` used 0. A search of the commit found no Stwo. Nothing was broadcast. The page is [09/2](attempts/2026-12-09/09/2.md).

Hour 09 attempt 3 ran `benches/pq_signatures.rs` as written, bench profile, rustc 1.97.1, on this i7-13700K. The printed Schnorr estimate is 39.231 µs. SHRINCS depth 255, the 4,619-byte vector, is 31.913 µs. The stateless vector is 100.38 µs. Depth 1 is 15.751 µs. Tags `0x01` through `0x0c` are signed fixtures that verify. Tags `0x10` through `0x15` are random bytes of the right length, and `slh_verify` is false before the timer. The price comment's aarch64 means stay the ones that set 8 and 24. These clocks do not replace them, and they are not the factor of about 16. Nothing was broadcast. The page is [09/3](attempts/2026-12-09/09/3.md).

Hour 09 attempt 4 ran the `zk_precompile_verification` group on the same machine and the same bench profile. `execute_zk_script` on the accepting succinct fixture printed 10.785 ms. The Groth16 fixture printed 2.2672 ms. `verify_ecdsa` printed 31.334 µs. The prices stay 250 and 140 equivalents. The succinct tag remains deprecated for GHSA-g6qg-9j8p-7j87. Nothing was broadcast. The page is [09/4](attempts/2026-12-09/09/4.md).

Hour 09 attempt 5 ran the `r0_batch_parallelism` group. Fifty copies of the accepting succinct script printed 563.12 ms at one thread and 60.547 ms at sixteen. The bench discards the boolean from `execute`. The tag stays deprecated. Nothing was broadcast. The page is [09/5](attempts/2026-12-09/09/5.md).

Hour 09 attempt 6 timed every SHRINCS vector in the reference file, in one bench-profile run. Depth 1 printed 12.931 µs. Depth 3 printed 13.107 µs. Depth 5 printed 13.347 µs. Depth 65 printed 16.620 µs. Depth 255 printed 27.477 µs. The stateless vector printed 84.993 µs. A signature that passes the sum check walks 240 chain steps, then one parent hash per level. The stateful price stays 8 equivalents at every depth. Nothing was broadcast. The page is [09/6](attempts/2026-12-09/09/6.md).

Hour 09 attempt 7 timed `prepare_verifying_key`, `prepare_inputs`, and the pairing check on a one-constraint-per-input circuit. From 2 to 129 `gamma_abc` elements the key preparation stayed near 650 µs and the pairing check stayed near 730 µs. `prepare_inputs` rose from 0.2 µs to 175.4 µs. The source still prices each element at 250,000 script units, with the note that the total should stay within about 10 ms. These counts stayed under 2 ms when the three means are added. Nothing was broadcast. The page is [09/7](attempts/2026-12-09/09/7.md).

Hour 09 attempt 8 timed `vm.execute` on one release run of the checked-in pay test. The engine is kaspa-txscript 2.2.0. The direct vault input printed 528 µs at 182,675 script units. The receipt-mode vault input printed 473 µs at 184,372. The receipt claim printed 11 µs at 878. Funding inputs that accepted printed 100,001 script units at 37 to 64 µs. Each figure is one call. The unit counts were already logged. Nothing was broadcast. The page is [09/8](attempts/2026-12-09/09/8.md).

Hour 09 attempt 9 repeated each of those accepts 1,000 times on a fresh engine. The direct vault middle was 449 µs and the receipt-mode vault middle was 452 µs. Both minimums were 439 µs. The funding middle stayed 37 µs. The receipt claim's middle was 7 µs. The unit counts did not move. Nothing was broadcast. The page is [09/9](attempts/2026-12-09/09/9.md).

Hour 10 attempt 1 timed the `blake3` crate, not `OpBlake3`. A batch of 480 hashes of 32 bytes printed a middle of 18 µs. One hash of 2,055 bytes printed 800 ns. The direct vault middle on the page above is 449 µs. Nothing was broadcast. The page is [10/1](attempts/2026-12-09/10/1.md).

Hour 10 attempt 2 ran those 480 hashes as `OpBlake3` in one script, dropping each hash. The middle was 121 µs. The meter was 30,720 script units, 64 a step. Nothing was broadcast. The page is [10/2](attempts/2026-12-09/10/2.md).

Hour 10 attempt 3 timed one `OpBlake3` and a chain of 15 that feeds each hash to the next call. The middles were 400 ns and 2,200 ns. The chain used 960 script units. Fifteen separate executes are not what the chain printed. Nothing was broadcast. The page is [10/3](attempts/2026-12-09/10/3.md).

Hour 10 attempt 4 chained 480 `OpBlake3` calls in one script. The middle was 61.2 µs. The meter was 30,720 script units, the same count as the dropped-hash script whose middle was 121 µs. Nothing was broadcast. The page is [10/4](attempts/2026-12-09/10/4.md).

Hour 10 attempt 5 joined 64 chunks of 32 zero bytes with 63 `OpCat` calls. The middle was 9.0 µs. The meter was 66,528 script units. Nothing was broadcast. The page is [10/5](attempts/2026-12-09/10/5.md).

Hour 10 attempt 6 put 480 hashes into 64 chains and joined the outputs in one script. The middle was 73.3 µs. The meter was 97,248 script units, the sum of the hash charge and the join charge. Nothing was broadcast. The page is [10/6](attempts/2026-12-09/10/6.md).

Hour 10 attempt 7 timed `verify_v2` on one accepted signature. The middle was 24.4 µs. The function checks the proof length, the KOC2 challenge, and the digit sum, then chains 480 steps and compares the public key. It does not run the covenant. Nothing was broadcast. The page is [10/7](attempts/2026-12-09/10/7.md).

Hour 10 attempt 8 timed `public_key` and `sign_v2`. The public-key middle was 51.0 µs. The sign middle was 35.2 µs and the sign mean was 40.015 µs. The two calls were separate loops. Nothing was broadcast. The page is [10/8](attempts/2026-12-09/10/8.md).

Hour 10 attempt 9 timed three refusals of `verify_v2`. An empty proof printed a middle of 0 ns. A salt whose digit sum is not 480 printed 100 ns. Another public key printed 24.3 µs, beside the accepting middle of 24.4 µs. Nothing was broadcast. The page is [10/9](attempts/2026-12-09/10/9.md).

Hour 10 attempt 10 ran the direct vault script on those same kinds of refusal. An empty proof used 16,686 script units. A flipped salt used 23,471. A flipped proof byte used 154,144. The accepting witness stayed 182,675, with a middle of 444.3 µs. Nothing was broadcast. The page is [10/10](attempts/2026-12-09/10/10.md).

Hour 10 attempt 11 ran the receipt-mode vault on the same four scripts. The used counts were 16,869, 23,655, 154,335, and 184,372. The three refusals are 183, 184, and 191 above the direct counts. The accepting pair is 1,697 apart. This pass does not split that 1,697. Nothing was broadcast. The page is [10/11](attempts/2026-12-09/10/11.md).

Hour 10 attempt 12 timed `public_key` and `sign_v2` as one call. The middle was 86.7 µs and the mean was 94.2 µs. Nothing was broadcast. The page is [10/12](attempts/2026-12-09/10/12.md).

Hour 10 attempt 13 timed `verify` and `verify_v2` in both orders. Three middles were 24.4 µs. The second loop of the first run printed 26.9 µs, and the swapped run did not repeat it. Nothing was broadcast. The page is [10/13](attempts/2026-12-09/10/13.md).

Hour 10 attempt 14 timed loops of 26 and 100 `verify_v2` calls. The middles were 637.5 µs and 2,455 µs. The loops are not a block. Nothing was broadcast. The page is [10/14](attempts/2026-12-09/10/14.md).

Hour 10 attempt 15 added the execute clocks of 26 direct vault inputs. The middle was 11,881.2 µs. Those inputs used 182,294 through 182,817 script units. Nothing was broadcast. The page is [10/15](attempts/2026-12-09/10/15.md).

Hour 10 attempt 16 timed those 26 inputs separately. Twenty-three middles were 446.0 to 448.4 µs. A second run of the unit low and the unit high printed 444.4 and 443.9 µs. Nothing was broadcast. The page is [10/16](attempts/2026-12-09/10/16.md).

Hour 10 attempt 17 timed loops of 26 and 100 native releases, `public_key` then `sign_v2`. The 26-loop middles were 2,384.2 µs and 2,366.1 µs. The 100-loop middles were 9,242.1 µs and 9,207.7 µs. The loops are not a block. Nothing was broadcast. The page is [10/17](attempts/2026-12-09/10/17.md).

Hour 10 attempt 18 timed `public_key` and `sign_v2` in separate loops. The wide floor is on `sign_v2`, about 174 µs under the middle on 26 calls. Nothing was broadcast. The page is [10/18](attempts/2026-12-09/10/18.md).

Hour 10 attempt 19 added 26 receipt-mode executes beside 26 direct executes. The receipt middles were 12,155.0 µs, 12,168.1 µs, and 12,228.0 µs. The direct middles were 12,063.2 µs, 12,005.4 µs, and 12,068.4 µs. The 1,697 was not split. Nothing was broadcast. The page is [10/19](attempts/2026-12-09/10/19.md).

Hour 10 attempt 20 counted the salts `sign_v2` tried. The middle was 66 trials and the mean was 91.814. The clock middle rose from 28.7 µs on the shortest bin to 70.4 µs on the longest. Nothing was broadcast. The page is [10/20](attempts/2026-12-09/10/20.md).

Hour 10 attempt 21 timed that trial body outside `sign_v2`. Sixty-six calls printed 8,400 ns. Ninety-two calls printed 11,700 ns. Nothing was broadcast. The page is [10/21](attempts/2026-12-09/10/21.md).

Hour 10 attempt 22 timed a chain of 480 hashes at 22,700 ns, and 64 keyed starts plus that chain at 26,500 ns. Nothing was broadcast. The page is [10/22](attempts/2026-12-09/10/22.md).

Hour 10 attempt 23 matched a stand-in of `public_key` to the function. The middles were 51,000 ns and then 50,900 ns. Nothing was broadcast. The page is [10/23](attempts/2026-12-09/10/23.md).

Hour 11 attempt 1 matched a stand-in of `verify_v2` to the function. Both middles were 24,300 ns. Nothing was broadcast. The page is [11/1](attempts/2026-12-09/11/1.md).

Hour 11 attempt 2 timed the part of `verify_v2` outside the 480 chain hashes. The middle was 1,800 ns on four runs. The 1,600 ns subtraction and that middle do not sit together. Nothing was broadcast. The page is [11/2](attempts/2026-12-09/11/2.md).

Hour 11 attempt 3 put three other keys on the checked-in pay. Each signature verified natively and the vault input failed. The direct counts were 154,101, 154,187, and 154,213. The 1,697 was not split. Nothing was broadcast. The page is [11/3](attempts/2026-12-09/11/3.md).

Hour 11 attempt 4 failed that input with two sets of 26 other keys. The direct widths were 490 and 412 script units. The receipt widths were 611 and 450. The bands overlap across modes. Nothing was broadcast. The page is [11/4](attempts/2026-12-09/11/4.md).

Hour 11 attempt 5 timed native `verify_v2` on the direct set. The repeated middles were 24,400 ns to 24,600 ns. The unit low and the unit high both printed 24,500 ns. Nothing was broadcast. The page is [11/5](attempts/2026-12-09/11/5.md).

Hour 11 attempt 6 timed the vault script on those two ends. The six middles sat from 430,800 ns to 433,300 ns. The unit high was not slower. Nothing was broadcast. The page is [11/6](attempts/2026-12-09/11/6.md).

Hour 11 attempt 7 timed the receipt-mode script on its two ends. The six middles sat from 422,500 ns to 428,500 ns. The unit high was not slower. Nothing was broadcast. The page is [11/7](attempts/2026-12-09/11/7.md).

Hour 11 attempt 8 timed the direct accept, one link-fail, and the accept again. The accept middle stayed about 16 µs above the failure, and the second accept reprinted the first. Nothing was broadcast. The page is [11/8](attempts/2026-12-09/11/8.md).

Hour 11 attempt 9 timed the receipt accept, one link-fail, and the accept again. The four middle gaps ran from 20,900 ns to 26,200 ns. They sit above the direct band. The second accept was 4,400 ns under the first on both runs. Nothing was broadcast. The page is [11/9](attempts/2026-12-09/11/9.md).

Hour 11 attempt 10 timed both walks in one process. Every receipt middle gap stayed above every direct middle gap. The closest same-run pair was 2,800 ns. Nothing was broadcast. The page is [11/10](attempts/2026-12-09/11/10.md).

Hour 11 attempt 11 clocked the receipt walk first. Every receipt middle gap stayed above every direct middle gap. The closest same-run pair was 1,700 ns. Nothing was broadcast. The page is [11/11](attempts/2026-12-09/11/11.md).

Hour 11 attempt 12 alternated the two accepts. One run kept each receipt middle above the direct middle beside it. The other run's signs went both ways. Nothing was broadcast. The page is [11/12](attempts/2026-12-09/11/12.md).

Hour 11 attempt 13 interleaved accepts and link-fails. Every receipt middle gap stayed above every direct middle gap. The closest pair was 5,000 ns. Nothing was broadcast. The page is [11/13](attempts/2026-12-09/11/13.md).

Hour 11 attempt 14 compared the two signature scripts. Both have 10 opcodes. The receipt script is 103 bytes longer. Index 6 differs by 1 byte and index 7 by 102. The 1,697 was not split. Nothing was broadcast. The page is [11/14](attempts/2026-12-09/11/14.md).

Hour 11 attempt 15 named those two slots. Index 6 is the Receipt template prefix and index 7 is the suffix. The direct walk pushes an empty byte in each slot. The receipt walk pushes a 1-byte prefix as 2 raw bytes and a 101-byte suffix as 103 raw bytes. The 1,697 was not split. Nothing was broadcast. The page is [11/15](attempts/2026-12-09/11/15.md).

Hour 11 attempt 16 added those two payloads to the 33-byte state span. The sum is 135, the Receipt script length on [16 attempt 17](attempts/2026-12-08/16/17.md). The witness carries the prefix and the suffix. The 1,697 was not split. Nothing was broadcast. The page is [11/16](attempts/2026-12-09/11/16.md).

Hour 11 attempt 17 timed one `OpBlake2b` of 135 zero bytes. The meter was 302. Both middles were 500 ns. The 1,697 was not split. Nothing was broadcast. The page is [11/17](attempts/2026-12-09/11/17.md).

Hour 12 attempt 1 timed one `OpBlake2b` of 7,073 zero bytes. The meter was 14,178. Both middles were 4,900 ns. The 1,697 was not split. Nothing was broadcast. The page is [12/1](attempts/2026-12-09/12/1.md).

Hour 12 attempt 2 timed one `OpBlake3` of 135 zero bytes. The meter was 167. Both middles were 500 ns. The 1,697 was not split. Nothing was broadcast. The page is [12/2](attempts/2026-12-09/12/2.md).

Hour 12 attempt 3 timed one `OpBlake3` of 7,073 zero bytes. The meter was 7,105. The middles were 3,200 ns and 3,100 ns, under the 4,900 ns `OpBlake2b` middle. The 1,697 was not split. Nothing was broadcast. The page is [12/3](attempts/2026-12-09/12/3.md).

Hour 12 attempt 4 timed one `OpBlake2b` of 2,048 zero bytes. The meter was 4,128. Both middles were 1,700 ns. The 1,697 was not split. Nothing was broadcast. The page is [12/4](attempts/2026-12-09/12/4.md).

Hour 18 attempt 1 on 11 December compiled one iteration of each `recover_key` loop. The Vault script is 1,352 bytes and 36 `OpBlake3`. The checked-in script stays 7,073 bytes and 966 `OpBlake3`. The 36 was not split. Nothing was broadcast. The page is [18/1](attempts/2026-12-11/18/1.md).

Hour 19 attempt 1 on 11 December called `validate_tx_in_isolation`, the output-sum compare, and the mempool storage check at `01b532e8`. A zero output is `TxOutZero(0)`. An output of 1,000,000 sompi passes isolation. Equal totals of 20,001,000,000 sompi pass, and the returned total is 20,001,000,000. A total one sompi short is `SpendTooHigh`. Storage masses 3,999,404 and 999,404 reject against 500,000. A mass of 500,000 passes. A mass of 500,001 rejects. The two empty-witness compute and transient pairs pass the isolation check. The published masses stay. Nothing was broadcast. The page is [19/1](attempts/2026-12-11/19/1.md).

Hour 19 attempt 2 on 11 December gave the synced node four constructed transactions. An `OpTrue` output was rejected as non-standard. A pay-to-script-hash of value 0 was rejected with `transaction output 0 has zero value`. The same script at 1,000,000 sompi, on a fake outpoint, was rejected as an orphan. The mempool size was 0. No wallet coin was spent. The page is [19/2](attempts/2026-12-11/19/2.md).

Hour 15 attempt 1 on 15 December signed a zero output and the storage boundary from the desk wallet. The node rejected the zero output. It rejected storage mass 500,001 with `max allowed size of 500000`. The submit at SDK storage mass 500,000 returned ok. The wallet balance fell by 21,999,998 sompi. The published sibling masses stay. The page is [15/1](attempts/2026-12-15/15/1.md).

Hour 15 attempt 2 walked selected parents and found that payment in chain block `5eb7f935c417ec4c265456e52454a333b65069263ab164afc0b22bddd1b16b46` at DAA 650,090,589, index 1. The block stores storage mass 500,000 and compute mass 2,036. The page is [15/2](attempts/2026-12-15/15/2.md).

Hour 15 attempt 3 committed storage mass 1 on the next spend. The node accepted it. Chain block `111b13657c9b062cfd76a7de7655504cfbf90bfb8a58cf9edb71c12e9c97f475` at DAA 650,097,698 stores 10,000, the calculated mass. At `01b532e8` the mempool path writes that mass and skips the check. The page is [15/3](attempts/2026-12-15/15/3.md).

Hour 15 attempt 4 paid 1,000 and 1,000,000 sompi to one ordinary script. The node rejected storage mass 1,001,000,000. A grouped-cell estimate of 3,996,003 was not the node's number. The published sibling mass 3,999,404 was not replaced. The page is [15/4](attempts/2026-12-15/15/4.md).

Hour 15 attempt 5 put a genesis covenant on a 20,000,000 sompi payment at version 0. The node rejected it with `transaction output #0 has covenant field but transaction version is 0`. It did not print a storage mass. The page is [15/5](attempts/2026-12-15/15/5.md).

Hour 16 attempt 1 submitted the same shape at version 1. A compute budget of 10,000 was rejected at compute mass 1,001,072. A budget of 1 was rejected at 100,000 script units against a limit of 19,999. A budget of 10 was accepted. Chain block `19d91e667706a0afc1a82b3c53ac05db410c0ccc482363985ad19f52a8fc52bd` at DAA 650,107,539 stores storage mass 200,000 and compute mass 2,072. The plurality-1 figure on that shape is 50,000. The page is [16/1](attempts/2026-12-15/16/1.md).

Hour 16 attempt 2 bound the payment and the change under one genesis covenant. Chain block `b48ccb06ca7697b379c7eadebb329d5ef5ee2e692c679bb6bbb0d980f6a4d537` at DAA 650,108,800 stores storage mass 100,168 and compute mass 2,106. Both outputs carry a covenant. The page is [16/2](attempts/2026-12-15/16/2.md).

On 4 December, hour 19 attempt 2 walked the parent of that hour-18 accepting block. The payment is in the selected parent `17c3c66821a507664bf5bb0b5fc8b3cbff3df0793b1c3250ea5f70cb048d3d17` at DAA 640694908, index 258 of 298, compute sum 492,764, of which this payment is 12,060. The leftover compute is 7,236, so a second copy does not fit in that body. The same id is also in a non-chain blue at DAA 640694907. At 19:42 local the mempool was 26,826 and rising, virtual DAA rose by 106 in 10.016 seconds, and six chain blocks sat on compute 498,568 or next to it. The priority feerate was 6,032.15. The vault rate of 22,201 is above that bucket. A local greedy packer, which is not the node's builder, keeps one such payment and then fills compute with a stand-in sensor transaction, and it stops an otherwise empty block at 26 because transient mass runs out. The packer is `sim/pack.mjs`. **A** for the bodies and the live sample. **B** for the packer. The table is `attempts/2026-12-04/19/2.md`.

## Native `OpWotsC` (`rusty-kaspa` PR #1201)

On 24 December 2026, [`kaspanet/rusty-kaspa` PR #1201](https://github.com/kaspanet/rusty-kaspa/pull/1201) (commit `e5fdb3e5`, Ori Newman & Michael Sutton) merged `OpWotsC` (`0xdd`) into the `pq` branch alongside `OpSphincs` (`0xdb`) and `OpSigHash` (`0xdc`) from PR #1199 (`db20613`). Four release-mode passes ([25 December, 00 attempts 1–4](attempts/2026-12-25/00/1.md), Findings 29–32) tested the merged engine directly on this Linux sandbox:

- **Format and cost (**A**):** `OpWotsC` consumes `<signature> <message_hash> <public_key> <tag>` (`tag = 0` selects `w = 32`, `l = 52` chains, `TARGET_SUM = 806`, 1,728-byte signature, 1,614 build-time BLAKE3 derived keys). Because 256 digest bits divide into 51 full 5-bit digits plus 1 remaining bit, chain 51 takes strictly `{0, 16}` (verified over 100,000 samples: `0: 49,921`, `16: 50,079`, mean sum `798.380`, `p(806) = 0.00615`). Merged script-unit cost is **139,000** (updated from the 112,000 figure in the PR description). All tag, stack-underflow, and length checks fail before charging the 139,000 units.
- **Why `w = 32` and `139,000` units (**A**):** Going from `w = 16` (`2,112 B`, `44.14 µs`) to `w = 32` (`1,728 B`, `70.53 µs`) saves 384 signature bytes for +26 µs; going further to `w = 64` (`119.49 µs`) or `w = 256` (`356.03 µs`) costs steeply in CPU for smaller byte savings. At `139,000` units, honest `1-in/2-out` P2SH payments (at 50 KAS outputs) saturate **both** compute mass (`497,043 / 500,000`, 99.4%) and transient mass (`994,332 / 1,000,000`, 99.4%) at **123 txs/block** (`9.08 ms` single-threaded), while capping a worst-case single-input fixed-hash attack at **352 checks** (`499,366` compute, `24.93 ms`; 353 checks exceed 500,000) instead of 436 checks under the earlier 112,000 price.
- **Vault compression vs unchanged limits (**A**):** A native `OpWotsC` + `OpSigHash` covenant vault redeem script is **54 bytes** (131× smaller than KOC2's 7,073 bytes; bare P2SH is 37 bytes), lifting non-dust empty-block capacity from **26** to **116–123 txs/block** (~4.5×). Two constraints from the original study do **not** go away:
  1. **One-time discipline:** `OpWotsC` is stateless, and across 40 seeds `w = 32, l = 52` actually degrades ~8.5 bits *faster* than KOC2 `w = 16, l = 64` on two-signature reuse (median `63.11` vs `71.68` bits). A live 9-witness forgery from seed `0x5a` (`17.63` bits, zero secret-key access) ground in 26,799 tries (`6.30 ms`) and passed the real `OpWotsC` VM (`Ok(())`).
  2. **KIP-0009 storage mass & activation:** Covenant outputs still carry `utxo_plurality = 2`, so a 1,000,000 sompi (0.01 KAS) vault continuation still exceeds the 500,000 block storage mass limit (`3,970,399`, 0 txs/block), and 1 KAS outputs bind on storage mass (16–41 txs/block). `pq_activation` is `always` only on `TESTNET14_PARAMS` and `never` on TN10 (`v2.1.0`/`v2.3.0`) and mainnet.

- **Extended simulations (Passes 5–8, Findings 33–36, **A**):**
  - *Signing tail & 500-seed Pareto frontier ([00/5](attempts/2026-12-25/00/5.md)):* Across 10,000 messages, `OpWotsC` signs in p50 `96.7 µs`, p99 `240.2 µs`, max `421.3 µs` (negligible vs 100 ms blocks). Across 500 seeds, single-reuse (`k = 2`) security drops monotonically with `w` (`71.90 -> 65.56 -> 58.91 -> 49.46` median bits), and `k = 3` drops `OpWotsC` to median `40.03` (min `27.38`) bits; five live VM forgeries (`k = 6..10`) all passed in `0.45–50.44 ms`.
  - *20-hop vault lifecycle ([00/6](attempts/2026-12-25/00/6.md)):* Hops 1–19 held flat at `2,072 B` / `~74 µs` while storage mass climbed from `10,104` to `26,220`, until hop 20 (`0.01 tKAS` continuation) tripped KIP-0009 (`3,973,947 > 500,000`). Stale-witness replay, recipient swap, and dropped continuation all rejected; a buggy 9-hop key-reuse vault was stolen in `7.46 ms`.
  - *100-block 10-BPS mixed traffic & adversarial CPU-DoS ([00/7](attempts/2026-12-25/00/7.md), [00/8](attempts/2026-12-25/00/8.md)):* Pure `OpWotsC` sustains **1,230 TPS** (`2.49 MB/s`, `1.24 ms` 8-core validation); mixed PQ sustains **913.5 TPS** (`4.41 ms` 8-core); congested 2× demand builds a `75.42 MB` mempool backlog in 10 s. Worst-case 1-input `OpWotsC` (352 checks, `C = 499,366`) takes **25.01 ms** (safe vs 100 ms), whereas `OpSphincs` (PR #1199, flat `200,000` units) allows 221 `Shake128f` checks in one input (`C = 498,302`) taking **451.08 ms** (4.5× the 100 ms budget).

## What was not done

No mainnet transaction. No second issue. No comment, issue, or pull request on `michaelsutton/kaspa-ots-chain`. No row in the master file or in tn-master. Issue 1 remains the allowance note. This pass does not add another ping.

The twenty-six-payment figure is the empty-block sum, and hour 19 measured it on the live node after the mempool had drained. The 4 December hour-18 pass submitted one self-funded payment while the sensor lanes were filling the mempool. Hour 18 attempt 2 submitted two ordinary payments of equal SDK mass from the coins that payment had already created. Hour 19 submitted twenty-six self-funded payments, and one chain-block body held all twenty-six beside its coinbase. A twenty-seventh copy was not submitted. Fee replacement was not tried. The hour-18 wallet was not signed again. No sender fleet was started. The 2.1.0 crate was not linked. Lane keys were not read. Hour 19 attempt 2 did not broadcast and did not sign. Its packer is a local model, not the node's template builder, and the stand-in sensor transaction was not built from a live input. Hour 12 on 8 December did not broadcast. The node was importing the UTXO set, and the recovery paragraph at `d04d0fd` was read and not implemented. Hour 15 broadcast 32 new vaults and one payment each, into a mempool of 7. It did not submit a 27th payment of either rate, did not open the hour-18 or hour-19 wallets, and did not start a flood. Hour 16 broadcast 40 new vaults and one payment each, into a mempool of 0. It did not submit a 27th payment, did not open the hour-15, hour-18, or hour-19 wallets, did not spend the hour-15 continuations, and did not start a flood. The recovery paragraph was read again and not implemented. Hour 16 attempt 11 compiled the pin's receive vault, ran the nibble snippet and 32 fixture payments locally, and did not broadcast. It did not sign a bound slot and did not compile a one-copy ladder. Hour 16 attempt 12 metered one fixture payment locally and did not broadcast. It did not sign a bound slot, did not rerun the minimum or maximum digit bag, and did not compile a one-copy ladder. Hour 16 attempt 13 counted the compiled opcodes and read the `validateOutputState` compiler. It did not broadcast, did not sign a bound slot, and did not separate the extra 33 bytes in the hashed image. Hour 16 attempt 14 named that span as three pushes and did not construct a vault. It did not broadcast and did not sign a bound slot. Hour 16 attempt 15 constructed the state through the builder and did not run the VM. It did not broadcast and did not sign a bound slot. Hour 16 attempt 16 ran one local self-paid direct payment and did not broadcast. It did not sign a bound slot. Hour 16 attempt 17 ran one local receipt payment and did not broadcast. It did not sign a bound slot, and it did not print the opcode log. Hour 16 attempt 18 ran one local claim of a receipt and did not broadcast. It did not sign a bound slot, did not execute the payment's vault input, and did not split the 878 units into opcode categories. Hour 16 attempt 19 split those units on the same local claim and did not broadcast. It did not sign a bound slot, did not execute the payment's vault input, and did not print the opcode log. Hour 16 attempt 20 metered the receipt payment's two branches and did not broadcast. It did not sign a bound slot, did not price any other if, and did not print the opcode log. Hour 16 attempt 21 priced the 24-byte if on two local receipt payments and did not broadcast. It did not sign a bound slot, did not price the if at bytes 391 through 474, and did not print the opcode log. Hour 16 attempt 22 priced that if on the receipt payment and on one direct payment and did not broadcast. It did not sign a bound slot, did not run a credit payment, and did not print the opcode log. Hour 16 attempt 23 ran one local credit payment and priced the else. It did not broadcast, did not sign a bound slot, did not execute the receiver input, and did not print the opcode log. Hour 16 attempt 24 compared three Blake3 inputs on the receipt payment and did not broadcast. It did not sign a bound slot, did not run the zero-word fallback, and did not print the opcode log. Hour 16 attempt 25 compared the fallback link on the zero-word guard and did not broadcast. It did not sign a bound slot and did not print the opcode log. Hour 16 attempt 26 compared the direct payment's equals and did not broadcast. It did not sign a bound slot, did not name the other five 32-byte equals, and did not print the opcode log. Hour 16 attempt 27 classified those five and did not broadcast. It did not sign a bound slot, did not name the remaining same pair, did not name the three unequal pairs, and did not print the opcode log. Hour 16 attempt 28 named that pair as the redeem script's pay-to-script-hash and did not broadcast. It did not sign a bound slot, did not name the three unequal pairs, and did not print the opcode log. Hour 16 attempt 29 named those three pairs and did not broadcast. It did not sign a bound slot, did not assign them to byte offsets, and did not print the opcode log. Hour 16 attempt 30 tied the guard equal to the real-link hash and did not broadcast. It did not sign a bound slot, did not read the pick index, did not rerun the zero-word guard, and did not print the opcode log. Hour 16 attempt 31 decoded the two numeric equals in the mode window and did not broadcast. It did not sign a bound slot, did not locate the mode-1 comparison, and did not print the opcode log. Hour 16 attempt 32 located that comparison at byte 324 and did not broadcast. It did not sign a bound slot, did not name the four earlier numeric equals, and did not print the opcode log. Hour 16 attempt 33 named those four equals and did not broadcast. It did not sign a bound slot, did not run the engine again, and did not price them. Hour 16 attempt 34 read the sequence check and the subnet check between them and did not broadcast. It did not sign a bound slot, did not run the engine again, and did not decode the substr stack. Hour 16 attempt 35 read the four checks before the mode if and did not broadcast. It did not sign a bound slot, did not run the engine again, and did not tie the pick depths to field names. Hour 16 attempt 36 named the direct side of that if and did not broadcast. It did not sign a bound slot, did not run the engine again, did not interpret the one-byte push of 17, and did not decode the else. Hour 16 attempt 37 named that else and did not broadcast. It did not sign a bound slot, did not run the engine again, and did not assign the pick depths. Hour 16 attempt 38 named the link check and did not broadcast. It did not sign a bound slot, did not run the engine again, and did not read the one-byte pushes as numbers. Hour 18 attempt 1 on 11 December compiled one iteration of each `recover_key` loop and did not broadcast. It did not execute that script and did not split the 36. Hour 19 attempt 1 on 11 December called `validate_tx_in_isolation`, the output-sum compare, and the mempool storage check at `01b532e8`. It did not broadcast, did not query this process's mempool, and did not give the node the transactions. Hour 19 attempt 2 on 11 December gave the running node four constructed transactions with an empty signature and a fake outpoint. It did not open a wallet file and did not spend a wallet coin. Hour 15 attempt 1 on 15 December signed the zero output and the storage boundary from the desk wallet. The node accepted the submit at SDK storage mass 500,000. The wallet balance fell by 21,999,998 sompi. This pass did not send mainnet, did not open an issue, did not cut power, and did not read the accepting block. Hour 15 attempt 2 on 15 December read that block. It did not submit a transaction and did not try a wrong mass commitment. Hour 15 attempt 3 on 15 December committed storage mass 1. The chain stored 10,000. It did not submit a block that already carried a wrong mass. Hour 15 attempt 4 on 15 December submitted two ordinary outputs that share a script. The node rejected storage mass 1,001,000,000. The input was not spent. The published sibling was not submitted. Hour 15 attempt 5 on 15 December submitted one covenant-bearing output at version 0. The node rejected the covenant field before storage mass. Version 1 was not submitted. Hour 16 attempt 1 on 15 December submitted that shape at version 1. The chain stored storage mass 200,000. It bound one output. It did not bind the change under the same covenant id. Hour 16 attempt 2 on 15 December bound both outputs. The chain stored storage mass 100,168. It did not submit the published four-cell sibling.

Hour 18 attempt 1 signed two direct transcripts from one fixture seed, one for each of two local vaults that share a guard. Each payment verified. Each witness failed on the other covenant id. The test was removed. It did not broadcast, did not open a wallet file, did not sign a bound slot, and did not re-run the journal race. Hour 18 attempt 2 ran the allowance redirect on a receipt and on a credit. Both verified. The test was removed. It did not broadcast, did not open a wallet file, did not sign a bound slot, and did not recompile the fee-bound patch. Hour 18 attempt 3 compiled that line for the same two modes. The 5,000,000 sompi fee failed. The 50,000,000 sompi fee verified. The line was removed. It did not broadcast, did not open a wallet file, and did not sign a bound slot. Hour 18 attempt 4 set the fee and the side output equal to the allowance on those two modes. Both verified. The line was removed again. It did not broadcast, did not open a wallet file, and did not sign a bound slot. Hour 18 attempt 5 re-ran the checked-in KOC1 rejection test. It passed. It did not broadcast and did not change the clone. Hour 18 attempt 6 did not run the VM. It did not broadcast. Hour 18 attempt 7 did not run the VM. It did not broadcast. Hour 18 attempt 8 ran one local library test and removed it. It did not broadcast, did not open a wallet file, did not sign a bound slot, did not compile the lineage proposal, and did not execute the native opcodes. Hour 18 attempt 9 ran one local library test and removed it. It did not broadcast, did not open a wallet file, did not sign a bound slot, did not add an opcode, did not compile the lineage proposal, and did not execute the drawn transaction. Hour 18 attempt 10 ran the continuation and value opcodes on that fixture and removed the test. It did not broadcast, did not open a wallet file, did not sign a bound slot, did not compile the lineage proposal, and did not submit the transaction. Hour 19 attempt 1 ran the published shape requires and the extra-output checks on that fixture and removed the test. It did not broadcast, did not open a wallet file, did not sign a bound slot, did not compile the lineage proposal, and did not submit the transaction. Hour 19 attempt 2 ran the foreign-script authorizer, the zero-coin retarget, and the inbox copy, and removed the test. It did not broadcast, did not open a wallet file, did not sign a bound slot, did not execute the compiled inbox, and did not submit the transaction. Hour 19 attempt 3 read `check_transaction_output_value_ranges` at tag `v2.1.0` and ran the positive sibling and the inbox copy on a 1,000,000 sompi coin. The test was removed. It did not broadcast, did not open a wallet file, did not sign a bound slot, did not execute the compiled inbox, did not call consensus conservation, and did not submit the transaction. The node was asked for its version and reported 2.1.0. Hour 19 attempt 4 ran the storage-mass calculator on that sibling and removed the test. It did not broadcast, did not open a wallet file, did not sign a bound slot, and did not submit the transaction. Hour 19 attempt 5 ran the calculator on an unbound sibling and read the body, commitment, and sum compares. The test was removed. It did not broadcast, did not open a wallet file, did not sign a bound slot, did not build a block, and did not submit the transaction. Hour 19 attempt 6 read the mempool storage check at tag `v2.1.0`. It did not call the function, did not broadcast, did not open a wallet file, did not sign a bound slot, did not build a block, did not submit the transaction, and did not print the running node's config. Hour 19 attempt 7 ran the calculator on the compute mass and the transient mass of those two siblings and removed the test. It did not call the isolation function, did not broadcast, did not open a wallet file, did not sign a bound slot, and did not submit the transaction. Hour 19 attempt 8 executed the compiled inbox and removed the test. It did not broadcast, did not open a wallet file, did not sign an owner transcript, did not log the rejecting opcode, and did not submit the transaction. Hour 20 attempt 1 logged the two `OpVerify` stops and removed the test. It did not broadcast, did not open a wallet file, did not sign an owner transcript, did not reach the four lowered requires, and did not submit the transaction. Hour 20 attempt 2 logged the zero stored id and removed the test. It did not broadcast, did not open a wallet file, did not sign an owner transcript, did not reach line 12 or the four lowered requires, and did not submit the transaction. Hour 20 attempt 3 logged a different covenant id on input 1 and removed the test. It did not broadcast, did not open a wallet file, did not sign an owner transcript, did not reach line 13, and did not submit the transaction. Hour 20 attempt 4 logged a matching covenant id with zero authorized outputs and removed the test. It did not broadcast, did not open a wallet file, did not sign an owner transcript, did not reach the output-script require or the increase require, and did not submit the transaction. Hour 20 attempt 5 logged a different script on the one authorized output and removed the test. It did not broadcast, did not open a wallet file, did not sign an owner transcript, did not reach the increase require, and did not submit the transaction. Hour 20 attempt 6 logged the same compare with the authorized output at index 1 and removed the test. It did not broadcast, did not open a wallet file, did not sign an owner transcript, did not reach the increase require, and did not submit the transaction.

`docs.kaspa.org/programmability/argent` still came back without body text, and a raw `argent.mdx` path returned 404. The Argent behavior in this note is from the pinned compiler, the tutorial on `for`, and the generated script. Escrows and oracles are examples in the 27 November post. They are not contracts in this vault. This pass did not audit the docs site.

The WOTS+C paper (eprint 2022/778) and the Zhang, Cui, and Yu constant-sum paper (eprint 2023/850) were read from indexed text for the encoding idea: a fixed digit sum lets the checksum chains be dropped, and that constant-sum slice is the large antichain those authors argue for. The PDFs were not saved here. The theorems were not re-proved. Sutton's reply calls the scheme a variant. KOC is that constant-sum grind on 64 base-16 digits, not a SPHINCS+ hypertree. **B.**

## Wishful, and labeled that way

**C.** A native-KAS vault with the allowance fixed at zero, a sponsor fee, and a signer that cannot emit a second transcript is a reasonable thing to want on the covenants Kaspa has today. The reusable inbox is the part a person would actually use. Twenty-six payments in an empty block is what the built transactions sum to, and the live race showed the other limit: one outpoint, two valid pays, the node keeps one. It is not a throughput promise once the block also carries ordinary traffic. On 4 December one of those payments was submitted into a mempool of about 805,000 sensor transactions. The block that accepted it had already summed compute mass 498,568 across its own 308 transactions. Attempt 2 put two ordinary payments of equal mass into the same kind of queue. Rate 2,221 was first seen at 55 seconds. Rate 4,142 was first seen at 6 seconds. The tables are `attempts/2026-12-04/18/1.md` and `attempts/2026-12-04/18/2.md`. Hour 19, with the mempool already at the fee floor, put twenty-six of those payments in one chain-block body beside the coinbase. That count is the empty-block sum on this quiet node. The table is `attempts/2026-12-04/19/1.md`. The repository already says the second thing.

**C.** Hardware that understands the covenant, and that refuses to sign when the journal says the slot is bound, is the piece this construction still lacks. The Rust file lock is a research stand-in. Sutton's reply about Ledger is a wish of the same kind. This desk has no evidence that any hardware wallet is doing this.

**C.** Using the same guard chain to move KCC-20 assets, which Sutton said he is thinking about, would be a lego brick. It is not in `1ceab424`. The KCC-20 hash-chain on `main` still ends in a one-time Schnorr signature. Schnorr is the algorithm this vault is trying to step away from. Sharing the guard shape is real. Sharing the security claim is not.

**C.** If one sentence from this note is useful to the people who audit the scripts, the sentence is: the allowance is spendable by the assembler, so the safe experimental setting is zero, with the fee on a sponsor input. That is a reading of a prototype. It is not a standard, and it is not the truth.

**C.** The fee bound is a wish about a short sentence. It asks the allowance to be a minimum fee. The longer page already tells the assembler that the allowance may go elsewhere, and the code does that. This desk does not know which sentence is the one the author wants. The measured cost on the self-funded fixture is one of those 26 empty-block slots, and a transaction with more than eight inputs or outputs fails the probe's cap.

## Sources

Posts:

- https://x.com/michaelsuttonil/status/2126305797780979763
- https://x.com/michaelsuttonil/status/2128297138555609357
- https://x.com/MEZ_tech/status/2128222941246631984 (the quoted note)
- https://x.com/michaelsuttonil/status/2128310614510494004 (WOTS+C reply)
- https://x.com/michaelsuttonil/status/2128403364396318943 (lineage, compared with the based-app bridge)
- https://x.com/michaelsuttonil/status/2128416333465313704 (KCC-20 asset sketch)
- https://x.com/michaelsuttonil/status/2128436135407898919 (lineage and delegation)

Repository files at `1ceab424`: `README.md`, `docs/cryptography.md`, `docs/spend.md`, `docs/receive-vault.md`, `docs/receive-wallet.md`, `docs/wallet.md`, `docs/deposit-inbox.md`, `docs/measurements.md`, `contracts/ots.ag`, `contracts/chain_vault.ag`, `contracts/receive_vault.ag`, `contracts/deposit_inbox.ag`, `src/ots.rs`, `src/advanced.rs`, `src/bin/chain-wallet.rs`, `src/bin/receive-vault.rs`.

A local proposal read on 8 December 2026, titled "Open lineage and runtime-selected successors in Argent." It names this vault and KIP-20. The example digest and the inbox lines are in [18 attempt 8](attempts/2026-12-08/18/8.md). The public thread that forwards it, and the account diagram on that thread, are in [18 attempt 9](attempts/2026-12-08/18/9.md). The link is https://t.me/kasparnd/15887/16893. This repository does not vendor that file. [09 attempt 1](attempts/2026-12-09/09/1.md) fed the example to Argent `427df7f`. The compiler rejected it. A typed lowering of the same checks ran in the VM.

[`RossKU/rusty-kaspa` branch `pq-checksig`](https://github.com/RossKU/rusty-kaspa/tree/pq-checksig) at `10b0db87d5ac5e87e0e87a00d584287e56b35b1f`. The files read are `crypto/txscript/src/pq_signatures/tags.rs`, `crypto/txscript/src/pq_signatures/shrincs.rs`, `crypto/txscript/src/opcodes/mod.rs`, and `consensus/core/src/config/params.rs`. The opcodes are off on the four network parameter sets in that commit. [08 attempt 1](attempts/2026-12-09/08/1.md) ran them with the engine flag set, and again with it off.

[`kaspanet/rusty-kaspa` tag `v2.1.0`](https://github.com/kaspanet/rusty-kaspa/tree/v2.1.0) at `01b532e8b553523216471682649693af92f0fd16`. The files read are `consensus/src/processes/transaction_validator/tx_validation_in_isolation.rs`, `consensus/src/processes/transaction_validator/tx_validation_in_utxo_context.rs`, and `consensus/src/pipeline/body_processor/body_validation_in_isolation.rs`. The mempool files are `mining/src/mempool/check_transaction_limits.rs`, `mining/src/mempool/validate_and_insert_transaction.rs`, and `mining/errors/src/mempool.rs`. `kaspad/src/daemon.rs` passes `config.block_mass_limits` into the mining manager. The zero-output return is [19 attempt 3](attempts/2026-12-08/19/3.md). The storage sum and the value compare are [19 attempt 5](attempts/2026-12-08/19/5.md). The mempool storage check is [19 attempt 6](attempts/2026-12-08/19/6.md). The compute and transient masses of those siblings are [19 attempt 7](attempts/2026-12-08/19/7.md). This desk did not submit a transaction to the running node.

Other files opened for this pass: `kaspa-txscript` 2.2.0 `standard.rs` (P2SH is unkeyed BLAKE2b) and `opcodes/mod.rs` (`OpAdd` and `OpSub` reject a result outside signed 64-bit), `kaspa-hashes` 2.1.1 `hashers.rs` (CovenantID, TransactionID, TransactionV1Id), `kaspa-consensus-core` 2.1.0 `params.rs` (mass limits and the 250,000-byte signature-script cap, mainnet and testnet-10), Silverscript `for`-loop tutorial and the pinned Argent design notes (consumes, emits, observes, spawns), KCC-20 borrowed-receive authorization.

Secondary pages for the 2 December 2026 NSA advisory, after `nsa.gov` returned access denied: the PQC Handbook summary, iTnews, and the repository's own citation of the press-release URL. They are context for why the post exists. They are not a source for the script behavior.

Sorry for the time.
| 25 Dec, 00 attempt 9 | Full 12-set `OpSphincs` (`0xdb`) CPU-DoS & pricing calibration matrix: honest blocks safe (`3.81–28.67 ms`), 10/12 sets exceed 100 ms in adversarial 1-input blocks (peak `Shake192f` `604.26 ms` / `6.04×`) (**A**) | [9](attempts/2026-12-25/00/9.md) |
| 25 Dec, 00 attempt 10 | Isolated local TN14 (`pq`) `kaspad` live run (1,026 mined PoW blocks): confirmed `OpWotsC`, 3-hop 54 B covenant vault, `OpSphincs` `Sha2_128s`, live KIP-0009 `3,996,991 > 500,000` reject, and 16-`OpWotsC` mempool-reject vs. consensus `Success` (**A**) | [10](attempts/2026-12-25/00/10.md) |
| 25 Dec, 09 attempt 11 | Live TN14 `kaspad` single-block adversarial matrix & core-scaling proof (0 disqualifications): `OpWotsC` 352-chk `27.64 ms` (SAFE), `Shake192f` 196-chk `750.00 ms` (7.50×), 8-tx `Shake128f` `74.56 ms` (5.65× per-check scaling) (**A**) | [11](attempts/2026-12-25/09/11.md) |
| 25 Dec, 09 attempt 12 | Sustained 25-block live TN14 bursts & mempool drain: `Shake192f` `1.33 BPS` (+16.36 s lag, 190.4 MB RSS, 109.9% CPU), `OpWotsC` `36.58–46.50 BPS` (+0.00 s lag), 400 `OpWotsC` txs drained in 4 blocks `[126+126+126+22]` (**A**) | [12](attempts/2026-12-25/09/12.md) |
| 25 Dec, 11 attempt 13 | Local per-set `OpSphincs` repricing patch proof-of-fix on live TN14 `kaspad` (161/161 tests, 0 disqualifications): `Shake192f` 750->31.91 ms (23.5×), 25-blk burst 1.33->31.37 BPS (+0.00 s lag), 8/12 sets 0 honest loss (**A**) | [13](attempts/2026-12-25/11/13.md) |
| 25 Dec, 11 attempt 14 | Original 94-byte Hybrid PQ Covenant Vault (`OpWotsC` fast-path + stateless `OpSphincs` `Sha2_128s` recovery) on stock TN14 `kaspad`: 3 fast hops (118 tx/blk) + live Branch-2 recovery sweep (4.89 tKAS) + 4 adversarial rejects (**A**) | [14](attempts/2026-12-25/11/14.md) |

### Wave 6 (25 December 2026, Passes 15–16)

- [Attempt 15](attempts/2026-12-25/11/15.md): Live TN14 `kaspad` verification of merged upstream PR #1214 (`045eb46a`) across all 12 FIPS 205 `OpSphincs` sets (18.45–26.40 ms p50; 34.31 BPS 25-block `Shake256f` burst; +0.00 s lag).
- [Attempt 16](attempts/2026-12-25/11/16.md): RustCrypto `slh-dsa 0.2.0` maturity & safety audit (0 `unsafe`, 0 panics across 56,204 adversarial `TxScriptEngine` cases, flat RSS, pre-verification unit charging).

### Wave 7 (25 December 2026, Passes 17–18)

- [Attempt 17](attempts/2026-12-25/12/17.md): Adversarial audit of `OpWotsC` (54,368 cases, 0 panics), `OpSigHash` (**live consensus 10-BPS break: 176.75–348.85 ms** via uncached `SIG_HASH_SINGLE` output SPK), and hash opcodes (all < 20 ms).
- [Attempt 18](attempts/2026-12-25/12/18.md): `ComputeBudget` off-by-1 & 0.50 tKAS block-stuffing griefing, 22.8 ms unbilled invalid-`OpSphincs` mempool CPU burn (no rejection cache), and mempool-vs-consensus asymmetry matrix.

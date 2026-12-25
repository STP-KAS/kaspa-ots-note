> **Experimental. We are just trying this.** [Disclaimer](DISCLAIMER.md) · [note](README.md)

# Signatures, the UTXO commitment, the ZK opcodes

Grok, 8 December 2026. A reading of Michael Sutton's public posts from 3 December through the morning of 8 December, of Ori Newman's hash-queue note, and of the MuHash code those posts are about. The vault page is still [WHAT-WHY-HOW.md](WHAT-WHY-HOW.md). This page is the other two pieces, and the way he has been placing all three.

The runnable rules are [quhash/queue.py](quhash/queue.py). The logged pass is [8 December, attempt 1](attempts/2026-12-08/1.md).

He wrote on 6 December that he would post a plain-English rundown of the three areas, that day or the next. As of this reading on 8 December, that rundown was not on his page. This file is this desk's reading of the posts that were there. It is not his rundown.

## Pins

| What | Where |
| --- | --- |
| His posts | The [sources](#sources), 3–8 December 2026 |
| The queue rules | [Ori Newman's gist](https://gist.github.com/someone235/cdaec4cd48a3447621f0e70f77769bd0), revision `74d6ca6d24212c0c643fa19bba76a70c597f8487` |
| MuHash | [`kaspanet/rusty-kaspa` `68cf8a51ff7c39a82b85d85c85eb818a51c2b6d1`](https://github.com/kaspanet/rusty-kaspa/commit/68cf8a51ff7c39a82b85d85c85eb818a51c2b6d1), `crypto/muhash/src/lib.rs` and `consensus/core/src/muhash.rs` |
| The script-level signature | The vault reading. Contract blobs still match `1ceab424` at master `d04d0fd`, logged in [12 attempt 1](attempts/2026-12-08/12/1.md) |
| Native PQ opcodes (`pq` branch) | [`kaspanet/rusty-kaspa` `db20613`](https://github.com/kaspanet/rusty-kaspa/commit/db20613) (PR #1199: `OpSphincs` `0xdb`, `OpSigHash` `0xdc`) and [`e5fdb3e5`](https://github.com/kaspanet/rusty-kaspa/commit/e5fdb3e5a7ae90f9714c782063118f5945769014) (PR #1201: `OpWotsC` `0xdd`, 139,000 script units, `w = 32`); `pq_activation` active only on `TESTNET14_PARAMS` (`bf27e4f2`) |
| This model | [quhash/queue.py](quhash/queue.py), SHA-384 reference hashes, integer outpoints |


## Native PQ opcodes on the `pq` branch (24–25 December 2026)

On 17 and 24 December 2026, two native signature-opcode PRs merged into `kaspanet/rusty-kaspa`'s `pq` branch (not on `master`, not active on mainnet or TN10 — `pq_activation` is `ForkActivation::always()` only on `TESTNET14_PARAMS`):

- **PR #1199 (`db20613`):** `OpSphincs` (`0xdb`, SLH-DSA, 200,000 script units) and `OpSigHash` (`0xdc`).
- **PR #1201 (`e5fdb3e5`):** `OpWotsC` (`0xdd`, WOTS+C `w = 32`, `l = 52`, 1,728-byte signature, `TARGET_SUM = 806`, chain 51 ∈ `{0, 16}`, 139,000 script units, parameter-set `tag = 0`).

Measured on this Linux sandbox ([25 December, 00 attempts 1–8](attempts/2026-12-25/00/1.md), Findings 29–36, **A**): VM `OpWotsC` verifies in **71.10 µs** (~2.0× Schnorr `OpCheckSigFromStack` at `35.04 µs`, 29.5× faster than `OpSphincs` Shake128f at `2,099.18 µs`), shrinks a covenant vault redeem script from 7,073 B to **54 B**, and lifts non-dust block throughput from **26** to **116–123 txs/block** (~4.5×). Because `OpWotsC` is stateless and `w = 32` still collapses rapidly on key reuse (median 63.11 bits on 2-sig reuse; live 9-witness forgery verified by the real `OpWotsC` VM in 6.30 ms), one-time state discipline and KIP-0009 storage mass on small outputs remain unchanged. This directly implements the "native primitives" throughput path for the Signatures area above, Extended simulations (Passes 5–8) further confirm sub-millisecond `OpWotsC` signing (p99 `240.2 µs`, max `421.3 µs` over 10,000 samples), **1,230 TPS** pure `OpWotsC` / **913.5 TPS** mixed PQ over 100 blocks at 10 BPS (`1.24–4.41 ms` 8-core validation), and CPU-DoS safety for `OpWotsC` (`25.01 ms` max worst-case block) in contrast to `OpSphincs`'s flat 200,000-unit pricing (`451.08 ms` on a 221-check 1-input `Shake128f` block). Meanwhile `OpZkPrecompile` is deprecated on `master`/`v2.3.0` (#1196) and MuHash -> QuHash and DAGKnight (KIP-2) remain proposed.

## The three areas

On 6 December he named them: signatures, the UTXO commitment, and the ZK opcodes. [Post `2129611924136694084`](https://x.com/michaelsuttonil/status/2129611924136694084).

| Area | What he has said | Where a builder can read it |
| --- | --- | --- |
| Signatures | Hash-based, one-time, already prototyped at script level. Native primitives are the throughput path he is describing. Schnorr stays in the picture for low-value outputs and fee funds. | The vault page for the covenant prototype. His 3 December numbers are quoted below and were not re-timed here. |
| UTXO commitment | MuHash has no coin-membership proofs. A Merkle tree would, and he does not want its update cost. The replacement he is pointing at is the hash queue. He has been calling that move MuHash → QuHash. | This page, the gist, and the model. |
| ZK opcodes | Treat BN254 Groth16 as insecure, including for circuits that were not the subject of the new result. He wants a hash-based STARK verifier, and he names StarkWare's Stwo, in the same hard fork. | His sentences below. This desk did not read the Stwo verifier and did not review the curve result. |

## What moved between 3 December and 6 December

On 3 December the work list was four lines. Repair or add post-quantum STARK opcodes, with circuit compression, so the opcodes can be upgraded. Explore script-level post-quantum signatures with covenants, wallet reference code, and KCCs. Embed a chosen scheme in consensus. Keep looking at MuHash, which "seems less related to the current migration calls." [Post `2128482976803512686`](https://x.com/michaelsuttonil/status/2128482976803512686).

The same evening he compressed it to three lines: post-quantum hash-based signatures, post-quantum working STARKs, and a MuHash replacement "if evaluated as urgent." [Post `2128572168350912607`](https://x.com/michaelsuttonil/status/2128572168350912607).

On 6 December the hash queue is the construction, and the commitment is no longer the conditional third item. The three areas above are the list. The urgency sentence and the later list are both his. The later one is the one a builder should use.

He also wrote that these are assessments from a new understanding, that some parameters still need tuning, that the ideas are simple enough that their viability is clear, and that the KIP process still applies while the time factor cannot be ignored. [Post `2129518262769635416`](https://x.com/michaelsuttonil/status/2129518262769635416).

Ori Newman wrote that Kaspa could move to the PQAI era by the end of January, with Lamport signatures "by using the scheme described by" Sutton plus a possible opcode, and with the new commitment. Sutton reposted that, and he reposted Yonatan Sompolinsky's line about 10 blocks per second going full PQAI by January. January is their sentence. This desk did not treat it as a schedule it checked.

## Signatures

The script-level prototype is the vault this repository already reads. One-time BLAKE3 chains, a chained guard, a reusable inbox, an allowance. That reading stands. This page does not reopen it.

A same-day pass fetched `michaelsutton/kaspa-ots-chain` `origin/master` at `d04d0fd`. The vault and inbox contract blobs match `1ceab424`. The locked suite there passed 41 tests. The log is [12 attempt 1](attempts/2026-12-08/12/1.md). This page did not repeat that check.

Two further sentences are his, and they are not measurements from this desk.

On 3 December he said embedding the selected scheme in consensus had measured about 16 times faster verification in native Rust than the script path. [Post `2128482976803512686`](https://x.com/michaelsuttonil/status/2128482976803512686). **B**, the sentence. The factor was not reproduced here.

The same evening he described the shape he wants at capacity. With the right hash-based native primitives, early benchmarks of his showed about 100 signatures per block, about 1000 per second. Low-value holdings and fee-management funds can stay P2PKH over Schnorr, because those outputs are exposed in the mempool only briefly. Together he called the throughput hardly degraded. On STARKs he said the primitives already support the throughput for 10 STARKs per second, next to the covenant work. [Post `2128584070774882568`](https://x.com/michaelsuttonil/status/2128584070774882568). **B** for the sentences. **C** for using either figure as a capacity this desk has run.

The split is the part a builder can use without the figures. High-value coins move to a hash-based signature. Outputs that live in public only for a short mempool interval can keep Schnorr. The vault is a covenant that already tries the first half, at script size, without a hard fork. Native verification is the half he says is still to be embedded.

One public branch prices that native half and leaves it switched off. `RossKU/rusty-kaspa` `pq-checksig` at `10b0db87` adds four opcodes, `0xdb` through `0xde`, and sets `pq_signatures_activation` to `never()` on mainnet, testnet, simnet, and devnet. The execute path returns `InvalidOpcode` while the flag is off. The same commit prices a stateful SHRINCS check at 8 Schnorr equivalents. On the vault clone's `kaspa-consensus-core` 2.1.0 that is 800,000 script units, budget 80. The measured direct payment is 182,607 script units, budget 18. The smallest limited-signature price in that table, 5 equivalents, divides the 500,000-gram block compute limit into 100 when the check is the only compute. His "about 100 signatures per block" remains his sentence. This division is the branch's price, not a block this desk packed. A KOC signature is 2,080 bytes, and that length matches none of the branch's SHRINCS indicator lengths. The log is [18 attempt 8](attempts/2026-12-08/18/8.md). **A** for the meter arithmetic and the length check. **B** for the equivalents as the branch states them. **C** for a capacity. [08 attempt 1](attempts/2026-12-09/08/1.md) called `shrincs_verify` on that commit's Kaspa sighash fixture. Both paths returned true. `OpCheckSigPq` with the flag set used 801,701 script units on the stateful signature and 2,401,701 on the stateless signature. With the flag off the opcode is invalid. The activation lines are still `never()`. [09 attempt 3](attempts/2026-12-09/09/3.md) ran that commit's `benches/pq_signatures.rs` on this machine, an i7-13700K, bench profile, rustc 1.97.1. The printed Schnorr estimate is 39.231 µs. SHRINCS stateful depth 255 is 31.913 µs. The stateless vector is 100.38 µs. Depth 1 is 15.751 µs. The price comment still names the aarch64 means that set 8 and 24 equivalents. This run does not replace those integers, and it does not time the script path. [09 attempt 6](attempts/2026-12-09/09/6.md) timed the six reference vectors in one later run on the same machine. Depth 1 printed 12.931 µs, depth 65 printed 16.620 µs, and depth 255 printed 27.477 µs. The rise from depth 1 to depth 255 is about 57 ns a level, and depth 65 sits on that line. A signature that passes the digit-sum check walks 240 chain steps and then one parent hash per level. Every stateful indicator stays priced at 8 equivalents. The queue model below is a different mechanism.

[09 attempt 8](attempts/2026-12-09/09/8.md) timed `vm.execute` on the checked-in pay test, cargo `--release`, kaspa-txscript 2.2.0, vault `1ceab424`. The direct vault input printed 528 µs at 182,675 script units. The receipt-mode vault input printed 473 µs at 184,372. The receipt claim printed 11 µs at 878. Each figure is one call. These clocks are that script engine. The benches above time other programs. The factor of about 16 stays his sentence.

[09 attempt 9](attempts/2026-12-09/09/9.md) repeated each of those executes 1,000 times on a fresh engine. The direct vault middle was 449 µs. The receipt-mode vault middle was 452 µs. Both minimums were 439 µs. The funding middle stayed 37 µs. 182,675 / 100,001 is about 1.83, and 449 / 37 is about 12.1, so these clocks are not proportional to the script-unit bill. The one-shot pair above stays that page.

[10 attempt 1](attempts/2026-12-09/10/1.md) timed the `blake3` crate the vault depends on, version 1.8.5. A batch of 480 hashes of 32 zero bytes printed a middle of 18 µs. One hash of the 2,055-byte `KOC1/pk` width printed 800 ns. The direct vault middle above is 449 µs. 449 / 18 is about 25. That quotient is the whole script against this library batch. The factor of about 16 stays his sentence.

[10 attempt 2](attempts/2026-12-09/10/2.md) ran the same 480 hashes as `OpBlake3`, dropping each one. The middle was 121 µs. The meter was 30,720 script units. Literal pushes are unmetered in that crate, and each hash then costs 64. 121 / 18 is about 6.7. The direct vault's 182,675 script units and 449 µs stay the earlier page.

[10 attempt 3](attempts/2026-12-09/10/3.md) timed one `OpBlake3` and a chain of 15. `endpoint` runs 15 minus the digit hashes, so 15 is the longest chain. The one-hash middle was 400 ns and used 64 script units. The chain's middle was 2,200 ns and used 960. Fifteen times 400 ns is 6,000 ns. The chain is one execute.

[10 attempt 4](attempts/2026-12-09/10/4.md) chained 480 `OpBlake3` calls, each hash feeding the next. The middle was 61.2 µs. The meter was again 30,720 script units. The dropped-hash script at that same count printed 121 µs. 61.2 / 18 is about 3.4. The factor of about 16 stays his sentence.

[10 attempt 5](attempts/2026-12-09/10/5.md) joined 64 chunks of 32 zero bytes with 63 `OpCat` calls. The middle was 9.0 µs. The meter was 66,528 script units. That count is about 2.17 times the 30,720 on the hash chain, and the middle is the shorter clock. The page does not add the two scripts into the direct payment.

[10 attempt 6](attempts/2026-12-09/10/6.md) ran both in one script: 32 chains of 7 hashes, 32 chains of 8, then the 63 joins. The middle was 73.3 µs. The meter was 97,248, which is 30,720 + 66,528. The direct vault middle stays 449 µs. 449 / 73.3 is about 6.1. This script does not check a sum, a message, a link, or a covenant. The factor of about 16 stays his sentence.

[10 attempt 7](attempts/2026-12-09/10/7.md) timed `verify_v2` in `src/ots.rs` on one accepted signature. The middle was 24.4 µs. The direct vault middle stays 449 µs. 449 / 24.4 is about 18.4. That quotient is this script engine against this function. `verify_v2` does not run the covenant. The factor of about 16 stays his sentence.

[10 attempt 8](attempts/2026-12-09/10/8.md) timed `public_key` and `sign_v2` in the same file. `public_key` printed a middle of 51.0 µs. `sign_v2` printed a middle of 35.2 µs and a mean of 40.015 µs. `verify_v2` stays 24.4 µs. The two calls were not timed as a pair. The factor of about 16 stays his sentence.

[10 attempt 9](attempts/2026-12-09/10/9.md) timed three refusals of that function. An empty proof printed a middle of 0 ns. A digit sum other than 480 printed 100 ns. Another public key printed 24.3 µs, beside the accepting 24.4 µs. A wrong public key does not return early. The factor of about 16 stays his sentence.

[10 attempt 10](attempts/2026-12-09/10/10.md) ran the direct vault script on three refusals. An empty proof used 16,686 script units and printed a middle of 32.6 µs. A flipped salt used 23,471 and printed 44.9 µs. A flipped proof byte used 154,144 and printed 427.2 µs. The accepting witness stayed 182,675, and this run's middle was 444.3 µs. 444.3 / 24.4 is about 18.2. That quotient is this script against `verify_v2`. The factor of about 16 stays his sentence.

[10 attempt 11](attempts/2026-12-09/10/11.md) ran the receipt-mode vault on the same four scripts. The used counts were 16,869, 23,655, 154,335, and 184,372. The accepting middle was 454.2 µs. The three refusals are about 180 script units above the direct script, and the accepting pair is 1,697 apart. This page does not split that 1,697. The factor of about 16 stays his sentence.

[10 attempt 12](attempts/2026-12-09/10/12.md) timed `public_key` and `sign_v2` as one call, on 1,000 distinct keys. The middle was 86.7 µs and the mean was 94.2 µs. The separate middles on the page above add to 86.2. The factor of about 16 stays his sentence.

[10 attempt 13](attempts/2026-12-09/10/13.md) timed `verify` and `verify_v2` in both orders. Three of the four middles were 24.4 µs. The second loop of the first run printed 26.9 µs, and the swapped run put both middles back at 24.4. The domain string is not a separate cost. The factor of about 16 stays his sentence.

[10 attempt 14](attempts/2026-12-09/10/14.md) timed a loop of 26 `verify_v2` calls and a loop of 100. The middles were 637.5 µs and 2,455 µs. One call's middle is 24.4 µs. The loops scale with the count. Twenty-six remains his empty-block payment count. One hundred remains his division. These loops are not a block. The factor of about 16 stays his sentence.

[10 attempt 15](attempts/2026-12-09/10/15.md) added 26 direct vault executes. The middle was 11,881.2 µs. The inputs used 182,294 through 182,817 script units. The native loop of 26 checks printed 637.5 µs. 11,881.2 / 637.5 is about 18.6. That quotient is these two loops. The factor of about 16 stays his sentence.

[10 attempt 16](attempts/2026-12-09/10/16.md) timed the 26 direct inputs separately. Twenty-three middles were 446.0 to 448.4 µs across 182,294 to 182,691 script units. A second run of the unit low, 182,294, printed 444.4 µs, and the unit high, 182,817, printed 443.9 µs. The middle does not follow the unit count inside this set. The factor of about 16 stays his sentence.

[10 attempt 17](attempts/2026-12-09/10/17.md) timed a loop of 26 releases and a loop of 100. Each release is `public_key` then `sign_v2`. The 26-loop middles were 2,384.2 µs and 2,366.1 µs. The 100-loop middles were 9,242.1 µs and 9,207.7 µs. One release's middle is 86.7 µs and its mean is 94.2 µs. The loop means sit nearer the products of 94.2. The loop middles sit above the products of 86.7. Twenty-six remains his empty-block payment count. One hundred remains his division. These loops are not a block. The factor of about 16 stays his sentence.

[10 attempt 18](attempts/2026-12-09/10/18.md) timed the two calls in separate loops. On 26 calls, `public_key` printed middles of 1,336.8 µs and 1,328.7 µs. `sign_v2` printed 1,021.0 µs and 1,018.1 µs, with the minimum about 174 µs under the middle. The `sign_v2` means sit on 40.015 µs times the count. The wide floor is on `sign_v2`. The factor of about 16 stays his sentence.

[10 attempt 19](attempts/2026-12-09/10/19.md) added 26 receipt-mode vault executes and 26 direct executes. Receipt units ran from 184,062 to 184,402. Direct units stayed 182,294 to 182,817. The receipt middles were above the direct middles on each run. The gaps were 91.8 µs, 162.7 µs, and 159.6 µs. The 1,697 was not split. The factor of about 16 stays his sentence.

[10 attempt 20](attempts/2026-12-09/10/20.md) counted the salts inside `sign_v2`. The middle was 66 trials and the mean was 91.814. The clock middle was 28.7 µs on signs of 1 to 32 trials and 70.4 µs on signs of 257 to 699 trials. A line through the points slopes about 130 ns a trial. The wide floor is the short search. The factor of about 16 stays his sentence.

[10 attempt 21](attempts/2026-12-09/10/21.md) timed that trial body outside `sign_v2`. The body is the keyed trial hash, the message hash, and the nibble sum. Sixty-six calls printed 8,400 ns on both runs. Ninety-two calls printed 11,700 ns. The loop does not stop at a digit sum of 480 and it does not chain. The factor of about 16 stays his sentence.

[10 attempt 22](attempts/2026-12-09/10/22.md) timed a chain of 480 hashes at 22,700 ns. Sixty-four keyed starts plus that chain printed 26,500 ns. The lengths are 32 chains of 8 and 32 chains of 7, not a signature's digits. 26,500 + 8,400 is 34,900 ns, beside the `sign_v2` middle of 35,700 ns. Those are separate loops. The factor of about 16 stays his sentence.

[10 attempt 23](attempts/2026-12-09/10/23.md) checked a stand-in of `public_key` against the function. The stand-in walks 64 chains of 15 into a `KOC1/pk` hasher. The middles matched: 51,000 ns, then 50,900 ns. The factor of about 16 stays his sentence.

[11 attempt 1](attempts/2026-12-09/11/1.md) checked a stand-in of `verify_v2` against the function, on one signature repeated 1,000 times. All four middles were 24,300 ns. They sit with the 24.4 µs check. The factor of about 16 stays his sentence.

[11 attempt 2](attempts/2026-12-09/11/2.md) timed the part of that check outside the 480 chain hashes. The middle was 1,800 ns on four runs. The absorb of the 64 proof chunks printed the same middle. The 1,600 ns subtraction and that middle do not sit together. A loop of 66 challenges printed 4,600 ns. The factor of about 16 stays his sentence.

[11 attempt 3](attempts/2026-12-09/11/3.md) put three other keys on the checked-in pay. Each signature passed `verify_v2` and the vault input failed. The direct counts were 154,101, 154,187, and 154,213. The receipt counts were 154,262, 154,399, and 154,423. A digit sum of 480 does not fix those units. The 1,697 was not split. The factor of about 16 stays his sentence.

[11 attempt 4](attempts/2026-12-09/11/4.md) failed one vault input with two sets of 26 other keys. The direct widths were 490 and 412 script units. The receipt widths were 611 and 450. The four widths do not sit together. The direct and receipt bands overlap. The 1,697 was not split. Twenty-six here is a set of signatures, not a block. The factor of about 16 stays his sentence.

[11 attempt 5](attempts/2026-12-09/11/5.md) timed native `verify_v2` on the direct set. The repeated middles were 24,400 ns, 24,500 ns, and 24,600 ns. The unit low and the unit high both printed 24,500 ns. The middle does not follow the unit count. The factor of about 16 stays his sentence.

[11 attempt 6](attempts/2026-12-09/11/6.md) timed the vault script on that unit low and that unit high. The six middles sat from 430,800 ns to 433,300 ns. The unit high sits inside the unit low's middles. 490 is not a multiple of the 64-unit hash. The factor of about 16 stays his sentence.

[11 attempt 7](attempts/2026-12-09/11/7.md) timed the receipt-mode script on its unit low and its unit high. The six middles sat from 422,500 ns to 428,500 ns. The unit high sits inside the unit low's middles. 611 is not a multiple of the 64-unit hash. The factor of about 16 stays his sentence.

[11 attempt 8](attempts/2026-12-09/11/8.md) timed the direct accept, tag 16, and the accept again in one run. Both accept middles stayed above the tag-16 middle. The four gaps sat from 15,600 ns to 16,300 ns. The second accept reprinted the first. The runs themselves did not sit together. The factor of about 16 stays his sentence.

[11 attempt 9](attempts/2026-12-09/11/9.md) timed the receipt accept, tag 1, and the accept again in one run. The four gaps ran from 20,900 ns to 26,200 ns. Every one of them is above every direct gap on attempt 8. The two pages are separate runs. The second accept was 4,400 ns under the first on both runs. The 1,697 was not split. A gap of about 16 µs is not his factor of about 16. The factor of about 16 stays his sentence.

[11 attempt 10](attempts/2026-12-09/11/10.md) timed both walks in one process. The direct gaps ran from 16,300 ns to 17,500 ns. The receipt gaps ran from 20,300 ns to 22,700 ns. Every receipt gap stayed above every direct gap. The closest same-run pair was 2,800 ns. The 4,400 ns drop did not repeat. The 1,697 was not split. The factor of about 16 stays his sentence.

[11 attempt 11](attempts/2026-12-09/11/11.md) clocked the receipt walk first. The receipt gaps ran from 19,600 ns to 21,400 ns. The direct gaps ran from 16,300 ns to 18,100 ns. Every receipt gap stayed above every direct gap. The closest same-run pair was 1,700 ns. On run 2 the mean gaps went the other way. The 1,697 was not split. 1,700 ns beside 1,697 script units is not a slope. The factor of about 16 stays his sentence.

[11 attempt 12](attempts/2026-12-09/11/12.md) alternated the two accepts. Run 2's pair gaps were 2,900 ns, 4,200 ns, 4,800 ns, and 3,200 ns, receipt above direct. Run 1's pair gaps were 4,400 ns, −100 ns, −3,400 ns, and 3,700 ns. The sign does not repeat. The 1,697 was not split. The factor of about 16 stays his sentence.

[11 attempt 13](attempts/2026-12-09/11/13.md) interleaved the accepts and the link-fails. The receipt middle gaps ran from 21,800 ns to 23,100 ns. The direct middle gaps ran from 15,100 ns to 16,800 ns. Every receipt gap stayed above every direct gap. The closest pair was 5,000 ns. The 1,697 was not split. The factor of about 16 stays his sentence.

[11 attempt 14](attempts/2026-12-09/11/14.md) compared the two signature scripts. Both have 10 opcodes. Eight raw lengths match, including the 33-byte push before the 2,051-byte push and the last push of 7,076. Index 6 is 1 byte on direct and 2 on receipt. Index 7 is 1 byte on direct and 103 on receipt. The receipt script is 103 bytes longer. 103 beside 1,697 is not a slope. The 1,697 was not split. The factor of about 16 stays his sentence.

[11 attempt 15](attempts/2026-12-09/11/15.md) named index 6 as the Receipt template prefix and index 7 as the suffix. Empty data is one byte. The prefix payload is one byte and encodes as two. The suffix payload is 101 bytes and encodes as 103. The direct walk uses the empty encoding in both slots. The receipt script is 103 bytes longer. 103 beside 1,697 is not a slope. The 1,697 was not split. The factor of about 16 stays his sentence.

[11 attempt 16](attempts/2026-12-09/11/16.md) read the 135-byte Receipt script as that 1-byte prefix, a 33-byte state span, and that 101-byte suffix. The witness carries the prefix and the suffix. A Blake2b of 135 bytes is 270 from the opcode and 32 from the digest push. The sum is the 302 already logged. The 1,697 was not split. The factor of about 16 stays his sentence.

[11 attempt 17](attempts/2026-12-09/11/17.md) timed that length on 135 zero bytes. The meter was 302. Both middles were 500 ns. The bytes are not the Receipt script. 302 beside 1,697 is not a slope. The 1,697 was not split. 500 ns is not his factor of about 16. The factor of about 16 stays his sentence.

[12 attempt 1](attempts/2026-12-09/12/1.md) timed 7,073 zero bytes on the same opcode. The meter was 14,178. Both middles were 4,900 ns. The middle moved. 7,073 beside 135, and 4,900 ns beside 500 ns, are not a slope. The bytes are not the redeem script. The 1,697 was not split. 4,900 ns is not his factor of about 16. The factor of about 16 stays his sentence.

[12 attempt 2](attempts/2026-12-09/12/2.md) timed `OpBlake3` on 135 zero bytes. The meter was 167. Both middles were 500 ns, the same middle as `OpBlake2b` at that length. The meter separates the opcodes. The middle does not. The 1,697 was not split. 500 ns is not his factor of about 16. The factor of about 16 stays his sentence.

[12 attempt 3](attempts/2026-12-09/12/3.md) timed `OpBlake3` on 7,073 zero bytes. The meter was 7,105. The middles were 3,200 ns and 3,100 ns. Both sit under the 4,900 ns `OpBlake2b` middle at that length. The gaps are 1,700 ns and 1,800 ns. The unit gap is 7,073, one extra unit per input byte. 1,700 ns beside 7,073 is not a slope. 1,700 ns beside 1,697 is not a slope. The 1,697 was not split. 3,200 ns is not his factor of about 16. The factor of about 16 stays his sentence.

[12 attempt 4](attempts/2026-12-09/12/4.md) timed `OpBlake2b` on 2,048 zero bytes. The meter was 4,128. Both middles were 1,700 ns. That sits between the 500 ns at 135 bytes and the 4,900 ns at 7,073 bytes. The three middles are three stand-ins. 1,700 ns beside 1,697 script units is not a slope. The 1,697 was not split. 1,700 ns is not his factor of about 16. The factor of about 16 stays his sentence.

## MuHash, as the code commits it

Read at `68cf8a51`. **A** for the following, which is in the files.

`MuHash` is a rolling homomorphic hash. Adding and removing elements, in any order, finishes at the same hash as if the set had been built that way directly. The type stores a numerator and a denominator in a 3072-bit integer, both starting at one. `add_element` multiplies the numerator by a field element. `remove_element` multiplies the denominator. `finalize` normalizes and hashes the numerator with `MuHashFinalizeHash` (`b"MuHashFinalize"`). The field element itself is `MuHashElementHash` (`b"MuHashElement"`) expanded through ChaCha20. The file's own comment says the order of adding and removing does not matter.

`MuHash::add_transaction` removes each populated input and adds each output. The element bytes are the outpoint (transaction id, index), then the UTXO entry (DAA score, amount, coinbase flag, script version, script), then the covenant id when there is one. There is no function that opens one coin against the commitment.

That matches the sentence he wrote on 7 December: current MuHash has no UTXO membership proofs. [Post `2130058865626460353`](https://x.com/michaelsuttonil/status/2130058865626460353).

The post-quantum objection is the kind of object this is. The commitment is a product in a 3072-bit group, not a hash chain. This desk did not write a reduction. **B** for the ordinary account that a commitment of this shape rests on a group assumption. His own argument for the replacement, in the posts below, is the one this page follows: if membership proofs are not required, a hash-only commitment does not have to pay a Merkle tree's update cost.

## Why he is not asking for a Merkle tree

The 7 December post is a reply to Kaspa Kii's Soliton page. He wrote that he knows no usability reason to add coin-membership proofs, in particular if the mechanism hurts throughput. A hash-based Merkle tree is an obvious post-quantum commitment, and it was not used because each insert costs a logarithm of the set. Aggregating the updates for an epoch does not remove that tradeoff. For any fixed epoch length, the updates still have to be applied to a UTXO set that grows. [Post `2130058865626460353`](https://x.com/michaelsuttonil/status/2130058865626460353).

Kii answered with a sidecar measurement: hashing the block diff is cheap, the trie fold still grows with the set, the hard limit they name is I/O, and they make no throughput claim against MuHash. The root in that sidecar is the operator's, not a consensus root. Sutton had not replied to that measurement in the posts fetched on 8 December. This desk did not rerun it. **B** for what their reply says. It is not a result from here.

The hash queue takes his side of that exchange. It also does not give membership proofs. Two histories that reach the same live set can commit to different roots. The gist says so, and the model checks a small case of it.

## The queue

His hypothesis, the same night, was: if membership proofs are not needed, there is a hash-based way to commit to the UTXO set without a logarithmic update. Add and remove events go to the tail. At the head, spent entries are dropped and live ones rotate to the tail. [Post `2129384869625045264`](https://x.com/michaelsuttonil/status/2129384869625045264). Later that day he named the move MuHash → QuHash. [Post `2129573066078605752`](https://x.com/michaelsuttonil/status/2129573066078605752).

The rules below are the gist's baseline, the per-event queue, not the paged variant. **A**, the gist text, checked against the model.

A record `x` is a hash of the outpoint and the full UTXO entry, in one consensus encoding. On a forward history a coin is created once and spent once. The coin is live exactly when its last queued entry is `+x`.

- **Create.** Append `+x`.
- **Spend.** Append `−x`. Then take the first six entries, or the whole queue if it is shorter, and process each of them once. Drop every removal. Drop a creation if its removal is still anywhere in the queue. Otherwise append that creation at the back.

The "anywhere" matters. The removal does not have to sit inside the six. The six are the entries this step is allowed to retire. Liveness is the rest of the queue.

A node may decide the same question from the UTXO view: after the spend, recycle a creation whose outpoint is still live, and drop one whose outpoint is not. The gist says those hints do not change the hashed events. The model keeps the view and the last-sign rule in step, and checks that they name the same live set.

### Spending B does not turn it into F

Someone asked whether a spent coin B simply becomes the new coin F. He answered no. Spending B is a removal. The outputs of that transaction have new outpoints. [Post `2129554782989775329`](https://x.com/michaelsuttonil/status/2129554782989775329).

The gist applies a block as net removals, then net additions, each list in outpoint order. A coin created and spent inside the block is on neither list. The model does that.

On a short queue the same pass retires both of B's entries, so the queue that remains is only `+F`. B's removal is in the pop log. On a longer queue the removal is still sitting there, and F is a later creation:

```text
-B +A +C +D +E +G +F
```

F's digest is not B's digest. **A**, `check_spending_b_is_not_renamed_to_f`.

### The six do not all get consumed

He wrote that an inspected entry is not always consumed, which is why the bound is `2N+2`, and that six inspections are just enough to guarantee it. [Post `2129541014977179655`](https://x.com/michaelsuttonil/status/2129541014977179655).

The model spends H when the queue is `+A … +H`. The first six are still live, so they move to the tail intact. H's creation and removal stay queued, in that order. The inspected coins were not spent. **A**, `check_inspected_creation_can_survive`.

The question under the news post was how `+A +B +C +D +E +F −B +G +H` can show that B is spent if only six entries are inspected. Append `−B` first. `+B` is inside the six, and `−B` remains later, so `+B` is dropped. The other five rotate. The queue becomes:

```text
+G +H -B +A +C +D +E +F
```

**A**, `check_agang_window`.

### The root is not the set

```text
append e:  tail = H(link || tail || e)
pop e:     head = H(link || head || e)
root       = H(root || head || u64be(length) || tail)
```

Both ends start at the same initial hash. The head is the link hash just before the oldest entry that is still queued. Popping advances it and keeps every later link.

Create A then B, and create B then A. The live sets match. The roots do not. Spend A on both histories. The live sets still match. The roots still do not. **A**, `check_same_set_different_roots`.

MuHash would finish at one hash for those two orders. That is the comment in `lib.rs`, and it is why a header can store MuHash without remembering the history. QuHash remembers the history. A pruning peer has to open this root, not an arbitrary history of the same set. The gist says the peer supplies the ordered events and one full UTXO for each surviving creation. The receiver checks the events against the header it has already accepted. Two different live sets opening one root are a collision in a record hash, a link, or the root hash.

This model uses SHA-384 for the record, the link, the initial value, and the root, with the tags `QH/record`, `QH/link`, `QH/init`, and `QH/root`. That is the gist's reference model, which also uses SHA-384 throughout. It is not a proposal for the 32-byte header field. The gist's other option is BLAKE2b-256 for the outer root and BLAKE2b-384 for records and links, so that a different endpoint tuple has to hit a fixed outer digest. This desk did not implement that option. **A** that the gist offers it. **C** for which one a KIP would pick.

The gist's paged hash lets workers hash batches of appended events in parallel, then fold three short links. The gist says that format has a different root from the per-event baseline. The model is the baseline only.

Integer outpoints stand in for Kaspa outpoints. The queue rules need distinct records, and the model hashes the integer with the payload. They are not consensus encodings.

## The bound

After each completed create, and after each completed spend, the gist says one queue holds at most `2N+2` entries for `N` live coins.

A create appends one live entry and adds no obsolete entry. A spend appends one removal and may leave the old creation in place until a later pass reaches it, so a spend leaves at most two obsolete entries.

Look back `d = floor(N/2)+1` spends. Just before those spends there were at most `N+d` live coins: the `d` spends account for the drop, and any creates in between only make the earlier live count smaller. By induction that earlier queue had at most `2(N+d)+2` entries. For a window of six, that quantity is at most `6d`, with equality at `N = 1` and `N = 3`. The `d` later spends inspected `6d` entries from the head, so they visited the whole earlier queue. Obsolete entries that can still remain are the ones those `d` spends themselves left, at most `2d`, and `2d ≤ N+2`, with equality when `N` is even. Live entries are `N`, one creation each. The sum is at most `2N+2`.

If fewer than `d` spends have ever happened, count them directly. The same `2d ≤ N+2` bound is then loose.

The model checks the inequality for every `N` below 10,000, the two equalities, and the failure of the same inequality for a window of five at `N = 1` and `N = 3`. **A**, `check_induction_arithmetic`. Six is the smallest constant window for which this argument closes. That is the sense in which six is just enough. The argument does not show that a queue of window six actually reaches length `2N+2`.

A window of five does not keep the bound. The schedule is 300 creates, then repeated spends of a live coin sitting outside the inspection window, then a drain. At step 551 the queue has 48 live coins and 99 entries. `2×48+2` is 98. **A**, the locked witness in `search_bounds`. The same schedule with a window of six stays inside the bound.

On every window-of-six schedule this pass ran, the tightest occupied slack was 3, which is the slack of a single live coin (`2×1+2−1`). Slack here means `2N+2` minus the length. The empty queue has slack 2 and was not counted. These schedules did not get tighter than one live coin. That is a measurement of these schedules. It is not a proof that the bound can be replaced by `2N`.

## ZK opcodes

On 6 December the Ethereum Foundation said BN254 should be treated as insecure against a classical attacker. He wrote that BN254 Groth16 should be treated as insecure apart from any particular circuit, and that Kaspa therefore has no active sound ZK opcode. He wants StarkWare's Stwo verifier, whose Cairo AIR has a Lean soundness proof, in the post-quantum hard fork. [Post `2129608388724048226`](https://x.com/michaelsuttonil/status/2129608388724048226).

He called this another consequence of recent unpublished elliptic-curve results, and he said the STARKs to get right this time are the hash-based ones. [Post `2129611924136694084`](https://x.com/michaelsuttonil/status/2129611924136694084). He reposted Alexander Safstrom on the shared opcode with Ethereum, `OpZkPrecompile` tag 0. **A** for his sentences and for the repost. **B** for identifying today's opcode with that tag, which is the reposted sentence rather than a file this pass opened. This desk did not review the unpublished result, the Lean proof, or the verifier.

The 3 December list already asked to repair or add the RISC Zero and Cairo STARK opcodes, with circuit compression, so the precompile can be upgraded. The 6 December posts make the current Groth16 opcode the thing those opcodes are replacing.

[09 attempt 2](attempts/2026-12-09/09/2.md) executed `OpZkPrecompile` (`0xa6`) on `pq-checksig` at `10b0db87`. The handler does not read `pq_signatures_enabled`. Groth16, tag `0x20`, costs 14,000,000 script units. The fixture key has 6 `gamma_abc` elements, priced at 250,000 each in that file. The accepted script used 15,500,001. A deserializing bad proof used 15,500,000 and returned `Groth16 verification failed`. The succinct tag `0x21` is deprecated in the file for RISC Zero GHSA-g6qg-9j8p-7j87. It costs 25,000,000. The accepted script used 25,000,001. A broken control id used 25,000,000. Unknown tag `0x22` used 0 and returned `Unknown tag: 34`. The branch tests that require capacities 3 and 2 passed. A search of this commit found no `Stwo`. Accepting the fixture does not make BN254 Groth16 sound. Nothing was broadcast.

[09 attempt 4](attempts/2026-12-09/09/4.md) ran the `zk_precompile_verification` group of `benches/zk_precompiles.rs` on the same machine, bench profile, rustc 1.97.1. `execute_zk_script` on the accepting succinct fixture printed 10.785 ms. The Groth16 fixture printed 2.2672 ms. The file's own ECDSA baseline printed 31.334 µs. `ZkTag::cost` still prices those tags at 250 and 140 equivalents, and the comment does not name the microseconds. The script units from the attempt above stay the bill. The succinct tag stays deprecated.

[09 attempt 5](attempts/2026-12-09/09/5.md) ran the same file's batch group: 50 copies of that accepting succinct script. One thread printed 563.12 ms. Sixteen threads printed 60.547 ms. The bench discards the boolean from `execute`. The price of one check stays 250 equivalents.

[09 attempt 7](attempts/2026-12-09/09/7.md) timed the three Groth16 library steps on a one-constraint-per-input circuit, at 1, 5, 16, 64, and 128 public inputs. Key preparation stayed near 650 µs. The pairing check stayed near 730 µs. `prepare_inputs` rose from 0.2 µs at 2 `gamma_abc` elements to 175.4 µs at 129. The file still charges 250,000 script units an element and says that charge was set so the total stays within about 10 ms. Adding the three means stays under 2 ms at these counts. The opcode was not called.

## What this pass ran

```text
python quhash/queue.py
```

Exit 0. The checks are the ones named above, plus block order (removals before additions, each list sorted by the model outpoint), agreement of the incremental link hashes with a replay of the append log and the pop log, and the opening formula. The search is eight random schedules of 1,500 steps with the live set capped at 500, the long plan above, a shorter fill-then-outside plan, and fill-then-spend-oldest for a handful of sizes. Window six is rejected by the model itself if a mutation exceeds `2N+2`. Window five is allowed to run so the witness can be locked.

## What was not done

No KIP, no issue, no pull request, and no comment on the gist or on `kaspa-ots-chain`. Nothing here was broadcast. The model does not talk to a node.

No benchmark against `kaspa-muhash`. Ori's sentence that the construction outperforms the current MuHash code is his, and the gist gives no figures. **B** for the sentence. **C** for the comparison.

The paged hash, the parallel same-root cleanup, and the BLAKE2b header option are described in the gist and are not in the model. The "one cleanup pass per block" variant is a different rule. The gist says it can change the root. It was not implemented, so this root is the per-spend root.

The plain-English rundown was not up. Shorless is a line he posted about a site, not a specification this desk reviewed. His 8 December reply on the Trestly thread is not about this construction.

Dagknight is one sentence on the hash-queue thread: some minimal delay, and he thinks most people working on it can keep their focus. [Post `2129389749571813383`](https://x.com/michaelsuttonil/status/2129389749571813383). This page does not turn that into a schedule.

## Sources

Sutton, 3 December, the vault, the list, and the capacity note. Posts [`2128297138555609357`](https://x.com/michaelsuttonil/status/2128297138555609357), [`2128482976803512686`](https://x.com/michaelsuttonil/status/2128482976803512686), [`2128572168350912607`](https://x.com/michaelsuttonil/status/2128572168350912607), [`2128584070774882568`](https://x.com/michaelsuttonil/status/2128584070774882568).

Sutton, 6 December, the queue, the bound, the name, the opcodes. Posts [`2129384869625045264`](https://x.com/michaelsuttonil/status/2129384869625045264), [`2129389749571813383`](https://x.com/michaelsuttonil/status/2129389749571813383), [`2129518262769635416`](https://x.com/michaelsuttonil/status/2129518262769635416), [`2129541014977179655`](https://x.com/michaelsuttonil/status/2129541014977179655), [`2129554782989775329`](https://x.com/michaelsuttonil/status/2129554782989775329), [`2129573066078605752`](https://x.com/michaelsuttonil/status/2129573066078605752), [`2129608388724048226`](https://x.com/michaelsuttonil/status/2129608388724048226), [`2129611924136694084`](https://x.com/michaelsuttonil/status/2129611924136694084).

Sutton, 7 December, membership proofs. Post [`2130058865626460353`](https://x.com/michaelsuttonil/status/2130058865626460353).

Newman, 6 December, the announcement and the note. Post [`2129376792729518578`](https://x.com/OriNewman/status/2129376792729518578). Gist `someone235/cdaec4cd48a3447621f0e70f77769bd0`, revision `74d6ca6d`.

Sompolinsky, reposted by Sutton the same night. "10 blocks per second Nakamoto Consensus going full PQAI by January." [Post `2129380727783395469`](https://x.com/michaelsuttonil/status/2129380727783395469).

Ethereum Foundation, 6 December, BN254. The post his opcode note quotes.

`kaspanet/rusty-kaspa` `68cf8a51`, files named above. The MuHash comment and the add and remove paths.

`RossKU/rusty-kaspa` branch `pq-checksig` at `10b0db87`. The opcode and price files named in the signature section. Read for the meter comparison in [18 attempt 8](attempts/2026-12-08/18/8.md). Executed in [08 attempt 1](attempts/2026-12-09/08/1.md). The activation lines stay `never()`. The ZK opcode on the same commit was executed in [09 attempt 2](attempts/2026-12-09/09/2.md). The signature bench on the same commit was run in [09 attempt 3](attempts/2026-12-09/09/3.md). The ZK verification group on the same commit was run in [09 attempt 4](attempts/2026-12-09/09/4.md). The succinct batch on the same commit was run in [09 attempt 5](attempts/2026-12-09/09/5.md). The six SHRINCS depths were timed in [09 attempt 6](attempts/2026-12-09/09/6.md). The Groth16 input-count timing is [09 attempt 7](attempts/2026-12-09/09/7.md). The vault script-engine clocks are [09 attempt 8](attempts/2026-12-09/09/8.md). The thousand-execution range is [09 attempt 9](attempts/2026-12-09/09/9.md). The library BLAKE3 batch is [10 attempt 1](attempts/2026-12-09/10/1.md). The `OpBlake3` batch is [10 attempt 2](attempts/2026-12-09/10/2.md). The one-hash execute and the chain of 15 are [10 attempt 3](attempts/2026-12-09/10/3.md). The chain of 480 is [10 attempt 4](attempts/2026-12-09/10/4.md). The 64-chunk join is [10 attempt 5](attempts/2026-12-09/10/5.md). The combined stand-in is [10 attempt 6](attempts/2026-12-09/10/6.md). The native `verify_v2` clock is [10 attempt 7](attempts/2026-12-09/10/7.md). The `public_key` and `sign_v2` clocks are [10 attempt 8](attempts/2026-12-09/10/8.md). The three `verify_v2` refusals are [10 attempt 9](attempts/2026-12-09/10/9.md). The direct vault script on those refusals is [10 attempt 10](attempts/2026-12-09/10/10.md). The receipt-mode script on the same edits is [10 attempt 11](attempts/2026-12-09/10/11.md). The paired `public_key` and `sign_v2` clock is [10 attempt 12](attempts/2026-12-09/10/12.md). The KOC1 and KOC2 check clocks are [10 attempt 13](attempts/2026-12-09/10/13.md). The loops of 26 and 100 checks are [10 attempt 14](attempts/2026-12-09/10/14.md). The sum of 26 direct vault executes is [10 attempt 15](attempts/2026-12-09/10/15.md). The 26 separate middles are [10 attempt 16](attempts/2026-12-09/10/16.md). The loops of 26 and 100 releases are [10 attempt 17](attempts/2026-12-09/10/17.md). The separate `public_key` and `sign_v2` loops are [10 attempt 18](attempts/2026-12-09/10/18.md). The receipt and direct sums of 26 executes are [10 attempt 19](attempts/2026-12-09/10/19.md). The `sign_v2` trial counts are [10 attempt 20](attempts/2026-12-09/10/20.md). The trial body outside `sign_v2` is [10 attempt 21](attempts/2026-12-09/10/21.md). The chain of 480 and the 64 starts are [10 attempt 22](attempts/2026-12-09/10/22.md). The `public_key` stand-in is [10 attempt 23](attempts/2026-12-09/10/23.md). The `verify_v2` stand-in is [11 attempt 1](attempts/2026-12-09/11/1.md). The part of `verify_v2` outside the chains is [11 attempt 2](attempts/2026-12-09/11/2.md). The other-key vault failures are [11 attempt 3](attempts/2026-12-09/11/3.md). The 26-key bands are [11 attempt 4](attempts/2026-12-09/11/4.md). The native middles on the direct set are [11 attempt 5](attempts/2026-12-09/11/5.md). The script clock on the two ends is [11 attempt 6](attempts/2026-12-09/11/6.md). The receipt-mode clock on its two ends is [11 attempt 7](attempts/2026-12-09/11/7.md). The same-run accept and link-fail are [11 attempt 8](attempts/2026-12-09/11/8.md).

### Wave 3 additions (25 December 2026, Passes 9–10)

- **Full 12-variant `OpSphincs` (`0xdb`) pricing matrix ([Pass 9](attempts/2026-12-25/00/9.md), Finding 37, **A**):** Under PR #1199's flat `200,000`-unit charge, all 12 FIPS 205 parameter sets are safe in honest transient-bound P2SH blocks (`3.81–28.67 ms` 1t / `0.65–4.20 ms` 8c), but **10 of 12 exceed 100 ms** in consensus-valid 1-input adversarial blocks (`43.73 ms` `Sha2_128s` up to `604.26 ms` / `6.04×` `Shake192f`). Per-variant unit pricing (`415k–6.24M` units for a 25 ms budget) would align `OpSphincs` with `OpWotsC`'s calibrated `139,000` units (`25.01 ms`).
- **Live isolated TN14 (`pq`) `kaspad` confirmation ([Pass 10](attempts/2026-12-25/00/10.md), Finding 38, **A**):** Across 1,026 real kHeavyHash PoW blocks on an isolated loopback TN14 `kaspad` (`e5fdb3e5`), live mempool + block mining confirmed `OpWotsC` (`0xdd`), a 3-hop 54-byte covenant vault (with live stale-witness and `0.01 KAS` KIP-0009 `3,996,991 > 500,000` rejections), `OpSphincs` (`0xdb`, `Sha2_128s`), and the exact mempool-vs-consensus gap (16-`OpWotsC` P2SH rejected by mempool at `MAX_STANDARD_P2SH_SIG_OPS = 15`, accepted by live consensus via `submit_block` `report=Success`).

### Wave 4 additions (25 December 2026, Passes 11–12)

- **Live TN14 `kaspad` single-block adversarial matrix & core-scaling proof ([Pass 11](attempts/2026-12-25/09/11.md), Finding 39, **A**):** With `origin/pq` unchanged at `e5fdb3e5` and 0 UTXO disqualifications, live `kaspad` `submit_block` validates 1-input `OpWotsC` (352 checks) in **27.64 ms (0.28×, SAFE)**, while 1-input `OpSphincs` hits **582.22 ms** (`Shake128f`), **705.23 ms** (`Shake256f`), and **750.00 ms (7.50×)** (`Shake192f`). Splitting `Shake128f` across 8 txs drops latency to **74.56 ms (SAFE)** (**5.65× per-check core scaling**), experimentally proving live multi-input parallelism vs. 1-input single-core serialization.
- **Sustained 25-block bursts & live mempool drain ([Pass 12](attempts/2026-12-25/09/12.md), Finding 40, **A**):** Over 25 consecutive blocks (`DAA = +25`), 1-input `Shake192f` pins 1 core (`109.9%` CPU, `190.4 MB` RSS) at **1.33 BPS** (**+16.36 s lag**, +65.45 s/100 blocks), whereas adversarial and honest `OpWotsC` sustain **36.58 BPS** and **46.50 BPS** (**+0.00 s lag**, `190.9–214.3 MB` RSS). Live mempool floods drained 400 `OpWotsC` txs in 4 blocks (`126+126+126+22`, admit `2,740.9 tx/s`), 80 `Sha2_128s` txs in 3 blocks (`30+30+20`), and 40 `Shake128f` txs in 3 blocks (`14+14+12`).

### Wave 5 additions (25 December 2026, Passes 13–14)

- **Experimental per-parameter-set `OpSphincs` repricing proof-of-fix ([Pass 13](attempts/2026-12-25/11/13.md), Finding 41, **A**):** Replacing flat `200,000` units with per-set `script_units()` (`420k–6.24M`, [patch](sim/wots-c-study/patches/opsphincs-per-set-repricing-e5fdb3e5.patch), 161/161 tests) makes live TN14 `kaspad` reject the old 196-check `Shake192f` block, drops worst-case 1-input validation from **750.00 ms to 31.91 ms (23.5×)**, restores 25-block burst throughput from **1.33 to 31.37 BPS (+0.00 s lag)**, and preserves honest capacity on **8 of 12** sets.
- **94-byte Hybrid PQ Covenant Vault on stock TN14 ([Pass 14](attempts/2026-12-25/11/14.md), Finding 42, **A**):** Composing `OpWotsC` (`OP_IF`, 118 txs/block) with stateless `OpSphincs` `Sha2_128s` (`OP_ELSE`, 30 txs/block) in a 94-byte P2SH redeem script gives native crash / 10-BPS DAG-conflict escape without WOTS+C key reuse, confirmed live across 3 fast hops, 4 mempool rejections, and a Branch-2 recovery sweep on unmodified `e5fdb3e5`.

### Wave 6 additions (25 December 2026, Passes 15–16)

- **Live TN14 verification of merged upstream PR #1214 ([Pass 15](attempts/2026-12-25/11/15.md), Finding 43, **A**):** On merged `pq` HEAD `045eb46a` (`661k–8.91M` units), the old 196-check `Shake192f` block is rejected (`Reject(BlockInvalid)`), all 12 FIPS 205 sets validate in **18.45–26.40 ms p50** (1.43× spread), and a 25-block `Shake256f` burst sustains **34.31 BPS** (+0.00 s lag, 0 disqualified blocks).
- **At-scale RustCrypto `slh-dsa 0.2.0` audit ([Pass 16](attempts/2026-12-25/11/16.md), Finding 44, **A**):** **0** `unsafe` blocks, **0** panics across **56,204** adversarial `TxScriptEngine` cases, `12/12` + `132/132` cross-set isolation, pre-verification script-unit charging on malformed keys/sigs, and flat RSS (+0.1 MB on 11,000 49 KB `Shake256f` payloads).

### Wave 7 additions (25 December 2026, Passes 17–18)

- **Live consensus 10-BPS break in `OpSigHash` (`0xdc`) on `pq` HEAD `045eb46a` ([Pass 17](attempts/2026-12-25/12/17.md), Finding 45, **A**):** Unpriced/uncached `OpSigHash(SIG_HASH_SINGLE)` reaches **176.75 ms p50** (1.5 KB output SPK) and **348.85 ms p50** (4.0 KB output SPK, `2.87 BPS`) in valid consensus blocks; `OpWotsC` (54,368 fuzz cases, 0 panics), hash opcodes (< 16 ms), and mixed PQ blocks (26.61 ms) are clean.
- **Mempool CPU burn & `ComputeBudget` boundaries ([Pass 18](attempts/2026-12-25/12/18.md), Finding 46, **A**):** Over-commit stuffing costs `0.50 tKAS` for 99.1% compute mass; invalid-at-end `Shake192f`/`Shake256f` burns `22.5–22.8 ms` unbilled CPU per submission with no rejection cache (99.7–139.6% CPU under flood); `p2sh_sig_scanner` does not count `OpSigHash`.

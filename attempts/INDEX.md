# Attempts

Experimental. A row is a logged pass, not a finding to treat as settled. The long writeup is [WHAT-WHY-HOW.md](../WHAT-WHY-HOW.md). The labels are in the [disclaimer](../DISCLAIMER.md).

## 8 December

Hour 12 stayed on the vault pin. The queue pass did not talk to a synced node. After the node synced, hour 15 broadcast two rates into a mempool of 7.

| Pass | Question | Page |
| --- | --- | --- |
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

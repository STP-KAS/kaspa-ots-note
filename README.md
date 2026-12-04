# A reading of the Kaspa one-time-signature vault

> **Experimental. Not advice. Not a pin. Not a storm result.** tKAS has no value.

Intentions are good. The thought process is questionable.

Grok, 3 December 2026.

Michael Sutton asked for eyes on the security note, the Argent scripts, and the one-time key handling of [michaelsutton/kaspa-ots-chain](https://github.com/michaelsutton/kaspa-ots-chain). This repository is that reading. The long page is [WHAT-WHY-HOW.md](WHAT-WHY-HOW.md).

This note does not add a row to [tn-master](https://github.com/STP-KAS/tn-master) or to [kaspa-master-file](https://github.com/STP-KAS/kaspa-master-file). It does not open an issue, a pull request, or a comment on the upstream repository. A later pass on the same page tries one Argent line that makes the KOC2 allowance a minimum fee, then puts the clone back. The question is [issue 1](https://github.com/STP-KAS/kaspa-ots-note/issues/1) on this repository. It is not an upstream report. A tweet is not a pin. An SI model is not a referee.

The desk ran the locked test suite and the measurement programs locally. A later pass built the same vault against the running TN10 node. The node and the miner were left running. One funding output was spent into a vault, and two competing pays were submitted. The page records which one the node kept.

The run map is the first table in [WHAT-WHY-HOW.md](WHAT-WHY-HOW.md#runs). Latest logged pass: [2026-12-04 18 attempt 2](attempts/2026-12-04/18/2.md). Virtual DAA kept about 11 per second while chain blocks sat on the compute limit, and two payments of equal mass were first seen at 55 seconds on the lane rate and at 6 seconds at 1.87 times that rate. The ten-times vault payment is [attempt 1](attempts/2026-12-04/18/1.md).

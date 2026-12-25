# Raw logs, 25 December 2026 `OpWotsC` / `OpSphincs` study

Copied unchanged from the study's log directory. Synthetic loopback tests only: no seeds, private keys, mnemonics or wallet files. The two `kaspad` logs name the temporary data directories under `/workspace/ots-study/`, which were deleted after each run. The harness that produced them is [sim/wots-c-study/](../../../sim/wots-c-study/README.md).

| File | Pass |
| --- | --- |
| `all-passes-2026-12-25.txt` | Passes 1–4 |
| `pass2-bench-2026-12-25.txt` | Pass 2 |
| `wave2-passes-5-to-8-2026-12-25.txt` | Passes 5–8 |
| `pass5-500seed-reuse.csv` | Pass 5 |
| `pass6-20hop-vault.csv` | Pass 6 |
| `pass8-exact-2026-12-25.txt` | Pass 8 |
| `pass9-sphincs-matrix-2026-12-25.txt`, `pass9-sphincs-matrix.csv` | Pass 9 |
| `pass10-tn14-e2e-2026-12-25.txt`, `pass10-tn14-kaspad.log` | Pass 10 |
| `wave4-tn14-live-2026-12-25.txt` | Passes 11–12, full run |
| `pass11-tn14-adv-matrix-2026-12-25.txt`, `pass11-tn14-adv-matrix.csv` | Pass 11 |
| `pass12-tn14-burst-2026-12-25.txt`, `pass12-tn14-burst.csv`, `pass12-tn14-drain.csv` | Pass 12 |
| `pass11-12-tn14-kaspad.log` | Passes 11–12, `kaspad` log (0 disqualified blocks, 0 rejected transactions) |
| `pass13-reprice-live-2026-12-25.txt`, `pass13-reprice-live.csv`, `pass13-reprice-tradeoff.csv`, `pass13-tn14-patched-kaspad.log` | Pass 13 (0 disqualified blocks, 0 rejected txs) |
| `pass14-hybrid-vault-2026-12-25.txt`, `pass14-hybrid-vault.csv`, `pass14-tn14-stock-kaspad.log` | Pass 14 (0 disqualified blocks) |
| `pass15-pr1214-live-2026-12-25.txt`, `pass15-pr1214-12set-table.csv`, `pass15-pr1214-live.csv`, `pass15-tn14-pr1214-kaspad.log` | Pass 15 — merged PR #1214 (`045eb46a`) live 12-set matrix & 25-block `Shake256f` burst (0 disqualified blocks) |
| `pass16-slhdsa-audit-2026-12-25.txt`, `pass16-slhdsa-fuzz.csv` | Pass 16 — RustCrypto `slh-dsa 0.2.0` 56,204-case adversarial audit |
| `pass17-audit-2026-12-25.txt`, `pass17-wots-fuzz.csv`, `pass17-live-amp.csv`, `pass17-tn14-kaspad.log` | Pass 17 — `OpWotsC` 54,368-case fuzz + live `OpSigHash` 348.85 ms consensus DoS + hash/mixed matrix |
| `pass18-mempool-2026-12-25.txt`, `pass18-mempool-dos.csv`, `pass18-asymmetry.csv`, `pass18-tn14-kaspad.log` | Pass 18 — `ComputeBudget` griefing, invalid-sig mempool flood & mempool-vs-consensus matrix |
| `pass19-unpatched-2026-12-25.txt`, `pass19-unpatched.csv`, `pass19-unpatched-kaspad.log` | Pass 19 BEFORE — unpatched `045eb46a` 25-block `OpSigHash` burst (2.87 BPS, 347.39 ms p50, 0 disqualified) |
| `pass19-patched-2026-12-25.txt`, `pass19-patched.csv`, `pass19-patched-kaspad.log` | Pass 19 AFTER — patched `OpSigHash` cache+pricing single-block, 6-flag cycle & 25-block burst (100.62 BPS, 9.69 ms p50, 0 disqualified) |
| `pass20-sweep-2026-12-25.txt`, `pass20-cov-stack-sweep.csv`, `pass20-tn14-kaspad.log` | Pass 20 — final covenant & stack-memory CPU/RSS sweep on `045eb46a` (3.57–10.36 ms p50, 0 disqualified) |
| `pass21-quhash-fuzz-2026-12-25.txt`, `pass21-quhash-fuzz.csv` | Pass 21 — 111,500-case QuHash fuzz, 0 panics |
| `pass22-hashmap-audit-2026-12-25.txt`, `pass22-hashmap-audit.csv` | Pass 22 — `Hash384` hasher comparison |
| `pass23-quhash-live-2026-12-25.txt`, `pass23-quhash-live-stress.csv`, `pass23-nodeA-kaspad.log`, `pass23-nodeB-kaspad.log` | Pass 23 — live QuHash churn, sibling conflicts, combined PQ burst |
| `pass24-crash-recovery-2026-12-25.txt`, `pass24-nodeA-kaspad.log`, `pass24-nodeB-kaspad.log` | Pass 24 — clean restarts and `SIGKILL` recovery |
| `pass25-p2p-sync-2026-12-25.txt`, `pass25-nodeA-kaspad.log`, `pass25-nodeB-kaspad.log`, `pass25-nodeC-kaspad.log` | Pass 25 — pruning-point sync, normal and interrupted |
| `pass26-unpatched-2026-12-25.txt`, `pass26-unpatched-mempool-dos.csv`, `pass26-unpatched-asymmetry.csv`, `pass26-unpatched-kaspad.log` | Pass 26 BEFORE — unpatched `2833a3d` mempool |
| `pass26-patched-2026-12-25.txt`, `pass26-patched-mempool-dos.csv`, `pass26-patched-asymmetry.csv`, `pass26-patched-kaspad.log` | Pass 26 AFTER — negative-cache patch |

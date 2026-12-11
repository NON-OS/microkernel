# Lock runs, 27 October 2026

- **Run:** `make dev-image PROFILE=standard` (throwaway keys, never a release) with the ticket lock, the lock-free ASID directory and per-guest peer stripes, under QEMU (TCG). First-boot setup is driven by keys through QMP, then 3 minutes on the desktop. Set (i) is that tree; set (ii) adds MkGetPid. Lane bm is a set (ii) boot that installs `linux.monero` from the development mirror and runs `monero-wallet-cli --version` twice (status 0 each). Counts are `grep -c` over each serial log.
- **Result:**

| Lane | CPUs | IOMMU | Desktop at (ms) | `[LOCK]` | Unanswered |
|---|---|---|---|---|---|
| a1 (i) | 4 | intel | 170999 | 0 | 0 |
| a2 (i) | 4 | intel | 172185 | 0 | 0 |
| a3 (i) | 8 | none | 171991 | 0 | 0 |
| b1 (ii) | 4 | intel | 171181 | 0 | 0 |
| b2 (ii) | 4 | intel | 172051 | 0 | 0 |
| b3 (ii) | 8 | none | 171943 | 0 | 0 |
| bm (ii) with Monero | 4 | intel | | 0 | 0 |

- **Limits:** under TCG this says nothing about KVM or real-hardware timing.
- **Screenshot:** `bm-monero.png`.

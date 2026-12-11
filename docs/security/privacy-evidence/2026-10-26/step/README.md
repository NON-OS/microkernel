# Policy never waits on vfs: the step machine

- **Change:** the restore of Policy asks vfs one thing per pass, every vfs call it makes is bounded at 25 ms (`set_deadline_ms`), and kept fields answer `E_NOT_READY` until the restore is done.
- **Run:** the development twin of the standard profile, built with test keys (image sha256 `b190e329b814f91f…`), under QEMU (TCG, q35, `--tpm`). Counts are over each whole serial log.
- **Result:**

| Boot | `late policy` / `unanswered policy` | What else |
|---|---|---|
| Install (`iommu=intel`, `--install-target`) | 0 / 0 | installed, every sector read back (`install-09-installed.png`); no `ipc.call` line for any server |
| Kept A, a stick, setup in Install mode | 0 / 0 | Settings: timezone 0 to +3 (`keepA-23-timezone-3.png`); no `[VFS] refused`; Power Off through the wipe |
| Kept A2, the stick of boot A | 0 / 0 | setup skipped, keeping turned on by the restore, the clock three hours ahead of UTC (`keepA2-20-desktop.png`) |
| One CPU, plain (`--smp 1`, no lanes, 15 minutes) | 0 / 0 | one `ipc.call unanswered vfs_pool` (below) |
| Amnesic | 0 / 0 | setup, then ten minutes on the desktop |

- **Open:** the one-CPU boot printed `ipc.call unanswered vfs_pool err=-110` sixteen lines after vfs began serving, and the restore still finished (`[ZS] keeping turned on`). The calls of Policy to vfs wait at most 25 ms, so it is most likely the call of another capsule while vfs stages the store on one CPU; kernel lines name no process.

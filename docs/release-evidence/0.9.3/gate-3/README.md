# Gate boot, 25 October 2026

- **Run:** the 0.9.3 boot gate. `make dev-image` (qemu-dev, throwaway keys, path-only attestation), QEMU (TCG), 4 CPUs, 8 GiB, Intel IOMMU lane, a fresh data disk. `tools/nonos-drive` waits for "Capsules spawned", then 90 s, presses Enter through all 13 setup steps (empty name, the amnesic default), waits 120 s and takes a screendump.
- **Result:**
  - `[IOMMU] intel-vt-d present, enforcing=1, unconfined grants=0, identity devices=0` and `[VT-D] enumerated devices blocked until claimed`.
  - `[SMP] ap=1`, `ap=2` and `ap=3` online: 4 CPUs ran.
  - `[INIT] Capsules spawned` and 55 `[ZK-ATTEST] ok` lines.
  - No FATAL, panic, `[LOCK]`, capsule exit or "not started" line.
  - One `[DIAG] ipc.call unanswered wallpaper ... err=-110` as the desktop started; the wallpaper still drew.
- **Limits:** a development image admits capsules on their Merkle path, not the STARK proof; the release gate repeats this on the sealed image. Setup still read "NØNOS 0.9.2 BETA", since the version is set at the freeze. 1 CPU and the plain lane were not run here.
- **Screenshots:** `s00.png` (setup, step 1 of 13), `s12.png` (the review, step 13 of 13), `desktop.png` (menu bar and the dock with its 16 icons).

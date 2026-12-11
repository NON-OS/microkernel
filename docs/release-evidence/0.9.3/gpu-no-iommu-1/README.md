# Boot without an IOMMU, 25 October 2026

- **Run:** `make dev-image` (qemu-dev, throwaway keys), QEMU (TCG), 4 CPUs, 8 GiB, no IOMMU device, a fresh data disk. Driven over QMP: a screendump every 5 s through the splash, Enter through all 13 setup steps on their defaults, 105 s, then a screendump.
- **Result:**
  - `[IOMMU] posture=dma-unconfined reason=no-remapping-hardware-described`
  - `[SMP] answered=3 online=4`
  - `[DISPLAY] on driver.virtio_gpu0 1920x1080`, `[SPLASH] up 1920x1080`
  - The splash shows `device DMA not confined by hardware` in red under the attestation panel, and the band at the top right has a red bottom edge.
  - `[DIAG] ipc.call unanswered`: `wallpaper` once and `driver.virtio_net0` seven times.
- **Limits:** the canvas did not move from GOP to virtio-gpu in this boot, so the splash redraw on a move is covered by `boot_splash_proofs` (`follow_tests`) only.
- **Screenshots:** `splash.png`, `desktop.png` (menu bar and dock), `band.png` (the band enlarged: dim marks over a red edge).

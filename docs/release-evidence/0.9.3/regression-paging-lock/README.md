# Regression: page-table lock waits at boot

Two 4-CPU, iommu=intel boots of the same standard-dev image of main
a later change, setup to the desktop, both `--fresh`:

- run1: 44 `unanswered` (attest 17, virtio_gpu0 11, compositor 7, xhci0 3)
  and 12 `[LOCK] ... waiting ms=1000` lines.
- run2: 1 `unanswered` (vfs_pool) and 80 `[LOCK]` lines.

Every waiter is at paging/manager/api/address_space.rs:46 or
mapping/map_page.rs:35. Every holder is at address_space.rs:22 or
mapping_in_asid.rs:34. The gates, a later change and a later change had
0 `[LOCK]` lines and 0 `unanswered`. The kernel and driver commits in
between are a later change (wallpaper Debug) and a later change (MkGetPid for any valid
capsule).

`uhci/serial.log`: the uhci lane on the same image. driver.uhci0 starts and
stays up (a later change booted).

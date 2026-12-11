# Regression: page-table lock waits at boot

- **Run:** two 4-CPU boots with `iommu=intel` of the same standard-dev image, setup to the desktop, both `--fresh`.
- **Result:**
  - run 1: 44 `unanswered` lines (attest 17, virtio_gpu0 11, compositor 7, xhci0 3) and 12 `[LOCK] ... waiting ms=1000` lines;
  - run 2: 1 `unanswered` line (vfs_pool) and 80 `[LOCK]` lines.
  Every waiter is at `paging/manager/api/address_space.rs:46` or `mapping/map_page.rs:38`, and every holder at `address_space.rs:22` or `mapping_in_asid.rs:34`. The earlier gate boots had 0 `[LOCK]` and 0 `unanswered` lines; the kernel changes in between were a wallpaper Debug grant and MkGetPid for any valid capsule.
- **Fix:** [the paging-lock fix](../paging-lock/README.md).

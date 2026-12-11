# Large Linux installs on the heap fix

- **Run:** one TCG boot (4 CPUs, 8 GiB) of a development image with the heap fix, the installer fix for virtual needs and test recipes for KeePassXC and gnome-authenticator. Three installs one after another in the Terminal: swayimg, KeePassXC, gnome-authenticator, all from a mirror relay on the QEMU host.
- **Result:**

| Install | Packages verified | Wall time | Per package |
|---|---|---|---|
| swayimg | 23 (with the first index reads of the boot) | | |
| KeePassXC 2.7.8 (Qt 5, qt5-qtwayland) | 126 | 892 s | 7.1 s |
| gnome-authenticator 4.4.0 (GTK 4) | 155 | 1174 s | 7.6 s |

  304 packages were verified in one boot with no stall, no `[LOCK]`, `[OOM]` or panic line, and eight `[SMP] tlb shootdown slow` lines (one acknowledgement later than 50 ms, answered by NMI). The time per package is the emulated CPU cost of verifying and unpacking under TCG, not network time.
- **Not shown:** the windows of the two apps. A run held one store handle per pack and the store allowed an owner 128; that limit is fixed, and a later boot shows the windows.

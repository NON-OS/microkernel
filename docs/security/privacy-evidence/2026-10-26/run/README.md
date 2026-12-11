# The installers restart through capsule_power, holding no Admin

- **Run:** `tools/nonos-dev-image --profile standard` with throwaway keys (image sha256 `6e173989…c1cf`). QEMU, TCG, `-smp 4`, 6 GiB, `--tpm`, lanes `iommu=intel`, `usb-kbd` and `usb-tablet`. nonos-qemu runs QEMU with `-no-reboot`, so a guest reset ends QEMU with exit 0.
- **Result:**

| Run | What happened |
|---|---|
| A: stick and a blank NVMe, `--fresh --install-target` | Setup in Install mode (`A-03-mode-install.png`) and the erase confirmation (`A-23-erase.png`). app.install was spawned with caps 0x84009979, which has no Admin (1<<9). It wrote 184.3 MB and every sector read back (`A-24-installed.png`). Enter on the Done screen gave the leave phase of the wiped restart: `nvme: power-off: shut down`, then `[POWER] leave: driver.nvme0 done`, `driver.ahci0 done`, `driver.virtio_blk0 done` and `driver.usb_msc0 answered -19`. The guest reset and QEMU stopped with exit 0. |
| I: the installed NVMe alone, `--installed` | The installed disk booted with no stick: setup_wizard took the carried answers, `[ZS] keeping turned on`, then desktop_shell, and the desktop was on screen (`I-20-installed-boot.png`). |

- **Before the fix:** the same Enter did nothing, because the held list of `power.off` admitted the shell alone and the kernel refused the installer call. The list now holds the shell and both installers, and capsule_power tells them apart by the kernel-stamped sender (`off/who.rs`): an installer may restart, and its POFF frame and the shutdown operation are refused.
- Neither serial log has a FATAL, PANIC, #PF, #GP or `panicked` line.
- **Not shown:** `tool.install --reboot`, which the Terminal cannot run, since no tool entry names it.

# The wiped power-off, walked on standard-dev

- **Run:** the development twin of the standard profile (image sha256 `b1a79ab1d4ea940f1203f9ed4bded6c9bc1cae6aef1a4741c2f73cf1d0e3cd4e`), QEMU 11.1.1 with OVMF, `--tpm --fresh --headless --mem 6G --lane iommu=intel --lane usb-kbd --lane usb-tablet`. First-boot setup driven by keys over QMP: Amnesic, no network, the name "nonos", to the review screen and the desktop (`13-review.png`, `20-desktop.png`). The serial log shows `[SPAWN] name=power … caps=0x…218` and `[POWER] capsule spawned`.
- **The shell Power Off, shown:**
  1. Desktop menu, then Power Off (`41-desktop-menu.png`).
  2. The confirmation "Power off and wipe memory?" appears with the keyboard on Cancel (`42-confirm.png`).
  3. Tab moves to Power Off (`43-focus-power-off.png`) and Enter is pressed.
  4. The serial log shows the leave phase of terminate: `[POWER] leave: driver.ahci0 done`, `driver.virtio_blk0 done`, `driver.usb_msc0 answered -19` (no device).
  5. QEMU exits by itself 3 s after Enter, with exit 0.

  That is `power.off` answered by capsule_power, then AdminShutdown, then the zero-state terminate, which leaves, wipes and powers off. The wipe prints nothing to serial: its line goes to the kernel log, which the wipe clears.
- **The power button, not shown here:** QMP `system_powerdown` was sent three times and the shell never showed its confirmation (`32-press-25s.png`, the desktop 25 s after a press). The kernel polls PM1a_STS for a latched press; under QEMU the status bit latches only once PWRBTN_EN is set, which this image left clear. [The next run](../../p05-2/README.md) arms the button and shows it working.

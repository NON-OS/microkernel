# The power button works

- **Run:** the standard development image with the power-button arming fix, throwaway keys, on the same machine and setup keys as [the walk](../merge/walk/README.md).
- **Result:**
  1. During boot the button armed once interrupt routing was up: `[ACPI] power button: SCI line masked, PM1_EN=0x0000000000000100`, then `[NONOS] device interrupt routing ready`.
  2. A first QMP `system_powerdown` brought the shell dialog "Power off and wipe memory?" with the keyboard on Cancel (`22-press1.png`).
  3. A second press while the dialog was open changed nothing: one dialog, and the machine still up 10 s later (`23-press2.png`). There was no power-off without confirmation.
  4. Tab moved to Power Off (`24-focus.png`) and Enter was pressed; the leave phase followed (`[POWER] leave: driver.ahci0 done`, `driver.virtio_blk0 done`, `driver.usb_msc0 answered -19`).
  5. QEMU exited by itself one second later with exit 0.
- **A note on the earlier walk:** the monitor write that "did not stay set" there was a 32-bit HMP access; the PM1 regions of QEMU take only 1- or 2-byte accesses and drop the rest. A 16-bit `o /h 0x602 0x0100` does stick, and the kernel now sets PM1_EN to 0x0100 itself.
- **Screenshots:** `20-desktop.png`, `22-press1.png`, `23-press2.png`, `24-focus.png`.

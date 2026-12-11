# The zero-state check

- **Run:** the development twin of the standard profile (`tools/nonos-dev-image --profile standard`, throwaway keys, image sha256 `2e8370587dd7a573…`), booted as a live stick under QEMU (TCG, 4 GiB) with `--tpm --stick --lane hold-at-off --lane iommu=intel --lane usb-kbd --lane usb-tablet`, driven by `tools/nonos-zero-state-check` with the steps in `tools/nonos_zero_state/steps/`.
- **Steps:**
  1. Make a secret no image holds.
  2. Walk first-boot setup by keys with the secret as the user name and the computer name: US layout, UTC, Amnesic, no network. The desktop comes up (`20-desktop.png`).
  3. Dump guest RAM: the secret is there 8 times. This is the control; a wipe can only be judged against a secret the machine held.
  4. Press the Power key, confirm "Power off and wipe memory?" (`30-confirm.png`); the serial log shows `[POWER] leave:`, the path to terminate.
  5. With QEMU holding the machine at power-off (`-action shutdown=pause`), dump RAM again and search it as bytes, UTF-16 and UTF-32.
  6. Compare the boot disk with the image sector by sector and search it for the secret.
  7. Boot that disk again and wait for setup (`40-setup-again.png`).
- **Result:**

| Check | Result |
|---|---|
| The secret in RAM before Power Off | 8 copies (at least one required) |
| Power Off went through terminate | yes, `[POWER] leave:` on serial |
| The secret in RAM after the wipe | 0 copies |
| Disk sectors the boot changed | none |
| The secret on the disk | 0 copies |
| The secret known to the second boot | no; setup ran again from step one |

- **Earlier builds:** before the teardown wipe walked each live address space, the same check found copies left in the static record of a capsule and in the vfs copy of the setup answers. The wipe now scrubs every present leaf frame of each live address space except device windows.
- **Limits:** a power cut, or holding the button down, runs no wipe. The parts of memory that [privacy-guarantees.md](../../../privacy-guarantees.md) lists as outside the wipe were not searched for anything but this secret. One run under TCG on one virtual machine; real hardware is not covered.

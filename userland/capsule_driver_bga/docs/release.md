# capsule_driver_bga: release

This page covers the release target, the release evidence, the release
checklist, the real hardware bring-up checklist, explicit non-goals today,
and verification.

## Release target

Brokered BGA display driver on the display wire, spawned after virtio-gpu
wherever the adapter is present, in place of the GOP blit of the kernel.

## Release evidence

Host proofs (`bga_proofs`); a QEMU `-vga std` OVMF boot showing the
desktop through `driver.bga0`.

## Release checklist

- the release keys and certificate (owner only), and the driver added to
  the features of the desktop image.
- The held-table entry, kernel mirror, spawn and `DisplayBga`
  dispatch (`src/hardware/inventory`): in place. A capsule loaded at runtime
  may claim only names it already holds (`src/services/registry/reserved.rs`),
  so none can take `compositor`, and with it the primaries: proved on the
  the files of kernel in `bga_proofs` (`syscall/microkernel/ipc/claim_tests`).
- A QEMU stdvga boot showing the desktop through `driver.bga0`.

## Real hardware bring-up checklist

Bochs and QEMU only; there is no such silicon. What only a boot can
confirm; the host proofs cover the parsers, the bring-up sequence against a
model, and the bounded retry. Under QEMU `-vga std`:

- On a machine without the device: the broker log shows no claim for it and
  the capsule exits at once with `EXIT_ABSENT` (2); the capsule
  `no controller present, not started` line needs the Debug capability, so
  without it the kernel prints `[EXIT] <service> status 2: no device
  present, not started` for it (`src/process/exit/end_note.rs`).
- With the device present but failing (disabled in firmware, or a forced
  setup error): at most seven claim and release rounds in the broker log
  over about six seconds, then one `device present, bring-up failed` line
  naming the last cause (with the Debug capability), and exit
  `EXIT_GAVE_UP` (6), which the kernel names as `[EXIT] <service> status 6:
  device present, bring-up failed and was given up`. The capsule holds no
  core while it waits.
- The mode of the firmware (those of OVMF) is kept, with no flicker at the switch, and
  the compositor moves from GOP to `driver.bga0` and the desktop keeps
  drawing.
- With DISPI left off, the preferred mode of the EDID (QEMU default 1280x800;
  unverified) is set.
- A MODE_SET to each EDID mode changes the picture in one step, with no
  black frame.
- Between requests the capsule is asleep: no CPU time accrues to it.

## Explicit non-goals today

No hardware cursor, no display hints (Decision 15), no second output, no
VirtualBox (80ee:beef) or Bochs I/O-port-only adapter, and no use of the
adapter outside QEMU and Bochs.

## Verification

Static gate: `nonos-ci/run-static-checks.sh`.
Proofs: `(cd userland/bga_proofs && cargo test --release)`.
Handbook: [drivers](../../../docs/drivers/README.md).

# capsule_driver_vmware_svga: surface, wire, operation and release

What the capsule implements today, its wire format, state ownership,
operating rules, release target and evidence, checklists and verification.

## Current implemented surface

- One screen, 32 bits per pixel, the firmware resolution or 1024x768,
  and any mode VRAM holds on MODE_SET.
- Software copy into VRAM; SVGA_CMD_UPDATE written a word at a time with
  NEXT_CMD moved after each, which every SVGA II host reads.

## Wire format

`NVGP` header (magic 0x4E564750, version 1, 20 bytes), payload length exactly
matching the message, then a status word and the body of the op.

## State ownership

The capsule owns the FIFO, the framebuffer mapping and the surface. The
compositor owns what is drawn.

## Operating rules

- Never hand device memory to another process.
- Put the mode of the firmware back on any failed attempt.

## Release target

The desktop at the resolution the firmware chose, in VMware, VirtualBox
(VMSVGA and VBoxSVGA) and QEMU (`vmware-svga`).

## Release evidence

`vmware_svga_proofs` runs the whole bring-up against a model of the adapter
registers and FIFO with the broker on host memory: the FIFO layout, the mode
choice, the pitch, every refusal and what it gives back, CAPS and MODES,
MODE_SET against VRAM and the pitch, STATE after a guest reset, flushes at
the pitch of the device across thousands of commands and the wrap of the ring, a host
that stops reading and a ring whose indices leave it, all through the
shared wire server.

## Release checklist

- Signed manifest and kernel mirror present (`driver_vmware_svga` keys).
- `vmware_svga_proofs` passes.
- QEMU `-vga none -device vmware-svga`, VMware, and VirtualBox with VMSVGA
  or VBoxSVGA show the desktop and redraw as it changes.

## Verification

- Build: `make -B nonos-mk-driver-vmware-svga`
- Proofs: `cd userland/vmware_svga_proofs && cargo test --release`
- Static gate: `bash nonos-ci/run-static-checks.sh`

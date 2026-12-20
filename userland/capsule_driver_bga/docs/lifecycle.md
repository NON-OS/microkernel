# capsule_driver_bga: lifecycle and operation

This page covers the runtime lifecycle, the failure model, the current
implemented surface, state ownership, and operating rules.

## Runtime lifecycle

Spawned once, on `DisplayBga`; it serves until stopped. It sleeps in
`mk_ipc_recv_from` between requests and holds no core. A refused service
registration gives the adapter back, the DISPI state of the firmware written back,
and exits 1.

## Failure model

Each attempt fails by name: a broker claim or map refused, a register
mapping that ends inside the DISPI block, a DISPI ID outside 0xB0C0 to
0xB0C5, a start-up mode past VIDEO_MEMORY_64K (a report of 0 is no video
memory) or past the BAR0 mapping, a mode that does not read back as set (its
line layout included). The DISPI state firmware left is read before any
write and, where it changed, written back at every drop before the mappings
and the claim are given up; the share of each primary is released before its
memory is unmapped (`nonos_gfx_pool`). A capsule killed outright runs no
drop: a kept OVMF mode stays on the adapter, as no DISPI register was
written; a mode set stays set. A MODE_SET the adapter does not take is read
back, refused with EINVAL and the previous mode put back.

None of this gives the GOP of the kernel blit back. Where BAR0 holds the boot
framebuffer, as under OVMF on stdvga, the claim, the first step of each attempt,
stops the console of the kernel for the rest of the boot, and
MkSurfacePresent answers EBUSY from then on. A driver that fails a later
step, gives up or is killed leaves what video memory last held on screen
and the compositor nothing else to draw it with.

With no BGA adapter in the device list the capsule logs one line and exits
`EXIT_ABSENT` (2) before claiming anything. An adapter that is present but
fails setup is retried on the shared bounded schedule
(`nonos_libc::bring_up`: seven tries, sleeping between them, each failed try
having released its claim); running out exits `EXIT_GAVE_UP` (6).

## Current implemented surface

Discovery, claim and maps; the EDID read at BAR2+0 (`edid/`); the DISPI ID
check, video memory, mode set, read-back and firmware write-back (`dispi/`);
the start-up mode (firmware when it is 32 bits, linear, unpanned, its
lines no narrower than it, and fits both video memory and the mapping,
else the EDID preferred, else 1024x768: `setup/mode.rs`); the wire
device half (`display/`) and kernel half (`nonos_gfx_pool`), served by
`serve.rs`. Video memory is zeroed whole before any mode is touched.
A mode set first sets the VGA attribute controller palette
address source, so the adapter shows a picture (`dispi/unblank.rs`), then
writes the mode with the adapter disabled and the bank back at 0, and the
line layout after ENABLE; where BAR2 holds the byte-order register it is
set little endian at bring-up and not written back at drop
(`dispi/endian.rs`).

## State ownership

Each primary is anonymous memory of that of this capsule, registered as an
ARGB8888 surface and shared with the compositor alone, writable: the share
names its receiver (K20, `nonos_gfx_pool`). FLUSH copies its rectangles
into video memory and fences the copy before the answer. Video memory itself is never shared: as a
surface, the registry of the kernel would free its pages to the allocator when
this capsule dies, and map them cacheable in the compositor beside this
capsule write-combining mapping. The capsule owns the claim and both MMIO
grants.

## Operating rules

No MMIO outside broker grants; every rectangle off the wire is checked
against the mode before a pixel moves.

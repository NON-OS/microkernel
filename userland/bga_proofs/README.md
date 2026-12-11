# bga_proofs

Host proofs for the Bochs Graphics Adapter capsule (`capsule_driver_bga`).
The crate includes the shipping driver source with `#[path]` and runs it
against a register window and video memory in memory (`nonos_devmodel`),
with `libc_shim` standing in for the broker and the kernel, without a boot
and without an adapter. The receive policy of the shim is the `bringup` files of the libc. The shim records the DISPI block at every give-back and
poisons the register mapping from its unmap to the release (`seal`), so a
register written after its mapping is given back is seen. The proofs'
`regs` is the shipping file with each register write handed to the test
adapter model as it is made (`hook`), so a model that answers a write, as an
adapter clamping a mode does, needs no thread and no race.

## What it proves

84 `#[test]` functions.

- **DISPI:** the settled registers of the mode set, never GETCAPS (`mode_tests`,
  `mode_screen_tests`), and its order through the shipping register window,
  which the hook witnesses of the shim write by write: the screen unblanked
  through the VGA attribute port first, the adapter disabled while the mode
  and bank are written, ENABLE last but for the line layout, every access at
  QEMU offset (`dispi/window_tests`); the register offsets
  (`offset_tests`), the mode read back, panned modes and other depths
  refused, a wider line layout kept at its stride (`current_tests`), the
  the mode of the firmware kept with its other ENABLE bits and its bank and every mode
  the driver cannot draw as it is, narrower lines among them, not kept
  (`dispi/choose_tests`, `bring_up/firmware_tests`), the screen shown by a
  mode set (`unblank_tests`), the byte order set only where its register is
  mapped (`endian_tests`, `dispi/read_tests`, which also holds the DISPI ID
  and video memory reads), the DISPI ID accepted only from 0xB0C0 to 0xB0C5
  and a mode the adapter does not hold not read back as set
  (`bring_up/check_tests`).
- **EDID and the start-up mode:** the EDID read and what bga takes from it
  (`edid_read_tests`, `panel_tests`), the start-up mode (`start_tests`), both
  modes held to video memory and to the BAR0 mapping to the byte
  (`dispi/room_tests`), a restarted driver killed the frame of the self wiped before
  any mode is set (`fresh_tests`).
- **One bring-up attempt end to end (`bring_up/`):** Memory Space on and Bus
  Master off, the byte order set where the adapter has the register, a
  function with no DISPI ID refused before a mode is written, a short
  framebuffer or register mapping refused with nothing written past it, a
  mode an adapter model clamps refused by name with nothing drawn, a mode
  past VIDEO_MEMORY_64K refused by name before a register is written, the
  the mode of the firmware kept when drawable with video memory wiped under it
  (`kept_tests`, `firmware_tests`), its whole DISPI state written back
  before the first unmap, at drop and on a failed attempt (`restore_tests`,
  `not_taken_tests`), never over a state unchanged and in QEMU order
  (`write_back_tests`), and the handles giving back both mappings and then
  the claim, under the id a DGON names.
- **The primaries:** the shipping pool (`nonos_gfx_pool`, mounted by path)
  releases the share of a primary before it unmaps its memory
  (`primaries/release_tests`).
- **The display wire:** CAPS, MODES, STATE (the mode lost and set again),
  MODE_SET and FLUSH (`wire_tests`, `wire_state_tests`, `wire_lost_tests`,
  `wire_flush_tests`), a flush of another primary or past the mode refused
  with no pixel moved (`resource_tests`), a silent owner blank
  (`silence_tests`), the DGON turn (`turn_tests`), the shared wire sweep
  (`wire_sweep/`), bga and virtio-gpu serving the one wire through the same
  crates (`same_wire_tests`), its place in the display list of the kernel, after
  virtio-gpu, under the handles both Capsule.mk files declare
  (`list_tests`), the service it announces the one Capsule.mk declares and
  the compositor looks up (`service_tests`), and the failure reasons
  (`reason_tests`).

## Run

```sh
cd userland/bga_proofs && cargo test --release
```

See [drivers](../../docs/drivers/README.md) and
[proofs](../../docs/overview/proving-the-kernel.md).

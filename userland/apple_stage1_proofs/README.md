# apple_stage1_proofs

Unit tests for the pure parts of `nonos-apple-stage1`, the NONOS first stage
for Apple silicon, mounted by `#[path]`:

- `boot_args.rs`: the boot arguments iBoot passes in x0, laid out as XNU
  are: the virtual address of the device tree carried to its physical one, each
  known revision command line length, and refusal of a short buffer, an
  unknown revision and a tree or a top of loaded data not inside the RAM the arguments
  describe, or whose address does not translate.

- `relocate.rs`: the checks of the stage before it writes its own relocations: a
  load address off a 16 KiB boundary, a relocation of another type, and a
  place outside the image or off an eight-byte boundary are each refused
  before anything is written.

- `fbcon.rs`: the framebuffer console, drawing into a buffer here: a glyph
  lands on exactly its pixels at twice the size of the font in the panel white
  (30-bit or 8-bit), text wraps and stops at the last row, numbers draw as
  their digits, a framebuffer too small for its sizes or of another depth is
  refused, and the bytes it reports drawn cover every pixel touched and end
  inside the framebuffer.

- `adt_usb.rs`: the two USB-C ports of the M5, taken only with each known window
  at its address and of its length, and every list of whole entries.
- `adt_usb_dart.rs`: both instances of the DART of a port, given only where they
  are known to be and for the stream known.

- `mmu.rs`: the identity map for the RAM of an M5, 24 GiB from 1 TiB: every
  gigabyte mapped to itself, RAM Normal, inner shareable and executable,
  the rest Device with PXN and UXN; level 0 reaching only the slots RAM
  needs, and nothing left of a larger map built before; RAM off a gigabyte
  or past the tables refused; and TCR_EL2 in both layouts HCR_EL2.E2H
  selects, the address size capped at 48 bits.

- `stage/split_plan.rs`: the blocks of the map cut finer at the Apple range
  bounds, and the bounds still inside a block counted.

- `normal_ram.rs`: the RAM mapped Normal, to the last whole gigabyte, and
  the arena and the kernel kept inside it.

- `heap.rs`: the arena the kernel checks of the stage allocate from, over a
  buffer here: blocks aligned as asked up to a page, inside the arena,
  clear of every other live block and left alone while held, across forty
  seeds of three thousand random requests and frees each; freed blocks
  merged, so the arena comes back as one block in any order of frees; a
  request no free block holds refused; and the arena placed on the page from
  iBoot top_of_kernel_data, past whatever it would overlap, or refused
  when RAM ends first.

- `kernel_check.rs` and `carry.rs`, with the loader `image_format` and
  `signature_message` mounted beside them: images laid out as sign-kernel
  lays them out, signed here with throwaway keys. A well signed image is
  admitted with its hash, rollback index and proof. Every 97th byte of the
  kernel, and the rollback index, are covered by both signatures; a changed
  Ed25519 or ML-DSA-65 signature is told apart from the other; a changed
  signer id or bundle magic, another key pair, and a bundle claiming the
  trusted ids over the signatures of another are refused; so is each footer field
  set to what the loader refuses, a kernel that is not ELF and a proof
  without its magic. The header of the carried kernel is held to what iBoot
  loaded, without wrapping, and a near-miss of its magic is no header. The
  self-attestation proof is checked under QEMU, not here
  (`scripts/check_apple_stage1.py`).

- `adt.rs`: reading the Apple device tree iBoot hands its boot object. Trees
  are written by the tests with an M5 (t8142) shape and values: lookups by
  path, u32 and u64 properties, whole-string `compatible` matching, and `reg`
  carried through `/arm-io` `ranges` to the physical addresses the M5 tree
  implies, the AIC at 0x3_8100_0000 and the power manager at 0x3_8070_0000.
  A range that leaves its window, or lies in none, is refused, never passed
  through. The placeholder bit of a length is masked. Every truncation of a valid
  tree is refused, as are nesting past the limit and counts past the blob,
  and twenty thousand corrupted trees are read without a panic.

- `fdt_write.rs`: writing the flattened device tree the stage hands the
  kernel, judged by the parser of the kernel (`src/arch/fdt`, mounted at the
  path it expects): a tree with the RAM of an M5 from 1 TiB and its AIC3 is
  accepted whole, and the finders of the kernel read back the memory range and
  the AIC, revision, core and event windows, as written. Each property name
  is stored once. Every buffer too small for the tree, and a names buffer too
  small for its names, is refused without a panic, as are a node left open,
  an end with none open and a name holding a NUL.

- `machine.rs`: the machine the stage reads from the tree: RAM, the AIC
  revision, core window and event register (inside the window, at
  `aic-iack-offset` from AIC2 on), the first window of the power manager, the UART,
  and the MPIDR of each core, implementation registers and whether it is the one
  booting. A tree lacking RAM, a known AIC, an event register inside its
  window, the SoC name, or exactly one running core is refused by what it
  lacks, as is one with more cores than the stage keeps. An M5 boots on its
  first P-core, MPIDR 0x100, which the test trees follow.

- `kernel_tree.rs`: the tree the stage hands the kernel, written from what
  `machine.rs` read and read back by the finders of the kernel: RAM from
  1 TiB, the AIC3 with its core and event windows (AIC1 with one), every
  the MPIDR of the core on its own spin-table slot, the tick on line 18 (EL1
  physical timer, FIQ 2), the stage pages reserved and not mapped, and the
  console named in `/chosen` when there is a UART.

- `adt_power.rs` and `adt_power_table.rs`: the power domains behind a device,
  from a `devices` table in each form m1n1 reads, a register outside its window
  and a second die refused, and the tree written read back by the kernel.

- `start.rs`: the writes that start a core, worked out before any is made:
  RVBAR at the implementation registers of the core, left alone when iBoot locked
  it to the entry already, then its system bit and the start of its cluster bit at
  the first window of the power manager plus the SoC offset (0x34000 on an M5).
  A RVBAR locked elsewhere, a misaligned entry, an unknown SoC and a second
  die are refused. A six-core cluster fifth and sixth cores share their
  system bit with the first two of the next cluster, as m1n1 writes it on the M4
  and M5; the test says so rather than hide it.

- `core_state.rs`: a core heard only once it said all of itself.
- the firmware modules of `tools/nonos-install-mac` (`src/firmware`): lists and
  images made here are read whole or refused, and the blocks written from them
  are read back by `carry.rs`, `carry_evidence.rs` and `carry_firmware.rs`, then
  by the manifest, header and `pad_firmware.rs` of the kernel.

`a_real_tree_when_one_is_given`, `a_real_machine_when_one_is_given`,
`a_real_machine_tree_when_one_is_given` and
`every_core_of_a_real_machine_has_a_plan` run against a real tree when
`NONOS_APPLE_ADT` names a file holding one, either the blob iBoot hands over
or one rebuilt from `ioreg -p IODeviceTree -l`. They are skipped otherwise.

None of this has run on an Apple machine. Run with `RUST_TEST_THREADS=1 cargo
test --release --config profile.release.overflow-checks=true` here, as the flake does.

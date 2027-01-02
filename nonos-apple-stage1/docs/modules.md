# nonos-apple-stage1: what it does so far

Each module of the stage and what it does, from the entry iBoot makes to the kernel it enters; part of [nonos-apple-stage1](../README.md).

What it does so far, on the booting core:

- [`src/main.rs`](../src/main.rs): the entry, the secondary cores' reset path and parking
  loop, and the stage relocation of itself ([`src/relocate.rs`](../src/relocate.rs)).
- [`src/boot_args.rs`](../src/boot_args.rs): the boot arguments iBoot passes in x0, and where the
  Apple device tree is.
- [`src/adt.rs`](../src/adt.rs): a bounds-checked reader for the Apple device tree.
- [`src/machine.rs`](../src/machine.rs): the machine read from it: RAM, the AIC, every core and
  its start registers, the power manager and the UART.
- [`src/start.rs`](../src/start.rs): the register writes that start each core.
- [`src/fdt_write.rs`](../src/fdt_write.rs): a writer for the flattened device tree, into fixed
  buffers, whose output the parser of the kernel is made to read.
- [`src/kernel_tree.rs`](../src/kernel_tree.rs): the tree handed to the kernel, every core on a spin
  table and the pages of the stage reserved.
- [`src/fbcon.rs`](../src/fbcon.rs): a console on the framebuffer iBoot passes, drawing the
  the boot of the kernel font at twice its size, so a stop is said on the screen as
  well as left in STAGE1_STATUS.
- [`src/mmu.rs`](../src/mmu.rs) and [`src/cpu.rs`](../src/cpu.rs): once every other core is parked, an
  identity map at EL2 with RAM Normal write-back and everything else Device
  and never executed, in whichever TCR_EL2 layout HCR_EL2.E2H selects;
  turned on after invalidating every range read from then on, and off again
  after cleaning everything written, before anything that runs with the MMU
  off reads it.
- [`src/heap.rs`](../src/heap.rs) and [`src/allocator.rs`](../src/allocator.rs): the global allocator, first fit
  over a 64 MiB arena placed, with the map on, on the 16 KiB page from
  the top_of_kernel_data of iBoot, as m1n1 places its heap, and past the stage,
  its arguments, the Apple tree and the framebuffer.
- [`src/carry.rs`](../src/carry.rs): the kernel the stage carries, its signed image as the
  loader reads it from the ESP, appended to the raw stage past its `.bss`
  (at `__image_end`) behind a header of `NONOSKRN` and its length, and
  bounded by the top_of_kernel_data of iBoot.
- [`src/carry_evidence.rs`](../src/carry_evidence.rs), [`src/carry_firmware.rs`](../src/carry_firmware.rs): the blocks after the
  kernel, bounded the same way: the trailer and record of the stage, then
  the trackpad firmware (docs/apple/firmware.md), each handed to the kernel
  as a module. Firmware that does not hold is not there, and stops nothing.
- [`src/kernel_check.rs`](../src/kernel_check.rs), with the loader `image_format`,
  `signature_message` and `self_attest` mounted as they are: the footer and
  its regions read as the loader reads them, BLAKE3 and the Ed25519 +
  ML-DSA-65 pair alone, both signers the ones the stage trusts, both
  signatures over the kernel hash and rollback index (Ed25519 checked
  strictly), then the self-attestation proof against the enrolled root.
  The checks run with the map on, before it goes off.
- [`src/kernel_load.rs`](../src/kernel_load.rs), with the loader `image_rules` and `image_header`
  mounted as they are: where the admitted kernel goes. Only a
  self-relocating AArch64 ET_DYN linked low, with an arm64 Image header at
  its entry, is placed, as the loader places it: in a 2 MiB block at its
  link offset, across the larger of its segments' span and what its header
  claims. The segment rules of the loader are repeated (p_memsz at least
  p_filesz, file bytes inside the image, never writable and executable,
  at most 32 loads, at most 512 MiB); the stage adds that segments may not
  overlap and the entry must lie in the file bytes of a segment. The block is
  the first from top_of_kernel_data that touches nothing the stage still
  uses: itself and what it carries, its arguments, the Apple tree, the
  framebuffer and the arena.
- [`src/handoff_write.rs`](../src/handoff_write.rs), with the handoff types of the kernel mounted
  ([`src/handoff`](../src/handoff), `src/memory`): the loader handoff the kernel takes from
  x1. It carries the entry, the BLAKE3 digest of the kernel and that its
  signatures held, the panel when its depth is 32 (BGRX, with the rows the
  the console of the stage drew), and a seed for the entropy of the kernel: the M5 has
  no RNDR, so it is `/chosen` `random-seed`, which iBoot leaves for XNU,
  run through the key derivation of BLAKE3, flagged as those of the firmware, and
  wiped from the Apple tree. With no seed, or one under 32 bytes, the stage
  stops at 0x5A rather than enter a kernel that cannot start.
- [`src/ram_map.rs`](../src/ram_map.rs): the memory map of the handoff, in EFI terms, from which the
  kernel alone takes free RAM: Conventional only inside the window iBoot
  leaves (top_of_kernel_data to the end of its RAM), less the stage
  pages, its arguments and the Apple tree (Loader Data) and the
  framebuffer (Reserved), each rounded out to pages; everything else in
  DRAM Reserved.
- [`src/stage/run.rs`](../src/stage/run.rs): the steps in order. With no kernel carried it stops after
  writing the tree of the kernel with the MMU off again, status 0x50. Carrying
  one, it first copies the image into the arena, which is sized to hold
  it, and from then on reads only that copy: the copy is what is checked,
  placed and entered, so nothing can change between the check and the
  entry. It stops at the first refusal (0x51 a bad header, 0x52 the image,
  0x53 a signer, 0x54 a signature, 0x55 no proof, 0x56 the proof, 0x57 an
  admitted kernel it cannot place, 0x59 no room for it, 0x5A no seed,
  0x5B no memory map, 0x5C a kernel below the floor, 0x5D no room in the execute window). Otherwise it
  writes the segments of the kernel, zeroes what follows their file bytes,
  cleans the kernel and its own data to the point of coherency, turns the
  MMU and caches off, says 0x58 and enters the kernel as the loader does:
  at EL2, every exception masked, x0 the tree of the kernel (on an 8-byte
  boundary), x1 the handoff, x2 and x3 zero. The kernel `_start` drops
  to EL1 itself. The
  other cores stay on the spin table of the stage, which the tree names.
- [`src/entry_wait.rs`](../src/entry_wait.rs), [`src/core_state.rs`](../src/core_state.rs) and [`src/stage/core_lines.rs`](../src/stage/core_lines.rs):
  what each other core reads of itself once it checked in: its level,
  SCTLR_EL2, HCR_EL2, VMPIDR_EL2, SPRR (turned off as on the booting core)
  and the six Apple ranges, said where they differ from the booting core. It
  then waits for its release, and clears the word when it takes it.
- [`src/entry_fault.rs`](../src/entry_fault.rs): the vectors of those cores. An exception is left for
  the booting core to say, in place of one that parks without a word.
- [`src/stage/probe.rs`](../src/stage/probe.rs): the 4 KiB map tried on a spare core first. A map that no
  core came back from stops the boot. There is no second map to fall back to.

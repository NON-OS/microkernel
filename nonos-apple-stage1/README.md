# nonos-apple-stage1

The NONOS first stage for Apple silicon: the boot object iBoot loads from a
NONOS volume beside macOS and enters at EL2 with the MMU off. It is to read
the Apple device tree iBoot hands it, write the flattened device tree the
NONOS kernel reads, verify the signed kernel carried with it and enter it.

It is a raw image linked at 0 (`link.ld`): the EL2 vector table fills its
first 2 KiB, entry 0 doubling as the reset path of every other core (RVBAR,
which iBoot locks to the first byte of the image), and the booting core enters
0x800 in. Installed from recoveryOS as the Asahi installer installs m1n1,
for one volume group only, leaving the security of macOS as it is:

    bputil -nc -v <volume group>
    kmutil configure-boot -c boot.bin --raw --entry-point 2048 \
        --lowest-virtual-address 0 -v <system volume>

`make nonos-mk-apple-stage1` builds `target/apple-stage1/boot.bin`, for
`aarch64-unknown-none-softfloat`: strict alignment, since with the MMU off
every access is Device memory and an unaligned one faults, and no FP or SIMD
register anywhere, so nothing traps however iBoot left CPTR_EL2. The ML-DSA
C is built the same way (`nonos-mldsa65`, general registers only).

The stage admits a kernel on the trust anchors the aarch64 UEFI loader is
built with, made by the loader `build_trust.rs` (`build.rs`), and
always as a production loader: the Ed25519 key (`NONOS_TRUST_ANCHOR_PUBKEY`,
or the seed at `NONOS_SIGNING_KEY`), the ML-DSA-65 public key
(`NONOS_MLDSA65_PUBKEY`) and an aarch64 kernel enrolled root
(`NONOS_KERNEL_ATTEST_ROOT`, never zero). make passes them as it does to
the loader, the root as `ARM_KERNEL_ATTEST_ROOT_BIN`; without one the build
stops.

What it does so far, on the booting core:

- `src/main.rs`: the entry, the secondary cores' reset path and parking
  loop, and the stage relocation of itself (`src/relocate.rs`).
- `src/boot_args.rs`: the boot arguments iBoot passes in x0, and where the
  Apple device tree is.
- `src/adt.rs`: a bounds-checked reader for the Apple device tree.
- `src/machine.rs`: the machine read from it: RAM, the AIC, every core and
  its start registers, the power manager and the UART.
- `src/start.rs`: the register writes that start each core.
- `src/fdt_write.rs`: a writer for the flattened device tree, into fixed
  buffers, whose output the parser of the kernel is made to read.
- `src/kernel_tree.rs`: the tree handed to the kernel, every core on a spin
  table and the pages of the stage reserved.
- `src/fbcon.rs`: a console on the framebuffer iBoot passes, drawing the
  the boot of the kernel font at twice its size, so a stop is said on the screen as
  well as left in STAGE1_STATUS.
- `src/mmu.rs` and `src/cpu.rs`: once every other core is parked, an
  identity map at EL2 with RAM Normal write-back and everything else Device
  and never executed, in whichever TCR_EL2 layout HCR_EL2.E2H selects;
  turned on after invalidating every range read from then on, and off again
  after cleaning everything written, before anything that runs with the MMU
  off reads it.
- `src/heap.rs` and `src/allocator.rs`: the global allocator, first fit
  over a 64 MiB arena placed, with the map on, on the 16 KiB page from
  the top_of_kernel_data of iBoot, as m1n1 places its heap, and past the stage,
  its arguments, the Apple tree and the framebuffer.
- `src/carry.rs`: the kernel the stage carries, its signed image as the
  loader reads it from the ESP, appended to the raw stage past its `.bss`
  (at `__image_end`) behind a header of `NONOSKRN` and its length, and
  bounded by the top_of_kernel_data of iBoot.
- `src/kernel_check.rs`, with the loader `image_format`,
  `signature_message` and `self_attest` mounted as they are: the footer and
  its regions read as the loader reads them, BLAKE3 and the Ed25519 +
  ML-DSA-65 pair alone, both signers the ones the stage trusts, both
  signatures over the kernel hash and rollback index (Ed25519 checked
  strictly), then the self-attestation proof against the enrolled root.
  The checks run with the map on, before it goes off.
- `src/kernel_load.rs`, with the loader `image_rules` and `image_header`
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
- `src/handoff_write.rs`, with the handoff types of the kernel mounted
  (`src/handoff`, `src/memory`): the loader handoff the kernel takes from
  x1. It carries the entry, the BLAKE3 digest of the kernel and that its
  signatures held, the panel when its depth is 32 (BGRX, with the rows the
  the console of the stage drew), and a seed for the entropy of the kernel: the M5 has
  no RNDR, so it is `/chosen` `random-seed`, which iBoot leaves for XNU,
  run through the key derivation of BLAKE3, flagged as those of the firmware, and
  wiped from the Apple tree. With no seed, or one under 32 bytes, the stage
  stops at 0x5A rather than enter a kernel that cannot start.
- `src/ram_map.rs`: the memory map of the handoff, in EFI terms, from which the
  kernel alone takes free RAM: Conventional only inside the window iBoot
  leaves (top_of_kernel_data to the end of its RAM), less the stage
  pages, its arguments and the Apple tree (Loader Data) and the
  framebuffer (Reserved), each rounded out to pages; everything else in
  DRAM Reserved.
- `src/stage/run.rs`: the steps in order. With no kernel carried it stops after
  writing the tree of the kernel with the MMU off again, status 0x50. Carrying
  one, it first copies the image into the arena, which is sized to hold
  it, and from then on reads only that copy: the copy is what is checked,
  placed and entered, so nothing can change between the check and the
  entry. It stops at the first refusal (0x51 a bad header, 0x52 the image,
  0x53 a signer, 0x54 a signature, 0x55 no proof, 0x56 the proof, 0x57 an
  admitted kernel it cannot place, 0x59 no room for it, 0x5A no seed,
  0x5B no memory map, 0x5C a kernel below the floor). Otherwise it
  writes the segments of the kernel, zeroes what follows their file bytes,
  cleans the kernel and its own data to the point of coherency, turns the
  MMU and caches off, says 0x58 and enters the kernel as the loader does:
  at EL2, every exception masked, x0 the tree of the kernel (on an 8-byte
  boundary), x1 the handoff, x2 and x3 zero. The kernel `_start` drops
  to EL1 itself. The
  other cores stay on the spin table of the stage, which the tree names.

What the stage does not do yet:

- Keep a floor that rises with each boot. The stage refuses a kernel below
  the floor it was built with (`APPLE_ROLLBACK_FLOOR`, which every build
  must name; docs/apple/rollback.md), but a Mac has no TPM to keep a rising
  floor in, as the UEFI loader keeps it; the recorded floor of the boot area,
  which warns, is next.
- Reach the kernel check of the stage under QEMU. The stage hands the kernel
  its trailer, its record and its own measurement (`src/stage/hand_over.rs`),
  but QEMU stops the kernel at its first Apple IPI, before that check, so the
  check is held by the host tests of `nonos-boot-measure` alone.

The pure modules are unit-tested in `userland/apple_stage1_proofs`.
`make nonos-mk-apple-stage1-check` boots the stage under QEMU as iBoot would
(`scripts/check_apple_stage1.py`): an Apple device tree and boot arguments in
RAM at 1 TiB as on an M3 or later, the raw image at three 16 KiB-aligned
addresses, two below iBoot top_of_kernel_data and one just above it, each
entered at EL2 0x800 in once with HCR_EL2.E2H clear and once set, as Apple
cores hold it. It must report each step, the MMU on and off among them,
place its arena on the first page from top_of_kernel_data clear of its own
image, write the tree of the kernel as it was given and stop at 0x50, and must not
run when loaded off a 16 KiB boundary. Then it makes keys for that run
alone and two test kernels (`scripts/apple_stage1_test_kernel.py`), each
enrolled under a root of its own, signed and attested with them by the
tools the aarch64 ESP uses. The stage built to trust the first boots
carrying it at all three addresses, each with both E2H settings, and says
the handoff it found on one line each time. The kernel is placed
as the loader places one, and reports what it was handed: the stage must
admit it, with its hash and rollback index, place it in the 2 MiB block
the model predicts of the checker, clear of everything in use, and enter
it. The kernel must find itself at its entry, at EL2 with the MMU and data
cache off, x0 an 8-byte-aligned device tree, x1 a handoff with its
entry, a seed derived from `/chosen` random-seed, the framebuffer and a
memory map in which nothing it must keep is free, x2 and x3 zero, its data
intact and its BSS zero, though the checker filled that block with 0xA5
before the boot. Under QEMU the stage overwrites the bytes iBoot loaded as
soon as it has copied them, so every such boot also shows it ran the copy
it checked. A framebuffer lying on that block must move the kernel past
it; RAM ending one byte short of it must stop the stage at 0x59, and an
Apple tree with no random-seed at 0x5A. Carrying
each of ten mutants, it must stop at the refusal of that mutant: a byte of
the kernel, of either signature or of the proof changed, either signer id
or the magic of the bundle changed, the magic of the footer changed, no proof, a
length past what iBoot loaded. The second build trusts an ET_EXEC kernel
with no arm64 header: it must admit it, then refuse to place it (0x57).
Nothing under `.keys` is read or written. QEMU models no caches, so the
invalidation and cleaning around the MMU, and before the entry, are not
proven by it.

The checks were seen to reach 445 KiB of the arena at most, and 66 KiB of
the stack of the booting core, which is 256 KiB.

Nothing here has run on an Apple machine.

# nonos-apple-stage1: what is not done yet, and the checks

What the stage does not do yet, and what its host tests and QEMU check prove of it; part of [nonos-apple-stage1](../README.md).

What the stage does not do yet:

- Keep a floor that rises with each boot. The stage refuses a kernel below
  the floor it was built with (`APPLE_ROLLBACK_FLOOR`, which every build
  must name; docs/apple/rollback.md), but a Mac has no TPM to keep a rising
  floor in, as the UEFI loader keeps it; the recorded floor of the boot area,
  which warns, is next.
- Reach the kernel check of the stage under QEMU. The stage hands the kernel
  its trailer, its record and its own measurement ([`src/stage/hand_over.rs`](../src/stage/hand_over.rs)),
  but QEMU stops the kernel at its first Apple IPI, before that check, so the
  check is held by the host tests of `nonos-boot-measure` alone.

## The checks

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

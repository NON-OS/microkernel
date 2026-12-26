# ADR 0024, copy: how an installer writes the region

Part of [ADR 0024](0024-toolchains-in-a-verified-region.md). Proposed.
Unit T6 of the [plan](0024-toolchains-in-a-verified-region-plan.md); the
copy, the layout and the gate are built and tested on the host, and both
installers drive them ([install](0024-toolchains-in-a-verified-region-install.md)).

## Who writes, and with what

The two disk installers, the window and the command line, and no other
process. They read the stick only through `MkToolchainList` and
`MkToolchainRead`, which the kernel allows them by their own check
([marks](0024-toolchains-in-a-verified-region-marks.md)), so every byte
they copy has passed the chunk check of the running kernel. They write the
target through the block driver service they write every other partition
with, the sink of `userland/nonos_blk_client/src/sink.rs`, never through
the kernel block write, whose refusal stays for every caller
([marks](0024-toolchains-in-a-verified-region-marks.md#the-write-refusal)).
The target is never the kept disk the region is read from.

## What is checked

| When | What | Against |
|---|---|---|
| before any write | each record: name, root and body length as listed, table length from the header the kernel checked, the header held to the listing, the size rules of the format | the listing |
| before any write | the region laid out as the image build lays it, and its length | the partition |
| as each body streams | the hash of each 64 KiB chunk, taken by the installer | |
| before the hashes go down | the root over those hashes | the root the kernel listed |
| after a flush | every chunk read back from the target, then the hashes byte for byte | the hashes taken |
| last | the list read back | the list laid out |

Every transfer is placed inside the partition, and one that would pass it
is refused (`userland/nonos_disk/src/tools/place.rs`).

## The order

1. The first sector of the list, which holds the magic and the count, is
   zeroed, flushed and read back before any bundle byte, so a region of an
   earlier install or update names no bundle from then on.
2. Each bundle: its body, its hashes, a flush, its read-back.
3. The list, every sector but the first, a flush, then the first sector,
   a flush, and the read-back of the list, in one step.

A copy stopped before 3 leaves a zero first sector, which the kernel
refuses whole: nothing is served and the boot goes on. A failure where the
first sector may hold a list, its clear or its own write, zeroes it again.
No step ends with a first sector down and not read back, so a copy left
between steps holds no list it did not check. The first error ends the
copy: a caller that steps on reaches nothing more. Bytes outside the records, the padding and
the gaps, are not read back; the kernel reads none of them.

## What fails closed

| Case | Answer | The target |
|---|---|---|
| a partition too small for the region | `TooLarge`, before any write | untouched |
| a listing that fails, or more than 64 bundles | `List`, `Count` | untouched |
| a listing its header does not hold | `Bundle` | untouched |
| a bundle the kernel refuses (EBADMSG), a failed read (EIO) | `Read` | no list |
| bytes that miss the listed root | `Root`, no hashes written | no list |
| a target that refuses a transfer, or reads back other bytes | `Sink`, `Mismatch` | no list |
| power lost before the first sector of the list lands | none | no list |

## The parts of T6

| Part | What | State |
|---|---|---|
| T6a | the copy, `userland/nonos_disk/src/tools`, and its source over the two calls, `userland/nonos_blk_client/src/tools.rs` | built, host tests |
| T6b | the installed layout ([layout](0024-toolchains-in-a-verified-region-layout.md)): `NONOS-TOOLS` between the data volume and the ESP, sized to the ceiling, in the table only when the stick lists a bundle | built, host tests |
| T6c | the gate ([the kernel identity](#the-kernel-identity)): the running kernel is the kernel written to the ESP, the target on no backend of the kept disk | built, host tests |
| T6c, installers | both installers asking the gate, the copy before the table ([install](0024-toolchains-in-a-verified-region-install.md)) | built, host tests; booted install not run |
| T6d | the update ([update](0024-toolchains-in-a-verified-region-update.md)): the list rewritten or cleared before the ESP | built, host tests; booted update not run |

## The kernel identity

Decided under the T6c review: the installers take the measurement from
`MkAttestStatus`, which already gives any caller the hash the loader took
of the kernel ([`src/syscall/microkernel/attest.rs:48`](../src/syscall/microkernel/attest.rs#L48 "kernel_blake3")),
and parse the footer of the kernel file themselves. No new call.

- A call for the two installers alone would serve the same handoff value.
  It adds kernel code, an ABI and a grant, and no trust: the value is
  public, shown by the install and about screens.
- A call where the kernel hashes the file and answers would put a parse
  and a hash of the whole kernel into a syscall, and the installer would
  still trust its own copy of the bytes it writes.
- The parse is the reader the kernel uses for its boot slot, mounted
  ([`footer.rs:36`](../src/security/boot/slots/footer.rs#L36 "regions")), which
  the boot slot tests and a fuzz target hold to the loader parser
  ([`footer_mutation_tests.rs:24`](../userland/boot_slots_proofs/src/slots/footer_mutation_tests.rs#L24 "every_footer_byte_changed_is_read_as_the_loader_reads_it")).
  Equal hashes mean the installer hashed the bytes the loader hashed; a
  wrong parse can only refuse.

The gate ([`gate.rs:54`](../userland/nonos_disk/src/tools/gate.rs#L54 "tools_gate"))
judges the very slice the install writes to the ESP. It gives a target a
tools partition when the kernel span of that file hashes to the
measurement, and when the in-use record names the kept disk and the target
is on another backend. The record names instance 0 and no unit, so every
disk of the backend of the kept disk is refused, not one told apart by a
count. A file with no footer, a failed `MkAttestStatus`, no record, or a
driver the record has no code for: no tools partition, and the install
goes on without one. The installer asks when it plans and again before
the copy, and lays out the partition only when both pass; a refusal at
the copy drops it from the table, which is not yet written.

The gate guards against an installer that pairs a region with another
kernel by mistake. The boundary stays the chunk check: a kernel serves
only bundles its own roots hold, whoever wrote them. The signature, proof
and footer of the file written are held by the loader of the target at
its boot, not by the gate. An old kernel that boots passes the gate as a
new one does; which kernels boot is the loader rule.

## Open

- The block driver service does not refuse writes into the region of the
  kept disk ([region](0024-toolchains-in-a-verified-region-region.md),
  "Writes"). A holder of that service can break the region of the kept
  disk; the chunk check keeps what is served intact, and the toolchains go
  unserved.
- The read-back shows the device answers the bytes after a flush, not that
  the medium holds them. The chunk check at every read stays the backstop.

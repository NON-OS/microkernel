# ADR 0024, copy: how an installer writes the region

Part of [ADR 0024](0024-toolchains-in-a-verified-region.md). Proposed.
Unit T6 of the [plan](0024-toolchains-in-a-verified-region-plan.md); its
first part, the copy, is built and tested on the host, and nothing of it
runs in an installer yet.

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

1. The list is zeroed and flushed before any bundle byte, so a region of
   an earlier install names no bundle from then on.
2. Each bundle: its body, its hashes, a flush, its read-back.
3. The list, every sector but the first, a flush, then the first sector,
   which holds the magic and the count, a flush, and its read-back.

A copy stopped before 3 leaves a zero list, which the kernel refuses whole:
nothing is served and the boot goes on. A failure once the first sector
may be down zeroes it again. The first error ends the copy: a caller that
steps on reaches nothing more. Bytes outside the records, the padding and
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
| T6c | the installers: the check that the running kernel is the kernel written to the ESP, the copy before the table, the kept disk refused as a target | not built |
| T6d | the update: the list zeroed, the bundles, the list, then the ESP | not built |

`MkAttestStatus` already gives any caller the hash the loader took of the
kernel. T6c decides, under its review, whether the call the
[region](0024-toolchains-in-a-verified-region-region.md) page names for
the installers alone is still needed.

## Open

- The block driver service does not refuse writes into the region of the
  kept disk ([region](0024-toolchains-in-a-verified-region-region.md),
  "Writes"). A holder of that service can break the region of the kept
  disk; the chunk check keeps what is served intact, and the toolchains go
  unserved.
- The read-back shows the device answers the bytes after a flush, not that
  the medium holds them. The chunk check at every read stays the backstop.

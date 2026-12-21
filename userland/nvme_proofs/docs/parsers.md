# nvme_proofs: bounds, parsers, doorbells and waits

This page covers the proofs of the block I/O bounds, the wire header and
device page parsers, the doorbell window, and the enable, idle and
completion waits.

## Block I/O bounds

A block read or write request carries an attacker-controlled logical block
address and sector count over IPC. The proof establishes that the parser never
panics, a short request body is rejected, and an accepted request stays on the
disk: the sector count is within range and `lba + count` neither overflows nor
exceeds the device capacity. A Kani harness proves the bounds over every
request body and every capacity. This is the same isolation property the AHCI
proof establishes for the other block driver.

## Wire header decode

The IPC request header is decoded from attacker-controlled bytes. The proof
establishes that decoding is total, that a short buffer or a wrong magic or
version is rejected, that every accepted field is read from its wire offset in
little-endian order, and that an encoded response header decodes back to the
the fields of the request. A Kani harness proves totality and field faithfulness over
every buffer up to a full header plus slack.

## Device-controlled identify and SMART pages

The identify controller page, the identify namespace page, and the SMART log
page are written by the device over DMA, so a hostile controller chooses every
byte. The driver always parses them from fixed-size buffers: 4096 bytes for
identify, 512 for the SMART log page. Over those buffer sizes the proofs
establish that parsing never panics for any contents and that every field is
read from its NVMe spec offset in little-endian order. For the namespace page
the device also steers which of the 16 LBA-format slots is read; the proof
covers every slot and shows the reported block size is zero or a power of two
(an absurd LBA shift yields zero rather than a wrapped shift) and the
formatted-count arithmetic saturates instead of wrapping. Kani harnesses prove
totality over every page of the parsed sizes.

The parsers index fixed offsets without a length guard, so these guarantees
hold for the buffer sizes the driver actually passes, not for arbitrary short
slices. The call sites keep that precondition: both identify paths return a
4096-byte DMA slice and the SMART path a 512-byte one.

## Doorbells inside the register window (`doorbell_tests.rs`)

CAP.DSTRD spaces the doorbells, and the broker may map less of BAR0 than the
BAR (it stops below an MSI-X table that shares it). The proof checks the four
doorbells the driver rings against the spec formula for every stride, shows
`ControllerInfo::doorbells_fit` accepts a window exactly when all four fit
(every stride, every 4-byte window length up to 448 KiB), and pins named
layouts: those of QEMU, an MSI-X table at 0x1000, a 16 KiB BAR at strides 9, 10 and
15, the one-byte edge.

## Enable and disable waits (`ready_tests.rs` and `ready_wait_tests.rs`, on `ready_rig.rs`)

The decision (`admin/ready_step.rs`) and the polling loop
(`admin/ready_wait.rs`) take CAP, the CSTS read and the clock from the
caller, so the proofs run the loop of the driver against scripted controllers on
a scripted clock. For every CAP.TO the wait is `max(CAP.TO * 500, 5000)` ms
and at most the 127.5 s. CFS of the spec ends the enable wait and an all-ones CSTS
either wait at the first read, never as a success; a CFS the disable wait
outlives is named fatal (`ControllerFatal`), not a timeout; a CSTS that never flips times out no
sooner than the bound and within two clock ticks of it, for CAP.TO 0, 255 and
edges between; a controller that becomes ready a millisecond inside its
CAP.TO is taken. 200,000 random CAP, CSTS and elapsed values never wait past
the bound or report ready for a CSTS that is not.

## Idling between polls (`idle_tests.rs`)

The ready, pre-disable and shutdown waits idle a millisecond (the shim
counts `mk_idle_ms`) after every CSTS read that says wait, and not at all
for a controller already there; an unanswered admin command idles before
each clock read of its 5 s budget.

## Completion waits (`completion_tests.rs`)

The admin and I/O queues share one loop (`admin/completion_wait.rs`) over a
cursor (`admin/cq_cursor.rs`) and a per-entry decision
(`admin/completion_step.rs`). Over scripted rings of 1, 2, 8 and 64 entries,
with every slot read and doorbell value checked against the ring: an entry
with the phase of last pass is never taken; an entry with another command id or
another SQ id never completes the command and is consumed, so a late
completion does not wedge the queue; each of the 15 status bits fails the
command; SQ head values up to 0xffff never move the cursor; an empty ring
times out after exactly `(n + 1) * 1024` reads; a controller flooding stray
entries is still cut off at the deadline; a well-behaved controller is
followed three times round each ring.

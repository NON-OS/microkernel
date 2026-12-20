# capsule_driver_piix_ide: lifecycle and failures

How the capsule starts and runs, how it fails, and what it implements today.

## Runtime lifecycle

Claim, command bits, the port grants, the DMA grant; both engines stopped
in case firmware left one running. Each listed channel: a status that
floats high means nothing is attached and the channel is left; otherwise a
software reset with nIEN held, then up to 5 s for the devices to leave
busy. Each slot: selected, IDENTIFY DEVICE; a slot that answers zero is
empty, one with the packet signature (14h/EBh) is a CD or DVD drive and is
named and left, the 256 words of an ATA disk are read and checked: LBA and DMA
required, 512-byte logical sectors, the capacity from words 100..103 with
LBA48 or 60..61 without, flush from words 82..83. A controller with no disk
behind it is given back whole and the driver leaves.

One request at a time: the range checked against the disk, the task file
worked out (LBA28 when the range ends at or below 2^28, LBA48 otherwise),
the descriptor table written for exactly the bytes moved and cut at every
64 KiB boundary, the engine stopped and pointed at it and its latched
status cleared, the command written, the engine started. The wait yields
for 64 looks, then sleeps a millisecond between them, until the disk holds
neither busy nor data or the engine faults; then up to 5 ms for the engine
to go inactive. Its status is read before it is stopped, since stopping
clears active.

## Failure model

Every bring-up step names its failure and gives back what was taken, the
claim last. A disk that reports an error, or an engine still active with
table unused, answers -5. A disk still busy after 10 s answers -110 and
its channel is reset, so the next request finds it free. Bring-up is tried
a bounded number of times (`nonos_libc::start_driver`).

## Current implemented surface

- Up to four ATA disks, LBA28 and LBA48, bus master DMA, 64 KiB a request.
- FLUSH CACHE or FLUSH CACHE EXT as the disk offers; a disk with no write
  cache answers FLUSH at once.

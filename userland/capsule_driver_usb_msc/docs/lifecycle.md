# capsule_driver_usb_msc: lifecycle and failures

How the capsule starts and runs, how it fails, and what it implements today.

## Runtime lifecycle

The search for the device runs one bounded step at a time between requests, so
every request is answered within its own window while it lasts. The capsule
waits up to 30 s for a USB host to register (`driver.xhci0`, then the EHCI,
OHCI and UHCI hosts, fastest first; a device stays with the host it is found
on), then looks for its device for at most 10 s, answering the block surface `E_AGAIN` meanwhile, and `E_NODEV`
once every connected port is decided, 1.5 s at the soonest; ports are listed
again every 5 s after, so a late stick is still taken. It addresses each free
connected port, binds a UAS interface by UAS at high speed or on streams at
SuperSpeed, else keeps the first SCSI-transparent BOT interface, reads the serial
number (none when it does not read), and asks each logical unit INQUIRY, TEST
UNIT READY and READ CAPACITY, a command a step, for 30 s at most. An empty card
reader is passed a second after it was configured, and its port waits 5 s, then
twice that. The first unit ready is served: blocks of 512 to 4096 bytes, as
512-byte sectors; any other length is answered `E_NOTSUP`, and the kernel passes
the device over by name.

A device that fails a request is checked in the next step: still on its port,
ready, and of its size. One gone or not ready is let go and the search restarts.
After a let-go only the same unit, size and serial number is served again, and
one let go without leaving its port is asked on that port alone. Serving ends
for the boot (`E_NODEV`) when the driver cannot tell what it would serve from
what it served: a card taken out, a size that changed, a medium change (UNIT
ATTENTION 28h) said by the unit served when it is asked again after a let-go or
heard by the check once the kernel has read or written a sector, and a device
with no serial number let go. Any other UNIT ATTENTION but no medium (a power-on
or reset, 29h), a sense that does not read, and a lost phase may be a change
too: a reset reader may say 29h for 28h, and a reader clears its 28h once it
fails a command for it, which a lost CSW hides. The check then serves the medium
afresh, raising the re-bind generation. A device the check keeps after three
failed requests in a row, no READ or WRITE moving data between them, is let go:
one with a serial number is searched for again, the kernel told there is no
device while its port waits (5 s, doubling to 80 s), then bound again; one
without ends serving. A request out of its 18 s answers `E_TIMEDOUT`, which the
kernel takes as a refusal and asks again.

A stick keeps the writes it took in its own cache until a flush (SYNCHRONIZE
CACHE) puts them down, and one pulled out loses them. A device let go holding
a WRITE done since the last flush done ends serving for the boot, said as
stage 15: pulled out, or failing on its port as a stick plugged straight back
in does. Served again, the kernel's next flush would pass, and a file written
before the pull and closed after it would read as saved. A flush that fails
leaves the writes unflushed.

The trade-offs. Until the first READ or WRITE of the kernel succeeds it holds nothing
of the medium, so a request that fails with a UNIT ATTENTION then is answered
`E_AGAIN`, which the disk selection of the kernel asks again where it passed the
stick over on `E_IO`, and the check asks TEST UNIT READY and READ CAPACITY again
and serves what is there, its identity recorded afresh: another card may be
served, before the kernel has chosen its disk by what it reads. After that read,
a reader that says its medium changed loses the boot disk even with the same
card in it. A stick with no serial number is served once a boot: a let-go of it
ends serving rather than risk the writes of the kernel landing on another stick. The
state reply ends with a re-bind generation, raised each time a device is served
after the first or a medium is served afresh, so the kernel can read the store
header again before it writes. A reader that says a power-on after a transport
reset raises it with the same card in it, at the cost of that read.

## Failure model

Malformed descriptor records fail closed without mutating the endpoint snapshot.
Oversized transfer counts are rejected before a CBW is emitted. Invalid CSW
signatures or illegal CSW status values are reported as protocol errors. A CSW
tag mismatch increments the phase-error counter so recovery code can reset the
USB mass-storage transport before issuing more commands.

## Current implemented surface

- USB configuration descriptor walk.
- SCSI-transparent BOT interface detection.
- Bulk IN / bulk OUT endpoint extraction.
- BOT command block wrapper construction.
- BOT command status wrapper validation.
- SCSI INQUIRY, TEST UNIT READY, REQUEST SENSE, READ CAPACITY(10), READ(10),
  and WRITE(10) CDB construction, and decoding of the INQUIRY, capacity and
  sense data.
- The block surface for the kernel: capacity, read, write and flush of whole
  512-byte sectors over the bulk pipes `driver.xhci0` keeps for this driver.
- Bounded transfer-length validation.
- USB Attached SCSI at high speed (nonos_uas): a device with a UAS
  alternate (protocol 62h) on a high-speed port is bound by it, command and
  status pipes on the first bulk pair of the host, data pipes on its second
  (OP_CONFIGURE_BULK2, 0x23). One command in flight, tags 1 and 2 by turns (an IU
  for the other tag, or after the command ended, is let go and counted,
  eight at most); READ READY
  or WRITE READY before the data, a Sense IU at the end, and a CHECK
  The sense of CONDITION kept for the REQUEST SENSE that follows. At SuperSpeed
  it moves on streams (OP_CONFIGURE_STREAMS, 0x24): three on the status and
  data pipes, the data of the command at once on the stream of the tag, then its
  status there. A SuperSpeed device whose pipes take no streams is left to
  BOT; a UAS-only one of those is not bound, and the log names its
  interface (08h 06h 62h).
- Kernel-spawnable capsule metadata and stable endpoint contract.

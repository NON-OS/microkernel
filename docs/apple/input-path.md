# The keyboard and trackpad: from the ADT to the HID capsule

This page covers the path of the keyboard and trackpad from the device tree,
through the transport, to the HID capsule.

## From the ADT to the kernel

The first stage reads MTP and its DockChannel (`adt_mtp.rs`) and writes
them into the kernel tree (`kernel_tree_mtp.rs`):

| Node written | From | Holds |
|---|---|---|
| `mailbox@…`, `apple,asc-mailbox-v4` | the first window of `mtp` | the ASC mailbox, 0x8000 into it, as m1n1 `asc.c` (1c6e5d8) takes it |
| `input@…`, `apple,dockchannel-hid` | `dockchannel-mtp` windows 2 and 3 | `config` and `data`, and `apple,fifo-size` |

`dockchannel-mtp` has six windows on the M5. They lie at the offsets
Asahi the Linux t8112 tree (at 201be96) gives the same block: 0 (not named
there), 0x14000 the interrupt registers, 0x30000 config, 0x34000 data,
0x28000 and 0x2c000 the side of the coprocessor. A node whose windows lie
elsewhere is refused, not guessed at. Both nodes carry the `iommus` of MTP
mapper (`mapper-mtp`, stream 0 on the M5, where the M2 tree of Asahi uses 1),
and neither is written unless the DART of that mapper is one the stage kept, or
when MTP and the transport name different mappers.

The kernel reads them back with `arch::fdt::find::mtp`: one node of each,
windows large enough for the registers the drivers reach, a FIFO of 1 to
0x10000 bytes, and one `iommus` entry, the same DART and stream on both;
anything else is refused.

## Running the transport

`Pump::step` (`dchid_pump.rs`) runs one round. It sends what the start has
queued, a packet at a time, resumed where the FIFO filled. It takes in
what the FIFO holds, a header and then the rest that header says, into a
buffer of the largest packet a header can describe (8 + 0xfffc + 4
bytes). A whole packet is decoded: a reply closes the command it answers,
an event goes to the start, a device report to the caller. A packet
refused, a header out of form or a wrong sum, is counted and dropped, and
reading goes on from the next byte. A command unanswered for a second,
The Linux `COMMAND_TIMEOUT_MS`, fails.

## To the HID capsule

No HID decoding runs in the kernel: a report descriptor and a report are
bytes from a device, and their parser belongs outside the kernel. MTP
driver is a transport. It hands the descriptor of each interface and raw
reports to the HID capsule, which decodes them with the same keyboard and
touchpad decoders it uses for USB and posts key and pointer events to the
the input ring of kernel as it does today.

The hand-over is `hid_relay.rs`: one producer, one reader, 128 KiB. A
record is the kind (1 descriptor, 2 report), the interface, the length
le16, a sequence le32, then the bytes. A record that does not fit what is
free is refused whole and counted, never cut short and never written over
one unread; the sequence counts every record offered, so the reader sees
the gap.

`mtp::Running` (`mtp/run.rs`) holds MTP once it is up. Each poll serves
its RTKit session and runs the HID transport; every interface
descriptor and report goes into `mtp::RELAY`, which is made when MTP
comes up and closed when it goes down. Messages MTP sends on its own
RTKit endpoints carry nothing the kernel uses and are dropped. Taking MTP
down closes the relay, unmaps its runs, frees them, then drops its
domain.

The decoders are split from the USB transport (`userland/hid_decode`).
Not yet built: the capability and call that give the HID capsule the
reading end and its manifest entry, the capsule MTP front end, and a
decoder for the Apple multitouch reports of the trackpad, which are not a
generic HID digitizer (Asahi Linux hands them to `hid-magicmouse`).

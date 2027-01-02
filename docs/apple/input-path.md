# The keyboard and trackpad: from the ADT to the HID capsule

This page covers the path of the keyboard and trackpad from the device tree,
through the transport, to the HID capsule.

## From the ADT to the kernel

The first stage reads MTP and its DockChannel ([`adt_mtp.rs:75`](../../nonos-apple-stage1/src/adt_mtp.rs#L75 "find")) and writes
them into the kernel tree ([`kernel_tree_mtp.rs:52`](../../nonos-apple-stage1/src/kernel_tree_mtp.rs#L52 "write")):

| Node written | From | Holds |
|---|---|---|
| `mtp@…`, `apple,rtk-helper-asc4` | the first window of `mtp` | the whole ASC window, which holds the register that starts its CPU, in the shape Asahi Linux gives it (`drivers/soc/apple/rtkit-helper.c` at 8488d50bbc52) |
| `mailbox@…`, `apple,asc-mailbox-v4` | the first window of `mtp` | the ASC mailbox, 0x8000 into it, as m1n1 `asc.c` (1c6e5d8) takes it ([`MAILBOX_AT`](../../nonos-apple-stage1/src/adt_mtp.rs#L35 "MAILBOX_AT")) |
| `input@…`, `apple,dockchannel-hid` | `dockchannel-mtp` windows 2 and 3 | `config` and `data`, and `apple,fifo-size` ([`adt_mtp.rs:39`](../../nonos-apple-stage1/src/adt_mtp.rs#L39 "CONFIG")) |

`dockchannel-mtp` has six windows on the M5
([`adt.tsv:138`](../hardware/apple-m5-j813-adt.tsv#L138 "dockchannel")). They lie at the offsets
Asahi the Linux t8112 tree (at 201be96) gives the same block: 0 (not named
there), 0x14000 the interrupt registers, 0x30000 config, 0x34000 data,
0x28000 and 0x2c000 the side of the coprocessor ([`WINDOWS`](../../nonos-apple-stage1/src/adt_mtp.rs#L38 "WINDOWS")). A node whose
windows lie elsewhere is refused, not guessed at. All three nodes carry the
`iommus` of the mapper of MTP, and none is written unless the DART of
that mapper is one the stage kept ([`kernel_tree_mtp.rs:34`](../../nonos-apple-stage1/src/kernel_tree_mtp.rs#L34 "iommus")), or when MTP and
the transport name different mappers ([`adt_mtp.rs:63`](../../nonos-apple-stage1/src/adt_mtp.rs#L63 "iommu")).

The kernel reads them back with [`arch::fdt::find::mtp`](../../src/arch/fdt/find/mtp.rs#L106 "find"): one node of each,
windows large enough for the registers the drivers reach, a FIFO of 1 to
0x10000 bytes ([`mtp.rs:44`](../../src/arch/fdt/find/mtp.rs#L44 "FIFO_MAX")), and one `iommus` entry, the same DART and stream
on each; anything else is refused. The ASC window must hold the mailbox at
0x8000 ([`asc`](../../src/arch/fdt/find/mtp.rs#L85 "asc")). The tree of an older stage has no such node, and is still read
as an MTP that is described.

## Running the transport

[`Pump::step`](../../src/arch/aarch64/apple/dchid_pump.rs#L84 "step") runs one round. It sends what the start has
queued, a packet at a time, resumed where the FIFO filled. It takes in
what the FIFO holds, a header and then the rest that header says, into a
buffer of the largest packet a header can describe (8 + 0xfffc + 4
bytes, [`PACKET_MAX`](../../src/arch/aarch64/apple/dchid_pump.rs#L39 "PACKET_MAX")). A whole packet is decoded: a reply closes the command it answers,
an event goes to the start, a device report to the caller. A packet
refused, a header out of form or a wrong sum, is counted and dropped, and
reading goes on from the next byte ([`dchid_pump.rs:69`](../../src/arch/aarch64/apple/dchid_pump.rs#L69 "refused")). Either
ends the round, so a FIFO that reads as all ones holds nobody
([test](../../userland/apple_proofs/src/dchid_pump_dead_tests.rs#L49 "a_step_ends_when_every_register_reads_all_ones")). A command fails that the FIFO has not
taken whole in a second, the Linux `COMMAND_TIMEOUT_MS`, or that has no answer a second
after that ([`COMMAND_NS`](../../src/arch/aarch64/apple/dchid_pump.rs#L40 "COMMAND_NS")). The kernel may look late, so this is judged once the FIFO was read, and a step to
which anything came gives up to a second more. While the FIFO takes a packet not whole nothing
can go behind it, and a command that waits there fails unsent
([`not_sent`](../../src/arch/aarch64/apple/dchid_unsent.rs#L36 "not_sent")).

## To the HID capsule

No HID decoding runs in the kernel: a report descriptor and a report are
bytes from a device, and their parser belongs outside the kernel. The MTP
driver is a transport. It hands the descriptor of each interface and raw
reports to a HID capsule of its own, `driver.apple_hid0`, which decodes keys
with the key code of the USB driver and the trackpad with a decoder of its
own, and posts key and pointer events to the input ring of the kernel.

The hand-over is [`hid_relay.rs`](../../src/arch/aarch64/apple/hid_relay.rs#L54 "Relay"): one producer, one reader, 128 KiB
([`CAPACITY`](../../src/arch/aarch64/apple/hid_relay.rs#L41 "CAPACITY")). A record is the kind (1 descriptor, 2 report, 4 a
feature report the kernel asked for), the interface, the length le16, a sequence le32, then the bytes
([`hid_record.rs:17`](../../src/arch/aarch64/apple/hid_record.rs#L17 "record")). A record that does not fit what is
free is refused whole and counted, never cut short and never written over
one unread; the sequence counts every record offered, so the reader sees
the gap ([`push`](../../src/arch/aarch64/apple/hid_relay.rs#L78 "push")).

MTP describes each interface once. The relay keeps the latest descriptor and
feature report of each, 64 KiB in all at most ([`KEPT_MAX`](../../src/arch/aarch64/apple/hid_relay_said.rs#L28 "KEPT_MAX")). A driver the
supervisor started again is a new process: at its first read the reports that
waited are dropped and it is given those first ([`read_by`](../../src/arch/aarch64/apple/hid_relay.rs#L92 "read_by")).
It starts with no key held, Caps Lock off and the default layout, whatever they
were before. It cannot ask the keyboard, since its one call only reads
records; nothing in NONOS sets the Caps Lock light of this keyboard yet, so
a restart changes nothing about the light.

[`mtp::Running`](../../src/arch/aarch64/apple/mtp/run.rs#L52 "Running") holds MTP once it is up, and [`mtp::step`](../../src/arch/aarch64/apple/mtp/service.rs#L44 "step") polls it, from the
loop of init and before each read of the driver, so a key waits for neither.
Each poll serves its RTKit session and runs the HID transport; every interface
descriptor and report goes into [`mtp::RELAY`](../../src/arch/aarch64/apple/mtp/run.rs#L44 "RELAY"), which is made when MTP
comes up and closed when it goes down ([`run.rs:61`](../../src/arch/aarch64/apple/mtp/run.rs#L61 "RELAY"), [`run.rs:110`](../../src/arch/aarch64/apple/mtp/run.rs#L110 "RELAY")). Messages MTP sends on its own
RTKit endpoints carry nothing the kernel uses and are dropped
([`run.rs:72`](../../src/arch/aarch64/apple/mtp/run.rs#L72 "App")). Taking MTP down closes the relay, unmaps its runs, frees
them, then drops its domain ([`stop`](../../src/arch/aarch64/apple/mtp/run.rs#L109 "stop")).

The decoders are split from the USB transport
([`userland/hid_decode`](../../userland/capsule_driver_usb_hid/Cargo.toml#L24 "nonos_hid_decode")).
[`driver.apple_hid0`](../../userland/capsule_driver_apple_hid/README.md)
reads the relay with [`MkAppleHidRead`](../../src/syscall/microkernel/apple_hid_read.rs#L37 "sys_apple_hid_read") and compiles the key
code of the USB driver. The multitouch reports of the
trackpad are not those of a generic HID digitizer (Asahi Linux hands them to
`hid-magicmouse`), so they have a decoder of their own in the same crate,
[`apple_pad`](../../userland/hid_decode/src/apple_pad/report.rs#L52 "parse"): a report is read whole or refused, and
[`Tracker::step`](../../userland/hid_decode/src/apple_pad/track.rs#L51 "step") gives one touch sample from each, palms left out. Its
layout is that of Asahi Linux (8488d50bbc52) for earlier machines, and a
palm is what the firmware calls one or a touch past the size libinput sets
for earlier laptops ([`palm.rs`](../../userland/hid_decode/src/apple_pad/palm.rs#L33 "is_palm")); neither was held to a report of the M5.
The driver reads
the trackpad with it once the kernel relays its surface
([`Pad`](../../userland/capsule_driver_apple_hid/src/pad.rs#L32 "Pad")), and hands each sample to the gesture engine of the I2C touchpad
driver, compiled in from its files. A release of the click the input queue
refuses is posted again until it is taken ([`settle`](../../userland/capsule_driver_apple_hid/src/click.rs#L46 "settle")).

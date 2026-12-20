# The keyboard and trackpad

On the MacBook Air M5 the keyboard and trackpad sit behind MTP, a
coprocessor (`mtp@84600000`, `iop,ascwrap-v6`) that speaks HID to the
application processor over a DockChannel (`dockchannel-mtp@84B00000`,
`dockchannel,t8002`). Its DMA goes through `dart-mtp@84800000`. This page
covers the DockChannel; MTP itself is started as every coprocessor is
([coprocessors.md](coprocessors.md)).

| File | What it holds | Touches hardware |
|---|---|---|
| `src/arch/aarch64/apple/dockchannel.rs` | the byte FIFOs of the DockChannel, polled | no |
| `src/arch/aarch64/apple/dockchannel_window.rs` | Its config and data registers over device memory, each access checked against its window | yes |
| `src/arch/aarch64/apple/dchid_frame.rs` | the packets of the HID transport: header, checksum, commands | no |
| `src/arch/aarch64/apple/dchid_event.rs`, `dchid_event_blocks.rs` | What a packet says: events about the transport, or a device report | no |
| `src/arch/aarch64/apple/dchid_start.rs`, `dchid_start_cmd.rs`, `dchid_start_types.rs` | The start of the transport: interfaces enabled, commands sent and answered, GPIO commands | no |
| `src/arch/aarch64/apple/dchid_pump.rs` | The transport run over the DockChannel: packets in and out, routed | no |
| `src/arch/aarch64/apple/hid_relay.rs` | The bounded channel that hands the descriptor of each interface and reports to the HID capsule | no |

## What is shown, and what is not

| Property | Shown by |
|---|---|
| Bytes out in order, never past the room, the size of the FIFO or the message; bytes in in order, never past the count, the size of the FIFO or the buffer; an empty FIFO arms its threshold | `dockchannel_tests.rs`; fuzz target `dockchannel` |
| A command framed as Linux frames it reads back whole; a packet not whole and right is refused | `dchid_frame_tests.rs`; fuzz target `dchid_frame` |
| Events on interface 0 and reports on the others; init blocks to the terminator, each inside the packet; interfaces below 16 | `dchid_event_tests.rs`; fuzz target `dchid_event` |
| STM enabled first and the rest after it is ready; one command out at a time, closed only by its own reply or a timeout; GPIO pulsed only when asked for | `dchid_start_tests.rs`; fuzz target `dchid_start` |
| Packets taken whole a few bytes at a time; STM enabled and its reply closing the command; reports to the caller; a refused packet counted and the next read; a command failing after a second; only whole command packets written | `dchid_pump_tests.rs`; fuzz target `dchid_pump` |
| Records out whole and in order; one that does not fit refused whole, counted, and seen as a gap; a buffer too small leaves the record | `hid_relay_tests.rs`; fuzz target `hid_relay` |
| Bring-up keeps its buffers mapped once RTKit runs; a crash injected after buffers were given, or a timeout, leaves no device address mapped and no memory held; only the runs said kept stay mapped | `mtp_bring_up_tests.rs`; fuzz target `mtp_bring_up` |

Fuzz runs with `cargo fuzz run <target> -- -max_total_time=60` in
`userland/apple_proofs/fuzz`: `dockchannel` 5.4 million inputs and
`dchid_frame` 10.3 million, `dchid_event` 8 million, `dchid_start` 2
million, `mtp_bring_up` 7.6 million and `dchid_pump` 3 million, none
failing.

Not yet shown:

- the interrupt window of the DockChannel (mask at 0x0, flags at 0x4), through
  which TX and RX are signalled;
- the firmware of the trackpad, which the transport sends to the multi-touch
  interface and which comes from macOS;
- the keyboard and trackpad reports read through each interface HID
  descriptor;
- a run on the M5.

## Parts

- [From the ADT to the HID capsule](input-path.md)
- [Bringing MTP up, its packets, events and the start](input-mtp.md)

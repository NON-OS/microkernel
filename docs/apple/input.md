# The keyboard and trackpad

On the MacBook Air M5 the keyboard and trackpad sit behind MTP, a
coprocessor (`mtp@84600000`, `iop,ascwrap-v6`, [`adt.tsv:145`](../hardware/apple-m5-j813-adt.tsv#L145 "mtp")) that speaks HID to the
application processor over a DockChannel (`dockchannel-mtp@84B00000`,
`dockchannel,t8002`, [`adt.tsv:138`](../hardware/apple-m5-j813-adt.tsv#L138 "dockchannel")). Its DMA goes through `dart-mtp@84800000`
([`adt.tsv:147`](../hardware/apple-m5-j813-adt.tsv#L147 "dart")). This page
covers the DockChannel; MTP itself is started as every coprocessor is
([coprocessors.md](coprocessors.md)).

| File | What it holds | Touches hardware |
|---|---|---|
| [`dockchannel.rs`](../../src/arch/aarch64/apple/dockchannel.rs#L31 "ChanReg") | the byte FIFOs of the DockChannel, polled | no |
| [`dockchannel_window.rs`](../../src/arch/aarch64/apple/dockchannel_window.rs#L30 "ChannelWindow") | Its config and data registers over device memory, each access checked against its window | yes |
| [`dchid_frame.rs`](../../src/arch/aarch64/apple/dchid_frame.rs#L77 "decode") | the packets of the HID transport: header, checksum, commands | no |
| [`dchid_event.rs`](../../src/arch/aarch64/apple/dchid_event.rs#L64 "inbound"), `dchid_event_blocks.rs` | What a packet says: events about the transport, or a device report | no |
| [`dchid_start.rs`](../../src/arch/aarch64/apple/dchid_start.rs#L35 "Start"), `dchid_start_cmd.rs`, `dchid_start_types.rs` | The start of the transport: interfaces enabled, commands sent and answered, GPIO commands | no |
| [`dchid_pad.rs`](../../src/arch/aarch64/apple/dchid_pad.rs#L90 "Pad"), `pad_firmware.rs` | The trackpad brought up once the transport is, with its firmware ([input-pad.md](input-pad.md)) | no |
| [`dchid_pump.rs`](../../src/arch/aarch64/apple/dchid_pump.rs#L42 "Pump") | The transport run over the DockChannel: packets in and out, routed | no |
| [`hid_relay.rs`](../../src/arch/aarch64/apple/hid_relay.rs#L54 "Relay") | The bounded channel that hands the descriptor of each interface and reports to the HID capsule | no |

## What is shown, and what is not

| Property | Shown by |
|---|---|
| Bytes out in order, never past the room, the size of the FIFO or the message; bytes in in order, never past the count, the size of the FIFO or the buffer; an empty FIFO arms its threshold | [`dockchannel_tests.rs:54`](../../userland/apple_proofs/src/dockchannel_tests.rs#L54 "bytes_go_out_in_order_and_never_past_the_room"); fuzz target [`dockchannel`](../../userland/apple_proofs/fuzz/fuzz_targets/dockchannel.rs#L54 "fuzz_target") |
| A command framed as Linux frames it reads back whole; a packet not whole and right is refused | [`dchid_frame_tests.rs:10`](../../userland/apple_proofs/src/dchid_frame_tests.rs#L10 "a_command_is_framed_as_linux_frames_it_and_reads_back"); fuzz target [`dchid_frame`](../../userland/apple_proofs/fuzz/fuzz_targets/dchid_frame.rs#L14 "fuzz_target") |
| Events on interface 0 and reports on the others; init blocks to the terminator, each inside the packet; interfaces below 16 | [`dchid_event_tests.rs:35`](../../userland/apple_proofs/src/dchid_event_tests.rs#L35 "interface_zero_carries_events_and_the_others_reports"); fuzz target [`dchid_event`](../../userland/apple_proofs/fuzz/fuzz_targets/dchid_event.rs#L41 "fuzz_target") |
| Each interface enabled once announced whole, in order; one command out at a time, closed only by its own reply or a timeout; GPIO pulsed only when asked for | [`dchid_start_tests.rs:49`](../../userland/apple_proofs/src/dchid_start_tests.rs#L49 "each_interface_is_enabled_once_announced_whole_in_the_order_they_come"); fuzz target [`dchid_start`](../../userland/apple_proofs/fuzz/fuzz_targets/dchid_start.rs#L15 "fuzz_target") |
| A command to an interface closed only by the answer of that interface, each interface on its own sequence; the answer kept once and cut to 32 bytes | [`dchid_send_tests.rs:71`](../../userland/apple_proofs/src/dchid_send_tests.rs#L71 "an_answer_closes_a_command_only_when_it_comes_from_its_interface") |
| The keyboard enabled and typing with no STM, STM late, refused, silent or ready with an error | [`dchid_no_stm_tests.rs:33`](../../userland/apple_proofs/src/dchid_no_stm_tests.rs#L33 "without_stm_or_with_it_late_the_keyboard_is_enabled") |
| Packets taken whole a few bytes at a time; STM enabled and its reply closing the command; reports to the caller; a refused packet counted and the next read; a command failing after a second; only whole command packets written | [`dchid_pump_tests.rs:77`](../../userland/apple_proofs/src/dchid_pump_tests.rs#L77 "packets_a_few_bytes_at_a_time_start_stm_and_bring_reports"); fuzz target [`dchid_pump`](../../userland/apple_proofs/fuzz/fuzz_targets/dchid_pump.rs#L41 "fuzz_target") |
| Records out whole and in order; one that does not fit refused whole, counted, and seen as a gap; a buffer too small leaves the record | [`hid_relay_tests.rs:11`](../../userland/apple_proofs/src/hid_relay_tests.rs#L11 "records_come_out_whole_and_in_order"); fuzz target [`hid_relay`](../../userland/apple_proofs/fuzz/fuzz_targets/hid_relay.rs#L14 "fuzz_target") |
| A driver started again is told the interfaces before any report, and no report from before it | [`hid_relay_tests.rs:66`](../../userland/apple_proofs/src/hid_relay_tests.rs#L66 "a_later_reader_is_given_the_latest_the_interfaces_said_and_no_old_report"), [`pad_tests.rs:218`](../../userland/apple_hid_proofs/src/pad_tests.rs#L218 "a_driver_started_again_reads_the_keyboard_and_the_trackpad"); fuzz target [`hid_relay`](../../userland/apple_proofs/fuzz/fuzz_targets/hid_relay.rs#L14 "fuzz_target") |
| Bring-up keeps its buffers mapped once RTKit runs; a crash injected after buffers were given, or a timeout, leaves no device address mapped and no memory held; only the runs said kept stay mapped | [`mtp_bring_up_tests.rs:56`](../../userland/apple_proofs/src/mtp_bring_up_tests.rs#L56 "a_coprocessor_that_runs_keeps_its_buffers_mapped"); fuzz target [`mtp_bring_up`](../../userland/apple_proofs/fuzz/fuzz_targets/mtp_bring_up.rs#L90 "fuzz_target") |
| Each field of a multitouch report read from its place; a report not whole refused; its samples move the cursor, scroll and tap through the gesture engine of the I2C touchpad driver | [`apple_pad_report_tests.rs:24`](../../userland/input_proofs/src/apple_pad_report_tests.rs#L24 "every_field_of_every_finger_is_read_from_its_place"), [`apple_pad_gesture_tests.rs:45`](../../userland/input_proofs/src/apple_pad_gesture_tests.rs#L45 "one_finger_toward_the_user_moves_the_cursor_down_and_a_palm_does_not_stop_it"); fuzz target [`apple_pad`](../../userland/hid_decode/fuzz/fuzz_targets/apple_pad.rs#L64 "fuzz_target") |

Each target runs with `cargo fuzz run <target> -- -max_total_time=60` in
`userland/apple_proofs/fuzz`, or `userland/hid_decode/fuzz` for `apple_pad`.

Not yet shown:

- the interrupt window of the DockChannel (0x14000 into the block,
  [`adt_mtp.rs:38`](../../nonos-apple-stage1/src/adt_mtp.rs#L38 "WINDOWS")), through which TX and RX are signalled;
- the firmware of the trackpad on a real trackpad: it comes from macOS, and
  the installer step that puts it behind the kernel has not yet run on a Mac
  ([firmware.md](firmware.md));
- a run on the M5.

## Parts

- [From the ADT to the HID capsule](input-path.md)
- [Bringing MTP up, its packets, events and the start](input-mtp.md)
- [What MTP asks of the host](input-mtp-asks.md)
- [When the built-in keyboard does not come up](input-codes.md)
- [Bringing the trackpad up](input-pad.md)

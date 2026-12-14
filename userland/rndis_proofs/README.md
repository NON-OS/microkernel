# rndis_proofs

Host proofs for the RNDIS USB network driver. The shipped `rndis` module of `capsule_driver_rndis` runs here through `#[path]` ([`lib.rs:6`](src/lib.rs#L6 "rndis")), bound to a scripted QEMU `usb-net` whose descriptors come from `usbnet_proofs` and whose RNDIS answers are built as QEMU `hw/usb/dev-network.c` builds them ([`device.rs:2`](src/device.rs#L2 "QEMU")). The control channel waits on the clock, so the xHCI proofs libc shim stands in for `nonos_libc` ([`Cargo.toml:19`](Cargo.toml#L19 "xhci_proofs_libc_shim")). No other crate depends on it; the flake runs it as `proofs-rndis_proofs` ([`checks.nix:23`](../../tools/nix/checks.nix#L23 "_proofs")).

## What it holds

| File | Role |
|---|---|
| [`qemu.rs`](src/qemu.rs#L22 "usb_net") | the scripted device; each completion passes a test `Tamper` that may change, add or withhold it |
| [`device.rs`](src/device.rs#L24 "init_cmplt") | RNDIS messages as QEMU 8.2 builds and reads them, plus `INDICATE_STATUS` |
| [`batch_sweep/`](src/batch_sweep/model.rs#L17 "frames") | seeded bulk IN transfers built sound, one lie told in each, and the walk rule stated apart from the driver |
| `*_tests.rs` | the tests below |

## What it proves

| Property | Test |
|---|---|
| QEMU `usb-net` binds in configuration two, every request in order and layout | [`control_tests.rs:28`](src/control_tests.rs#L28 "qemu_usb_net_binds_in_configuration_two_in_order") |
| Indications, stale answers and empty polls are passed over; a silent device times out and is not halted | [`control_tests.rs:47`](src/control_tests.rs#L47 "indications_stale_answers_and_empty_polls_are_passed_over"), [`:60`](src/control_tests.rs#L60 "a_silent_device_times_out_on_the_clock_and_is_not_halted") |
| The station address is drawn for the run, never the permanent one, and the packet filter is opened whether the address set is taken or refused | [`address_tests.rs:44`](src/address_tests.rs#L44 "qemu_refuses_the_drawn_address_and_its_filter_is_opened"), [`:51`](src/address_tests.rs#L51 "a_device_that_takes_the_drawn_address_has_its_filter_opened_all_the_same") |
| Each way a bind stops is named; a device stopped after `INITIALIZE` gets a `HALT` | [`bind_tests.rs:43`](src/bind_tests.rs#L43 "a_medium_other_than_802_3_or_a_small_transfer_size_halts_the_device"), [`:54`](src/bind_tests.rs#L54 "a_refused_configuration_is_named_and_an_ecm_only_device_is_not_ours") |
| The RNDIS function is found by its three classes; ActiveSync, plain ACM and broken Unions are handled | [`function_tests.rs:44`](src/function_tests.rs#L44 "the_three_rndis_classes_match_and_activesync_and_plain_acm_do_not"), [`:62`](src/function_tests.rs#L62 "a_union_is_trusted_and_a_broken_one_falls_back_as_far_as_interface_one") |
| A bulk IN splits into frames; a bad envelope ends the walk and a bad frame skips one message | [`batch_tests.rs:27`](src/batch_tests.rs#L27 "a_bad_envelope_ends_the_walk_and_a_bad_frame_skips_one_message") |
| Over seeded transfers with one lie each, the walk takes exactly the honest frames the model takes | [`batch_sweep_tests.rs:32`](src/batch_sweep_tests.rs#L32 "after_any_lie_the_walk_takes_exactly_the_honest_frames_left") |
| Random and mutated transfers never yield a frame outside the transfer, and nothing panics | [`fuzz_tests.rs:12`](src/fuzz_tests.rs#L12 "random_and_mutated_transfers_never_leave_the_transfer") |
| Control answers whose lengths lie are bounded by the bytes that came | [`hostile_tests.rs:15`](src/hostile_tests.rs#L15 "a_message_length_past_the_bytes_or_under_a_header_is_not_an_answer"), [`reply_audit_tests.rs:16`](src/reply_audit_tests.rs#L16 "a_completion_cut_short_of_its_length_is_passed_over") |
| Media state and keepalives are read and answered; a disconnect takes the link down | [`link_tests.rs:45`](src/link_tests.rs#L45 "a_media_disconnect_takes_the_link_down"), [`:57`](src/link_tests.rs#L57 "a_keepalive_is_answered_under_its_request_id") |
| Each frame out is one message QEMU reads whole; a batch goes up one frame per receive; a stall is cleared on both sides | [`transfer_tests.rs:28`](src/transfer_tests.rs#L28 "each_frame_is_one_message_qemu_reads_whole_with_the_padding_inside"), [`:60`](src/transfer_tests.rs#L60 "a_stalled_pipe_is_cleared_on_both_sides") |

## Run it

```sh
cargo test --manifest-path userland/rndis_proofs/Cargo.toml
```

Run on 2026-12-14: 30 passed, 0 failed, matching [USB network](../../docs/drivers/ethernet/usb-net.md).

## Limits

- The message layouts in the sweep model are from Remote NDIS 1.0 "as recalled, unverified" ([`model.rs:3`](src/batch_sweep/model.rs#L3 "unverified")).
- The device is QEMU, scripted; no phone or adapter is exercised here.

# cdc_acm_proofs

Host proofs for the USB CDC ACM serial driver, [`capsule_driver_cdc_acm`](../capsule_driver_cdc_acm/README.md). The shipped modules (function finding, line coding, notifications, holder and read buffer, and the NACM framing) are mounted at the paths the driver names ([`src/lib.rs:7`](src/lib.rs#L7 "capsule_driver_cdc_acm"), [`src/lib.rs:11`](src/lib.rs#L11 "wire")), over the scripted USB bus of [`usbnet_proofs`](../usbnet_proofs) ([`Cargo.toml:16`](Cargo.toml#L16 "nonos_usbnet")). 19 tests pass.

## What it holds

| Path | Holds |
|---|---|
| [`src/modem.rs`](src/modem.rs) | descriptor builders for a modem function |
| [`src/notice_sweep/`](src/notice_sweep/mod.rs) | seeded sweeps over what a modem sends, with a model of the line ([`model.rs:18`](src/notice_sweep/model.rs#L18 "Line")) |

## What it proves

| File | Property |
|---|---|
| [`function_tests.rs`](src/function_tests.rs) | a modem is found with its pipes and notifications; no union or no data pair is not an ACM function ([`function_tests.rs:25`](src/function_tests.rs#L25 "no_union_or_no_data_pair_is_not_an_acm_function")) |
| [`hostile_tests.rs`](src/hostile_tests.rs) | an endpoint of a size USB does not allow is no pipe; functional descriptors cut short are not read; a line state about another interface is ignored ([`hostile_tests.rs:17`](src/hostile_tests.rs#L17 "a_bulk_endpoint_of_no_size_usb_allows_is_no_pipe")) |
| [`line_tests.rs`](src/line_tests.rs) | line coding is seven bytes, rate first; what is not a line is refused ([`line_tests.rs:16`](src/line_tests.rs#L16 "what_is_not_a_line_is_refused")) |
| [`notice_tests.rs`](src/notice_tests.rs), [`notice_sweep_tests.rs`](src/notice_sweep_tests.rs) | serial state is read and other notices are not; a client reads the lines and every event and no lie ([`notice_sweep_tests.rs:12`](src/notice_sweep_tests.rs#L12 "a_client_reads_the_lines_and_every_event_and_no_lie")) |
| [`owner_tests.rs`](src/owner_tests.rs) | one holder, and a dead one does not keep the line; reads are armed only while they fit whole ([`owner_tests.rs:10`](src/owner_tests.rs#L10 "one_holder_and_a_dead_one_does_not_keep_the_line")) |
| [`rx_sweep_tests.rs`](src/rx_sweep_tests.rs) | every byte sent while it fits is read once and in order ([`rx_sweep_tests.rs:17`](src/rx_sweep_tests.rs#L17 "every_byte_sent_while_it_fits_is_read_once_and_in_order")) |
| [`short_frame_tests.rs`](src/short_frame_tests.rs) | every cut of the NACM header is refused ([`short_frame_tests.rs:18`](src/short_frame_tests.rs#L18 "every_cut_of_the_header_is_refused")) |

## Run it

```sh
cargo test --manifest-path userland/cdc_acm_proofs/Cargo.toml
nix build .#checks.x86_64-linux.proofs-cdc_acm_proofs -L
```

Run here on 2026-12-14 with `--offline --locked`: 19 passed, 0 failed. Every `*_proofs` directory with a lock file is a Nix lane ([`checks.nix:22`](../../tools/nix/checks.nix#L22 "proofDirs")).

## Limits

- The modem is a set of descriptors and scripted transfers; no device is exercised.
- Bytes that arrive while the buffer is full are outside the property shown ([`rx_sweep_tests.rs:17`](src/rx_sweep_tests.rs#L17 "fits")).

# cdc_ncm_proofs

Host proofs for the USB CDC-NCM Ethernet driver, [`capsule_driver_cdc_ncm`](../capsule_driver_cdc_ncm/README.md). The shipped `ncm` module runs here through `#[path]`, binding a scripted device whose descriptors and NTB parameters are laid out as sections 5 and 6 of USB NCM 1.0 give them, and moving NTBs built from the layout of section 3 through it, hostile ones too ([`Cargo.toml:5`](Cargo.toml#L5 "NTB"), [`src/lib.rs:6`](src/lib.rs#L6 "capsule_driver_cdc_ncm")). The settle pause takes `nonos_libc` from the xHCI stand-in ([`Cargo.toml:24`](Cargo.toml#L24 "xhci_proofs_libc_shim")). 47 tests pass.

## What it holds

| Path | Holds |
|---|---|
| [`src/spec.rs`](src/spec.rs), [`src/device.rs`](src/device.rs) | NCM configurations and NTB parameters from the specification; the scripted device |
| [`src/ntb.rs`](src/ntb.rs) | an NTB builder: NTH16, NTH32, NDP |
| [`src/ntb_sweep/`](src/ntb_sweep/mod.rs) | seeded blocks, lies about headers, NDPs and lengths, and a model of the honest walk ([`lies.rs:17`](src/ntb_sweep/lies.rs#L17 "NthLen")) |
| [`fuzz/`](fuzz/fuzz_targets/cdc_ncm_ntb.rs) | an NTB fuzz target |

## What it proves

| File | Property |
|---|---|
| [`bind_tests.rs`](src/bind_tests.rs), [`bind_variant_tests.rs`](src/bind_variant_tests.rs) | a plain NCM device binds with every request in order; an ECM-only device is left to the ECM driver; each failing required step is named ([`bind_tests.rs:52`](src/bind_tests.rs#L52 "each_required_step_that_fails_is_named")) |
| [`function_tests.rs`](src/function_tests.rs) | ECM, RNDIS and vendor functions are not NCM; a cut configuration is read no further than its bytes ([`function_tests.rs:47`](src/function_tests.rs#L47 "a_cut_short_configuration_is_read_no_further_than_its_bytes")) |
| [`limits_tests.rs`](src/limits_tests.rs), [`input_size_tests.rs`](src/input_size_tests.rs), [`tx_size_tests.rs`](src/tx_size_tests.rs) | table 6-3 read field by field; input size between 2048 and one transfer; a block that cannot carry a frame is refused ([`limits_tests.rs:19`](src/limits_tests.rs#L19 "the_input_size_is_one_transfer_at_most_and_2048_at_least")) |
| [`rx_tests.rs`](src/rx_tests.rs), [`align_tests.rs`](src/align_tests.rs) | two NDPs of two datagrams come up in order; a CRC NDP is passed over; alignment and remainder rules ([`rx_tests.rs:13`](src/rx_tests.rs#L13 "two_ndps_with_two_datagrams_each_come_up_in_order")) |
| [`hostile_tests.rs`](src/hostile_tests.rs), [`hostile_chain_tests.rs`](src/hostile_chain_tests.rs) | a bad header gives nothing; a looping NDP chain gives each datagram once; a long chain stops at the cap ([`hostile_chain_tests.rs:9`](src/hostile_chain_tests.rs#L9 "a_looping_ndp_chain_gives_each_datagram_once")) |
| [`ntb32_tests.rs`](src/ntb32_tests.rs), [`ntb_audit_tests.rs`](src/ntb_audit_tests.rs) | NTB32 is read only from a device that offered it, capped at 40 datagrams; nothing past the block length is read ([`ntb_audit_tests.rs:27`](src/ntb_audit_tests.rs#L27 "an_ntb32_is_read_only_from_a_device_that_offered_it")) |
| [`ntb_sweep_tests.rs`](src/ntb_sweep_tests.rs) | every sound block gives every datagram in chain order; after any lie the walk takes exactly the honest datagrams left ([`ntb_sweep_tests.rs:37`](src/ntb_sweep_tests.rs#L37 "after_any_lie_the_walk_takes_exactly_the_honest_datagrams_left")) |
| [`tx_tests.rs`](src/tx_tests.rs), [`address_tests.rs`](src/address_tests.rs), [`link_tests.rs`](src/link_tests.rs) | a frame goes out as NTH16 and NDP16 on its divisor; the address is set or the filter opened; the link follows the notification endpoint ([`tx_tests.rs:16`](src/tx_tests.rs#L16 "a_frame_goes_out_as_nth16_ndp16_and_the_datagram_on_its_divisor")) |

## Run it

```sh
cargo test --manifest-path userland/cdc_ncm_proofs/Cargo.toml
nix build .#checks.x86_64-linux.proofs-cdc_ncm_proofs -L
```

Run here on 2026-12-14 with `--offline --locked`: 47 passed, 0 failed. Every `*_proofs` directory with a lock file is a Nix lane ([`checks.nix:22`](../../tools/nix/checks.nix#L22 "proofDirs")).

## Limits

- The device is built from the specification, not recorded from hardware; no adapter is exercised.
- Transmit builds one frame per NTB16 only; NTB32 is a receive format here ([`ntb_out.rs:17`](../capsule_driver_cdc_ncm/src/ncm/ntb_out.rs#L17 "NTB16")).

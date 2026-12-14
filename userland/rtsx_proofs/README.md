# rtsx_proofs

Host proofs for the Realtek PCIe card reader driver, [`capsule_driver_rtsx`](../capsule_driver_rtsx/README.md). Its modules are mounted by `#[path]` ([`lib.rs:27`](src/lib.rs#L27 "card")): the pure ones are checked against values Linux `rtsx_pcr.c`, `rtsx_pci_sdmmc.c` and the MMC core compute and against the SD Physical Layer field layouts; the engine, card, setup and block-service flows run over [the shim](libc_shim/README.md) and a modelled RTS5227 with an SD card in its slot ([`model/mod.rs:17`](src/model/mod.rs#L17 "RTS5227")). The block client `nonos_blk_client` is mounted too, so the wire is checked from both ends. No other crate depends on it; the flake runs it as `proofs-rtsx_proofs` ([`checks.nix:23`](../../tools/nix/checks.nix#L23 "_proofs")).

## What it holds

| File | Role |
|---|---|
| [`hw/`](src/hw/mod.rs#L17 "register") | the shipped register access with the BAR replaced by [`mmio.rs`](src/hw/mmio.rs#L17 "register"), which hands each access to the model |
| [`model/`](src/model/reader.rs#L17 "reader") | the reader: host registers, HAIMR, command buffer, SD engine, ADMA, slot, card state machine, late completions, and a predecessor that died mid-read |
| [`fields.rs`](src/fields.rs#L17 "128-bit") | 128-bit register fields for the CSD proofs |
| `tests/` | 37 test files |

## What it proves

| Area | Property | Tests |
|---|---|---|
| Encoding | command entries, clock settings, CSD and responses as Linux and the SD specification compute them | [`encode_tests.rs:25`](src/tests/encode_tests.rs#L25 "a_command_entry_is_built_as_rtsx_pci_add_cmd_builds_it"), [`clock_tests.rs:26`](src/tests/clock_tests.rs#L26 "identification_runs_30_mhz_through_the_128_divider"), [`csd_tests.rs:25`](src/tests/csd_tests.rs#L25 "unstuff_reads_fields_across_a_word_boundary") |
| Card | identification in MMC core order; CMD12 and CMD13 where due; a card past a 32-bit argument refused | [`card_flow_tests.rs:29`](src/tests/card_flow_tests.rs#L29 "identification_runs_in_the_order_the_mmc_core_drives_it"), [`card_rw_tests.rs:42`](src/tests/card_rw_tests.rs#L42 "cmd12_follows_a_multi_block_transfer_and_cmd13_waits_out_programming"), [`size_tests.rs:30`](src/tests/size_tests.rs#L30 "a_card_past_what_a_32_bit_argument_reaches_is_refused") |
| Medium | a card told by its CID; a swap caught by the latch; a pull ends a read at once | [`medium_tests.rs:33`](src/tests/medium_tests.rs#L33 "an_empty_slot_answers_no_medium_until_a_card_is_put_in"), [`swap_tests.rs:28`](src/tests/swap_tests.rs#L28 "a_swap_between_two_looks_is_caught_by_the_latch"), [`removal_tests.rs:28`](src/tests/removal_tests.rs#L28 "a_card_pulled_mid_read_ends_the_read_at_once") |
| Claim and teardown | the engines of a dead owner are seen stopped before bus mastering goes on; a late completion at teardown lands in no freed frame | [`claim_tests.rs:38`](src/tests/claim_tests.rs#L38 "a_dead_owners_engines_are_seen_stopped_before_bus_mastering_goes_on"), [`teardown_tests.rs:39`](src/tests/teardown_tests.rs#L39 "a_late_completion_at_teardown_lands_in_no_freed_frame") |
| Service | only the kernel and a `StoreWrite` holder reach the medium; every request answers inside 35 s; no data stays behind once answered | [`admits_tests.rs:28`](src/tests/admits_tests.rs#L28 "only_the_kernel_and_a_store_write_holder_reach_the_medium"), [`deadline_tests.rs:33`](src/tests/deadline_tests.rs#L33 "a_card_that_never_finishes_programming_is_answered_in_time"), [`wipe_tests.rs:31`](src/tests/wipe_tests.rs#L31 "a_write_leaves_nothing_in_the_data_buffer") |
| Waits | a ten-second wait is slept through, not spun | [`wait_tests.rs:33`](src/tests/wait_tests.rs#L33 "a_ten_second_wait_is_slept_through_not_spun") |
| Hostile input | any header and range body is decoded or refused inside its bounds; the response parser takes any bytes | [`hostile_tests.rs:33`](src/tests/hostile_tests.rs#L33 "any_header_and_any_range_body_is_decoded_or_refused_inside_its_bounds"), [`fuzz_tests.rs:27`](src/tests/fuzz_tests.rs#L27 "the_response_parser_takes_any_bytes_of_any_length_and_type") |
| Layout | every `mod.rs` of the driver holds declarations only | [`layout_tests.rs:35`](src/tests/layout_tests.rs#L35 "every_mod_rs_holds_declarations_only") |

## Run it

```sh
cargo test --manifest-path userland/rtsx_proofs/Cargo.toml
```

Run on 2026-12-14: 94 passed, 0 failed. [SD and eMMC](../../docs/drivers/storage/sd-and-emmc.md) and the [storage matrix](../../docs/hardware/matrix-storage-usb-input.md) still say 26.

## Limits

- The reader is a model written from the Linux driver, not a dumped part.
- `capsule_driver_rtsx` is not in any image, so none of this runs on hardware ([SD and eMMC](../../docs/drivers/storage/sd-and-emmc.md)).

# mt7921_proofs

Host proofs for the MediaTek MT7921 and MT7922 Wi-Fi driver
(`capsule_driver_mt7921`). The driver source is mounted with `#[path]` and run
against a modelled chip: registers with ownership, remap and reset, the WFDMA
rings, the MCU with its firmware download, a key table that seals and opens
CCMP, and the air with a WPA2 or WPA3 access point. Synthetic firmware images
in the real header layouts are built in the tests; no MediaTek file is read or
carried ([`Cargo.toml`](Cargo.toml), [`src/lib.rs:15`](src/lib.rs#L15 "mounts")).
No other crate depends on it.

## What it holds

| Path | Role |
|---|---|
| [`src/mounts.rs`](src/mounts.rs#L8 "bringup") | every driver module but `main.rs`, at the crate root where its `crate::` paths expect it |
| [`src/model/chip.rs`](src/model/chip.rs#L16 "LPCTL"), [`l1.rs`](src/model/l1.rs#L12 "CHIPID") | the register file, ownership, firmware ready bits and the L1 window at 0x40000 |
| [`src/model/rings.rs`](src/model/rings.rs#L12 "TX_BASE"), [`rx.rs`](src/model/rx.rs#L15 "Chip") | the transmit and receive sides of the WFDMA |
| [`src/model/mcu.rs`](src/model/mcu.rs#L10 "Seen"), [`images.rs`](src/model/images.rs#L10 "patch") | the MCU state and the synthetic ROM patch and RAM code |
| [`src/model/crypt.rs`](src/model/crypt.rs#L18 "OWN"), [`keys.rs`](src/model/keys.rs#L12 "Entry") | CCMP-128 under a key table by WTBL entry; a protected frame no key matches is dropped |
| [`src/model/air.rs`](src/model/air.rs#L11 "Air"), [`wpa3.rs`](src/model/wpa3.rs#L12 "Wpa3Ap") | one access point heard only while the chip holds its channel; WPA3 and transition-mode variants |
| [`src/model/doze.rs`](src/model/doze.rs#L14 "DUMMY_CR"), [`faults.rs`](src/model/faults.rs#L7 "Faults") | firmware taking the card back, and the faults the chip can be told to make |

## What it proves

| Area | Property | Cite |
|---|---|---|
| IDs | the table is the six Linux ids; the chip id and bound bit 7 name the part | [ids](src/tests/ids_tests.rs#L9 "the_table_is_linuxs_six_ids") |
| Bring-up | a good card and package come up ready; with no randomness the radio stays down rather than use a fixed address | [bring-up](src/tests/bringup_tests.rs#L23 "a_good_card_and_package_come_up_ready") |
| Ownership | firmware then driver take the chip; a command takes a dozing card back first | [own](src/tests/own_tests.rs#L16 "the_firmware_then_the_driver_take_the_chip"), [wake](src/tests/wake_tests.rs#L21 "a_command_takes_the_card_back_first") |
| Download | every piece arrives whole with its announcement; a patch out of shape is refused before the semaphore | [download](src/tests/download_tests.rs#L18 "every_piece_arrives_whole_with_its_announcement") |
| MCU | commands framed byte for byte as `mt76_connac2_mcu_fill_message`; sequence numbers run 1 to 15 and skip 0 | [frame](src/tests/frame_tests.rs#L16 "a_unified_command_carries_its_cid_and_the_ack_option"), [seq](src/tests/mcu_tests.rs#L27 "sequence_numbers_run_one_to_fifteen_and_skip_zero") |
| DMA | grants are whole pages below 4 GiB; every access lies inside a grant | [grant](src/tests/grant_tests.rs#L12 "a_grant_is_whole_pages_and_below_four_gibibytes") |
| Scan and data | the scan hears the network through channel grants; data goes out sealed and comes in opened | [air](src/tests/air_tests.rs#L15 "the_scan_hears_the_network_through_channel_grants") |
| WPA2 | a join keys the chip and data flows both ways; a group rekey and a pairwise rekey install new keys | [crypt](src/tests/crypt_tests.rs#L27 "a_wpa2_join_keys_the_chip_and_data_goes_both_ways_through_it"), [rekey](src/tests/rekey_tests.rs#L20 "a_group_rekey_puts_the_new_key_in_the_chip_and_group_data_comes_up"), [ptk](src/tests/ptk_rekey_tests.rs#L40 "a_pairwise_rekey_puts_the_new_key_in_the_chip_after_message_4") |
| WPA3 | a WPA3-Personal join runs SAE and carries data; a wrong password never keys the link; PMF with the IGTK | [wpa3](src/tests/wpa3_tests.rs#L49 "a_wpa3_personal_join_runs_sae_and_carries_data"), [pmf](src/tests/pmf_tests.rs#L37 "an_sae_join_keys_the_chip_with_the_igtk_and_data_comes_up") |
| Key hygiene | no key is left in DMA memory or named on the console | [hygiene](src/tests/rekey_tests.rs#L55 "no_key_is_left_in_dma_memory_or_named_on_the_line") |
| Rates and power | frames to the AP take its basic rates; every rate is held to the world limit where the world allows | [rate](src/tests/rate_tests.rs#L26 "frames_to_the_access_point_take_its_basic_rates"), [power](src/tests/power_tests.rs#L33 "every_rate_is_held_to_the_world_limit_where_the_world_allows") |
| Serving | the link answers net.core alone; every console line is whole and names no address or network | [serve](src/tests/serve_tests.rs#L15 "the_link_answers_net_core_alone") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/mt7921_proofs/Cargo.toml
```

Run on 2026-12-21: 141 tests passed, 0 failed. The
[MT7921 page](../../docs/drivers/wifi/mt7921.md) records 140; a test was
added since. `real_package_tests.rs`
reads the pinned MT7922 files only when `NONOS_MT7921_PACKAGE` names a
directory holding them; without it the test reads nothing and claims nothing
([`src/tests/real_package_tests.rs`](src/tests/real_package_tests.rs#L22 "the_pinned_mt7922_files_bring_the_model_up")).

## Limits

Host-proven only: no boot on a card has run this driver. Chip interrupts,
power save, hardware scan, rate control, A-MPDU, CLC and SAR tables, 6 GHz
and the MT7925 are not covered ([MT7921](../../docs/drivers/wifi/mt7921.md)).

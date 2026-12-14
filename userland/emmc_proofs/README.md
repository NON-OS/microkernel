# emmc_proofs

Host proofs for the eMMC and SD card path of the SD host driver
(`capsule_driver_sdhci/src/emmc`, served as `driver.sdhci0`). The crate mounts
the driver tree with `#[path]` and runs its bring-up, block path and open path
against a register-level model of an SDHCI host with an eMMC device or an SD
card behind it ([`src/lib.rs:23`](src/lib.rs#L23 "emmc")). The broker calls go
through the AHCI proofs shim, which logs each one with the model state
([`Cargo.toml`](Cargo.toml)). No other crate depends on it; the fuzz target
`emmc_volume` in `fuzz/` builds on it.

## What it holds

| Path | Role |
|---|---|
| [`src/emmc/mod.rs`](src/emmc/mod.rs#L22 "disk") | the driver tree as the capsule builds it, with a register window that reaches the model |
| [`src/lib.rs:27`](src/lib.rs#L27 "kernel_inventory") | the kernel host lists `emmc.rs` and `sd_host.rs`, mounted to compare with the capsule table |
| [`src/kernel_wire/mod.rs`](src/kernel_wire/mod.rs#L24 "decode") | the kernel block wire client, mounted to hold both ends to one wire |
| [`src/model/host/mod.rs`](src/model/host/mod.rs#L25 "answer") | model SD host, written from the SD Host Controller Simplified Specification 3.00 |
| [`src/model/card.rs`](src/model/card.rs#L24 "St") | model eMMC device, written from JEDEC eMMC 5.1 |
| [`src/model/sd/card.rs`](src/model/sd/card.rs#L28 "READY_FOR_DATA") | model SD card, written from the SD Physical Layer Simplified Specification 9.10 |
| [`src/model/armed.rs`](src/model/armed.rs#L36 "DAT_BUSY") | a host left running ADMA2 by a driver that died |
| `src/*_tests.rs`, `src/card_tests/`, `src/open_proofs/` | the tests, one concern per file |

## What it proves

| Area | Property | Cite |
|---|---|---|
| Command words | Command and Transfer Mode for every command match values from the specifications | [cmd](src/cmd_tests.rs#L25 "every_command_carries_its_response_type_checks_and_data_flag") |
| Card registers | OCR, CID, CSD, EXT_CSD and R1 decode from hand-laid JEDEC values | [registers](src/register_tests.rs#L26 "ocr_ready_and_access_mode") |
| Clock and voltage | identification at 400 kHz or less, High Speed at 52 MHz or less, never above target | [clock](src/clock_tests.rs#L38 "version_3_identification_clock"), [voltage](src/voltage_tests.rs#L29 "host_ocr_from_capabilities") |
| ADMA2 | one sector is one descriptor with End; buffers split at 32 KiB; tables refused for length, alignment or reach | [adma](src/adma_tests.rs#L44 "one_sector_is_one_transfer_descriptor_with_end") |
| Bring-up | the command order and the end state of voltage, clock, width and timing, with each fallback | [bring up](src/bring_up_tests.rs#L36 "a_gemini_lake_host_brings_its_emmc_to_eight_bit_high_speed") |
| Block I/O | writes read back at every size; nothing outside the disk or the buffer is asked of the card | [io](src/io_tests.rs#L37 "writes_read_back_at_every_size") |
| Faults | a data CRC error fails one read and the next one works, inside the 5 s kernel reply wait | [fault](src/fault_tests.rs#L29 "a_data_crc_error_fails_one_read_and_the_next_one_works") |
| Dead clock | a clock that cannot be read has passed every deadline | [deadline](src/deadline_tests.rs#L48 "a_dead_clock_has_passed_every_deadline") |
| Open path | Bus Master goes on only after a host left running ADMA2 is reset; a short DMA grant is refused | [open](src/open_proofs/open_tests.rs#L46 "a_host_left_running_adma_is_reset_before_bus_master_goes_on"), [short grant](src/open_proofs/short_grant_tests.rs#L30 "a_grant_short_of_the_region_asked_is_refused_without_bus_master") |
| DMA width | a host without 64-bit addressing has its regions below 4 GiB | [dma32](src/open_proofs/dma32_tests.rs#L36 "a_host_without_64_bit_addressing_has_its_regions_below_4_gib") |
| SD cards | a high-capacity card comes up on four lines; a card past 2 TB and a lying card are refused | [sd](src/card_tests/sd/bring_up.rs#L25 "a_high_capacity_card_comes_up_on_four_lines"), [refused](src/card_tests/sd/refused.rs#L24 "a_card_past_two_terabytes_is_refused") |
| Removable slot | a card swapped between requests is never written as the old one | [swap](src/card_tests/slot/swap.rs#L24 "a_card_swapped_between_requests_is_never_written_as_the_old_one") |
| Start list | the kernel starts the capsule for exactly the hosts the capsule takes | [start list](src/start_list_tests.rs#L28 "the_kernel_starts_the_capsule_for_every_host_it_serves") |
| Block wire | capsule and kernel client frame the same wire; a READ or WRITE run is taken only inside the disk and one buffer | [wire](src/kernel_wire/tests.rs#L26 "both_ends_frame_the_same_wire"), [sweep](src/wire_rw_sweep_tests.rs#L29 "a_run_is_taken_only_inside_the_disk_and_one_buffer") |

The fuzz target `emmc_volume` feeds any bytes as host registers and card data;
the bring-up must not panic or hang
([`fuzz/fuzz_targets/emmc_volume.rs`](fuzz/fuzz_targets/emmc_volume.rs)).

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/emmc_proofs/Cargo.toml
```

Run on 2026-12-14: 146 tests passed, 0 failed. The
[SD and eMMC page](../../docs/drivers/storage/sd-and-emmc.md) still gives 90.

## Limits

The models are written from the specifications, not measured from a part;
the eMMC and SD model comments mark some behaviour as recalled and
unverified ([`src/card_tests/sd/hostile.rs`](src/card_tests/sd/hostile.rs#L19 "a_csd_version_against_the_cards_addressing_is_refused")).
eMMC has not been tested on hardware in this release, and no QEMU target
attaches an SD host ([SD and eMMC](../../docs/drivers/storage/sd-and-emmc.md)).

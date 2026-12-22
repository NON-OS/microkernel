# nonos_bt_rtl_proofs

Host proofs for [`nonos_bt_rtl`](../nonos_bt_rtl/README.md), the Realtek
RTL8821C Bluetooth patch loader that `capsule_driver_bt_usb` runs before
standard bring-up. The tests feed the loader the real linux-firmware files
the capsule embeds, held to their SHA-256 pins, and run it against a modelled
RTL8821C ROM that checks every fragment as it comes
([`Cargo.toml`](Cargo.toml)). The embedded-file module of the capsule is
mounted with `#[path]`, and every module is test-only
([`src/lib.rs:11`](src/lib.rs#L11 "firmware")). No other crate depends on it.

## What it holds

| Path | Role |
|---|---|
| [`src/fixture.rs`](src/fixture.rs#L15 "FW_VERSION") | what each ROM version must be sent, written from the file header as a hex dump reads it, not from the parser |
| [`src/model/mod.rs`](src/model/mod.rs#L10 "answer") | a modelled RTL8821C on USB, as `btrtl.c` describes it |
| [`src/model/answer.rs`](src/model/answer.rs#L17 "INVALID") | the ROM side: fragments counted 0 to 0x7f then from 1; a wrong index, size or a fragment after the last is refused |
| [`src/model/transport.rs`](src/model/transport.rs#L11 "Transport"), [`wire.rs`](src/model/wire.rs#L14 "Rtl") | the model as the host core transport, one Command Complete per command |

## What it proves

| File | Property | Cite |
|---|---|---|
| `pin_tests.rs` | the embedded files are the pinned linux-firmware files, and the licence travels with them | [pins](src/pin_tests.rs#L27 "the_embedded_files_are_the_pinned_ones") |
| `ids_tests.rs` | only a Realtek USB id is asked anything; a controller of another vendor is sent nothing | [ids](src/ids_tests.rs#L14 "the_rtl8821c_ids_are_realtek") |
| `patched_tests.rs` | a controller already running a patch gets no vendor command | [patched](src/patched_tests.rs#L15 "a_controller_running_a_patch_is_left_as_it_is") |
| `select_tests.rs` | each ROM version gets its own patch (chip id = ROM version + 1) | [select](src/select_tests.rs#L16 "each_rom_version_gets_its_own_patch") |
| `config_tests.rs` | the linux-firmware config is taken; a malformed one sends no fragment | [config](src/config_tests.rs#L15 "linux_firmwares_config_is_taken") |
| `fragment_tests.rs` | fragments are numbered 0 to 0x7f then wrap to 1, 252 octets each but the last | [fragments](src/fragment_tests.rs#L15 "the_numbering_wraps_from_0x7f_to_1") |
| `truncated_tests.rs` | a patch file cut anywhere is refused and sends no fragment | [truncated](src/truncated_tests.rs#L14 "a_file_cut_anywhere_is_refused") |
| `refuse_tests.rs` | a controller that answers wrongly stops the load at once | [refuse](src/refuse_tests.rs#L14 "a_rom_version_of_other_than_one_octet_stops_it") |
| `load_tests.rs` | the whole load patches the HP card for its ROM; a controller bound again is not patched twice | [load](src/load_tests.rs#L15 "the_hp_card_is_patched_for_its_rom") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/nonos_bt_rtl_proofs/Cargo.toml
```

Run on 2026-12-22: 41 tests passed, 0 failed. `project_walk_tests` holds
the extension section's walk to btrtl.c's steps.

The loader's parsers are also fuzzed: [`fuzz/`](fuzz/README.md) holds the
`rtl_firmware` target, run nightly from `fuzz/targets.json`.

## Limits

The ROM model follows Linux v6.12 `btrtl.c`, not a measured chip, and only
the RTL8821C is covered. A run on the controller of a real laptop is listed on
the [real-hardware checklist](../../docs/hardware/real-hardware-checklist.md).

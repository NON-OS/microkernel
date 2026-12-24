# nonos_aml fuzz

cargo-fuzz targets for the AML that capsule_acpi runs over firmware tables, in
[nonos_aml](../README.md): the definition block, the parser, the loader and the interpreter, with
region reads answered from the input; for the APEI error tables and records it reads; and for
firmware's answers to `_OSC` and to function 0 of a `_DSM`; for the hot-plug notify path; for a battery's `_BIX`, `_BIF` and `_BST`; for the buttons and the lid; for the backlight's `_BCL` and `_DOD`; and for the embedded controller's event queue
([`Cargo.toml:17`](Cargo.toml#L17 "AML"), [`Cargo.toml:33`](Cargo.toml#L33 "nonos_aml")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`aml`](fuzz_targets/aml.rs#L43 "fuzz_target!(") | A hostile DSDT or SSDT and hardware behind it: the table loads, every space is connected so each `_REG` runs, and every method is called. Nothing may panic; the interpreter budget (steps, depth, stack, allocation, time) must end each evaluation within the libFuzzer timeout and RSS limit. | nightly, seeded ([list](../../../fuzz/targets.json)) |
| [`apei`](fuzz_targets/apei.rs#L53 "fuzz_target!(") | Any bytes as the APEI tables and records firmware leaves capsule_acpi, through [`hest`](../src/apei/hest.rs#L55 "pub fn hest"), `bert`, [`parse_block`](../src/apei/block.rs#L56 "pub fn parse_block") and `record`: none panics; a HEST gives no more sources than it counts or than 256, of known types only, a GHES only for types 9 and 10; a BERT names a region only when its address and length are set ([`apei.rs:87`](fuzz_targets/apei.rs#L87 "the boot error region")); an error status block is taken exactly when its data length fits, its entries the bytes laid end to end at their places, at most 64 ([`apei.rs:98`](fuzz_targets/apei.rs#L98 "the entries at their places")). | nightly ([list](../../../fuzz/targets.json)) |
| [`osc_dsm`](fuzz_targets/osc_dsm.rs#L84 "fuzz_target!(") | Any answer firmware gives `_OSC` or function 0 of a `_DSM`, of any shape and up to 4 KiB, through [`offer_then_claim`](../src/platform/osc_claim.rs#L30 "pub fn offer_then_claim"), `negotiate`, [`offered_mask`](../src/platform/dsm_mask.rs#L28 "pub fn offered_mask") and `offers`: none panics; an `_OSC` calls firmware at most twice, the query flag first and a status of zero with the commit, keeps as many words as it sent and no capability bit not asked, claimed or offered ([`osc_dsm.rs:106`](fuzz_targets/osc_dsm.rs#L106 "granted")), and refuses a failed status; a mask offers nothing without bit 0 and reads no byte past the eighth ([`osc_dsm.rs:124`](fuzz_targets/osc_dsm.rs#L124 "the eighth")). | nightly ([list](../../../fuzz/targets.json)) |
| [`hotplug`](fuzz_targets/hotplug.rs#L337 "fuzz_target!(") | Firmware the input writes, up to twelve devices with any of `_ADR`, `_STA`, `_EJ0`, `_LCK`, `_RMV`, `_DCK` and `_EJD`, each method answering an integer, a string, a package or never ending, notified with every value: [`check`](../src/hotplug/check.rs#L38 "pub fn check") looks below only on a bus or device check; [`targets`](../src/hotplug/targets.rs#L29 "pub fn targets") covers the notified device first, then devices below it only, each once and after its parent, never more than 256 ([`hotplug.rs:241`](fuzz_targets/hotplug.rs#L241 "what a check covers")); a fault or an answer of the wrong kind leaves a device neither present nor absent. The eject's firmware half, [`release`](../src/hotplug/sequence.rs#L33 "pub fn release"), with each step failing as the input says: nothing runs for a device neither ejectable nor removable, the unlock comes first and is undone when a later step fails ([`hotplug.rs:332`](fuzz_targets/hotplug.rs#L332 "locked again")), the undock before `_EJ0`, which runs at most once. | nightly ([list](../../../fuzz/targets.json)) |
| [`battery`](fuzz_targets/battery.rs#L133 "fuzz_target!(") | Any answer firmware gives a battery's `_BIX`, `_BIF` and `_BST`, a package of up to 32 integers of any width, strings, buffers or packages, or no package, through [`parse_bix`](../src/power/bix.rs#L25 "pub fn parse_bix"), [`parse_bif`](../src/power/info.rs#L44 "pub fn parse_bif"), [`parse_bst`](../src/power/status.rs#L55 "pub fn parse_bst") and the charge read from them: none panics; a field is read only from a 32-bit integer that is not 0xFFFFFFFF ([`battery.rs:121`](fuzz_targets/battery.rs#L121 "the integers firmware gave")), a string up to its NUL and never past 64 bytes; a short package, or a `_BST` with an unknown state word, reads as nothing; a `_BST` never charges and discharges at once ([`battery.rs:159`](fuzz_targets/battery.rs#L159 "charging and discharging at once")), a contradiction counted as may-discharge; the charge is never past 100 percent ([`battery.rs:167`](fuzz_targets/battery.rs#L167 "past 100 percent")) and the full capacity never zero. | nightly ([list](../../../fuzz/targets.json)) |
| [`buttons`](fuzz_targets/buttons.rs#L201 "fuzz_target!(") | Firmware the input writes, up to ten devices whose `_HID` and `_CID` name the power or sleep button, the lid, a battery, an adapter or ids that only look like them, each as an EISA integer or a string, and whose `_STA` and `_LID` answer an integer, a string, a package or never end: [`inventory`](../src/platform/inventory.rs#L40 "pub fn inventory") lists every device with the ids given; [`button_of`](../src/button/kind.rs#L36 "pub fn button_of") finds the button its ids name, power before sleep before lid, however the id was written ([`HardwareId::is`](../src/platform/ids.rs#L43 "pub fn is"); [`buttons.rs:221`](fuzz_targets/buttons.rs#L221 "the button its ids name")), and none for an id that only looks like one; `_STA` is read as answered, a fault reading as nothing there; [`lid_open`](../src/button/lid.rs#L22 "pub fn lid_open") reads open or closed only from an integer ([`buttons.rs:240`](fuzz_targets/buttons.rs#L240 "_LID as answered")). | nightly ([list](../../../fuzz/targets.json)) |
| [`backlight`](fuzz_targets/backlight.rs#L97 "fuzz_target!(") | Any answer firmware gives an output's `_BCL` and an adapter's `_DOD`, a package of up to 64 integers of any width, strings, buffers or packages, or no package, and every notice and level asked: [`parse_bcl`](../src/video/levels.rs#L41 "pub fn parse_bcl") keeps the percentages past its first two elements, at most 100, ascending and each once ([`backlight.rs:130`](fuzz_targets/backlight.rs#L130 "the levels, ascending, each once, at most 100")), and no levels read as nothing; [`parse_dod`](../src/video/dod.rs#L26 "pub fn parse_dod") every 32-bit integer in order ([`backlight.rs:109`](fuzz_targets/backlight.rs#L109 "_DOD keeps every 32-bit integer, in order")); [`step`](../src/video/step.rs#L45 "pub fn step") from any level, known or not, lands on a level the output has, up and down stopping at the ends and cycle wrapping to the bottom; [`nearest`](../src/video/step.rs#L58 "pub fn nearest") takes any percentage to the nearest level, the lower on a tie. | nightly ([list](../../../fuzz/targets.json)) |
| [`ec_events`](fuzz_targets/ec_events.rs#L136 "fuzz_target!(") | The EC's event queue under any burst and any EC, through [`drain`](../src/ec/drain.rs#L43 "pub fn drain"). An EC that answers as ACPI says, holding up to 300 events with the clock moving between passes as the input says: each pass takes at most 32 ([`ec_events.rs:105`](fuzz_targets/ec_events.rs#L105 "in one pass")), says there is more exactly when it stopped there with an event left, and the events come out in the order held, none dropped and none twice ([`ec_events.rs:110`](fuzz_targets/ec_events.rs#L110 "in order, none dropped, none twice")), every one unless the storm bound calls a flood. An EC whose every byte is the input's, some reads refused and its buffers stuck: no pass panics, takes more than 32, sleeps past its transactions' bounds, or says there is more past a flood or short of 32. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_aml/fuzz
python3 seed.py --out corpus/aml
cargo +nightly-2026-01-16 fuzz run aml -- -timeout=10 -rss_limit_mb=2048
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_aml` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"),
under the slug `userland-nonos_aml-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L18 "Seed") writes the DSDT and SSDT of the host, when
`/sys/firmware/acpi/tables` exposes them, then a few hand-built method bodies in a good header; CI
seeds the target with it. The timeout and RSS limit come from the comment in
[`Cargo.toml:20`](Cargo.toml#L20 "timeout"). The corpus stays out of the tree (`.gitignore` line 2,
`corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.

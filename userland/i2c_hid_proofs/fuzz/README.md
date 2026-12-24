# i2c_hid_proofs fuzz

cargo-fuzz targets for the frames in the inbox of the i2c-HID driver and for the report descriptor
walks, report decoders, multitouch path and gesture engine of the i2c-HID and SPI-HID drivers,
mounted by [i2c_hid_proofs](../README.md) ([`Cargo.toml:18`](Cargo.toml#L18 "HID report descriptor"),
[`lib.rs:40`](../src/lib.rs#L40 "hid"), [`lib.rs:48`](../src/lib.rs#L48 "protocol")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`i2c_hid_wire`](fuzz_targets/i2c_hid_wire.rs#L49 "assert") | Any bytes as a frame in the inbox: a frame is taken only with the magic and version of the wire and a payload length that fits in the bytes after the header, its body exactly that many bytes; a frame refused is answered under the op and request id it names, or zeros when it is too short to name them; what any receive count leaves is never past the buffer, and none when it is negative. | nightly ([list](../../../fuzz/targets.json)) |
| [`touch_gesture`](fuzz_targets/touch_gesture.rs#L81 "assert") | Any bytes as a stream of touch frames through the gesture engine both touchpad drivers compile, any coordinates, pad size, contacts, tips, presses and confidence: no frame panics it; none moves the cursor past the motion cap or scrolls more notches than the pad is tall in notches; every press is released once, so the clicks it posts stay paired; no two-finger tap clicks while the clickpad button is held or changes. Passes with no frame between them tick the driver's `PadQuiet`: a held click is let go only once 300 ms have gone unheard, and never stays held past that. | nightly ([list](../../../fuzz/targets.json)) |
| [`multitouch_frames`](fuzz_targets/multitouch_frames.rs#L101 "assert_eq") | Any bytes as a multitouch device, a built digitizer of one to ten fingers or any descriptor, and the reports it sends, through the layout, frame assembler and first-finger pick: a frame naming its Contact Count holds exactly that many fingers up to the ten slots; on a digitizer whose fingers share one range none lies outside it; a screen presses and moves inside the absolute range, a press only with nothing held, a move or release only while held; a held finger unheard for [`SILENT_MS`](../../capsule_driver_i2c_hid/src/hid/report_desc/multitouch/screen.rs#L30 "SILENT_MS") of serving passes, a length byte of F0h or more being one with no report, is let go and never sooner; the first finger is down exactly when one is; the frames of a pad drive the gesture engine, held to the motion cap and to presses that pair, with no click inside one. | nightly ([list](../../../fuzz/targets.json)) |
| [`hid_report_desc`](fuzz_targets/hid_report_desc.rs#L51 "assert") | Any bytes as a descriptor, then a report: neither walk panics; every field a layout places is at most 32 bits and ends inside the 16 KiB report limit; a decoded touch stays inside its logical range; the mouse decoder takes any report. | nightly, seeded ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/i2c_hid_proofs/fuzz
python3 seed.py --out corpus/hid_report_desc
cargo +nightly-2026-01-16 fuzz run hid_report_desc corpus/hid_report_desc
cargo +nightly-2026-01-16 fuzz run i2c_hid_wire
cargo +nightly-2026-01-16 fuzz run touch_gesture
cargo +nightly-2026-01-16 fuzz run multitouch_frames
```

CI names each target in `fuzz/targets.json` as crate `userland/i2c_hid_proofs`;
`hid_report_desc` has `seed: true` so [`seed.py`](seed.py#L56 "SEEDS") fills the corpus before the first run;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from the list. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs them through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run").

## Seeds and corpus

Three seeds, written out in `seed.py` from HID 1.11 items: a boot mouse, a one-finger pad, and the
same pad after a padding field that puts X and Y at the report limit
([`seed.py:38`](seed.py#L38 "def pad"),
[`limits.rs:43`](../../capsule_driver_i2c_hid/src/hid/report_desc/parse/limits.rs#L43 "MAX_REPORT_BITS")).
`i2c_hid_wire` has no seeds and starts empty. The corpus libFuzzer grows is kept out of the tree by
[`.gitignore`](.gitignore#L2 "corpus").

## Limits

- `hid_report_desc` run for 240 s on 2026-12-20 from the seeds, about 6.9 million inputs, no failure. With the
  report limit raised eightfold as a planted fault, the seeded run failed in under 180 s; without
  seeds it did not.
- `i2c_hid_wire` run for 300 s on 2026-12-23, about 71 million inputs, no failure. With the
  version check dropped as a planted fault, it failed within 2 s.
- `touch_gesture` run for 300 s on 2026-12-23, about 11.7 million inputs, no failure. With a posted
  press no longer ending a tap as a planted fault, it failed within 2 s; with it no longer ending
  a two-finger tap, within 3 s.
  With the touchpad's silent passes added, run for 300 s on 2026-12-24, about 10.9 million
  inputs, no failure. Three planted faults in `state/quiet.rs`, the click let go at 301 ms
  rather than 300, a report no longer restarting the silence, and the click never let go,
  each failed within seconds. Not resetting the start when no click is held is not caught:
  a press only comes with a report, which restarts it anyway.
- `multitouch_frames` run for 300 s on 2026-12-23, about 8.9 million inputs, no failure. Two
  planted faults, a frame stopping one finger short of the slots and the first-finger pick
  counting a contact too many, each failed within 3 s. With a posted press no longer ending a
  tap, the frames of a pad did not find it within 300 s; `touch_gesture` does within 2 s.
  With the silent passes added, run for 300 s on 2026-12-24, about 3.3 million inputs, no
  failure. Two planted faults, the finger let go 32 ms short of the silence and never let go,
  each failed within seconds.

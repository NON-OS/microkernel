# usb_proofs fuzz

cargo-fuzz targets for the frames in the inbox of driver.usb_hid0, for the bit reader its report
decoders read fields with, for the contacts its touchscreens and pens hold, for what
driver.xhci0 answers it with, and for the configuration
descriptor a USB device answers with, walked by the USB HID driver for the HID interrupt IN
endpoints it binds
([`parse.rs:33`](../../capsule_driver_usb_hid/src/descriptors/parse.rs#L33 "hid_bindings")), as
[usb_proofs](../README.md) mounts it ([`Cargo.toml:31`](Cargo.toml#L31 "usb_proofs"),
[`lib.rs:8`](../src/lib.rs#L8 "descriptors")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`usb_hid_wire`](fuzz_targets/usb_hid_wire.rs#L45 "assert") | Any bytes as a frame in the inbox: a frame is taken only with the magic and version of the wire and a payload length that names exactly the bytes after the header, its body that tail; a frame refused is answered under the op, flags and request id it names, or zeros when it is too short to name them. | nightly ([list](../../../fuzz/targets.json)) |
| [`usb_hid_bits`](fuzz_targets/usb_hid_bits.rs#L64 "assert") | Any bytes as a report body and a field, held to a model that reads the bytes under the field as one little-endian word: a field of 1 to 32 bits is read exactly when it ends inside the body, sign extended when its range goes below zero; a field the layout lacks is never set; an ID splits off only when the interface numbers its reports; a run of slots inside the 2048-bit report bound holds a value exactly when one slot reads it. | nightly ([list](../../../fuzz/targets.json)) |
| [`usb_hid_xhci`](fuzz_targets/usb_hid_xhci.rs#L78 "assert_eq") | Any bytes as what driver.xhci0 answers, through the call of the driver and its interrupt IN, control and port status reads: a reply is taken only with the magic and version of the wire; a read hands out only a count its data length covers and its output holds, and those bytes after the count; a failed send is that, anything else a bad response. Each read is driven with an output no longer than its reply holds, as every caller passes. | nightly ([list](../../../fuzz/targets.json)) |
| [`usb_hid_config`](fuzz_targets/usb_hid_config.rs#L43 "assert") | Any bytes as a configuration descriptor: the walk never panics; a configuration it accepts names its own total length within the bytes; it binds at most [`MAX_HID_BINDINGS`](../../capsule_driver_usb_hid/src/protocol/limits.rs#L25 "MAX_HID_BINDINGS") endpoints, each an interrupt IN endpoint other than endpoint 0 with a polling interval, a packet size of at most 2047 bytes and an endpoint record of that address in the bytes. The total length, the configuration value and the hub test answer only with a configuration header and read nothing past the bytes. | nightly ([list](../../../fuzz/targets.json)) |
| [`usb_hid_digitizer`](fuzz_targets/usb_hid_digitizer.rs#L77 "assert_eq") | Any stream of reports and silences through a touchscreen, a pen, QEMU's tablet or a descriptor of the input's own, ticked as the poll loop ticks it: a button goes down only when up and up only when down; a tick with no report moves no button but a digitizer's lift, never sooner than [`SILENT_MS`](../../capsule_driver_usb_hid/src/hid/tablet.rs#L45 "SILENT_MS") after the last report the pointer took; a digitizer unheard that long holds nothing down; a pointer with no tip or in-range bit never times out; when the device goes every button is up. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/usb_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run usb_hid_wire
cargo +nightly-2026-01-16 fuzz run usb_hid_config
cargo +nightly-2026-01-16 fuzz run usb_hid_bits
cargo +nightly-2026-01-16 fuzz run usb_hid_xhci
cargo +nightly-2026-01-16 fuzz run usb_hid_digitizer
```

CI names the target in `fuzz/targets.json` as crate `userland/usb_proofs` plus each target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L114 "does not name") fails when a `[[bin]]`
here is missing from the list. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L17 "cron")
runs them through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run").

## Seeds and corpus

No seed script and no committed corpus: libFuzzer reaches accepted configurations with HID
endpoints from an empty corpus, and `.gitignore` keeps the corpus out of the tree.

## Limits

- `usb_hid_config` run for 120 s on 2026-12-22, about 14 million inputs, no failure. With the check that refuses a
  polling interval of zero taken out as a planted fault, the run failed within 150 s.
  With the header reads held to it, run for 300 s on 2026-12-24, about 38 million inputs, no
  failure; with the bound on a record's length taken out of the hub test as a planted fault, it
  failed within 2 s.
- `usb_hid_wire` run for 300 s on 2026-12-23, about 77 million inputs, no failure. With a payload
  length shorter than the bytes after the header let through as a planted fault, it failed
  within 150 s.
- `usb_hid_bits` run for 300 s on 2026-12-23, about 31 million inputs, no failure. Two planted
  faults, bits read most significant first and the first slot of a run skipped, each failed within
  2 s. Runs of slots are driven only inside the report bound the walk keeps
  ([`limits.rs:47`](../../hid_decode/src/report/limits.rs#L47 "USUAL_REPORT_BITS")).
- `usb_hid_xhci` run for 300 s on 2026-12-23, about 47 million inputs, no failure. Two planted
  faults, the version of a reply left unread and the count of an interrupt IN read bounded
  without its prefix, each failed within 2 s. `usb_hid_xhci_model.rs` holds the model it is held
  to.
- `usb_hid_digitizer` run for 300 s on 2026-12-24, about 8.4 million inputs, no failure. Two
  planted faults, the lift let go 8 ms short of the silence and the lift never let go, each
  failed within seconds. Which reports reach the pointer is known exactly for the touchscreen
  and the pen; for a descriptor of the input's own only the upper bound on the silence holds.
- The report descriptor walk is fuzzed by [input_proofs](../../input_proofs/fuzz/README.md); the
  enumeration and the interrupt polling are covered by the tests of the proof crate.

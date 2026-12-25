# usb_msc_proofs fuzz

cargo-fuzz targets for the frames in the inbox of driver.usb_msc0 and for the readers of device and
xHCI answers in the USB mass-storage driver, mounted by [usb_msc_proofs](../README.md) from
capsule_driver_usb_msc, with the UAS status reader of nonos_uas ([`Cargo.toml:17`](Cargo.toml#L17 "mass-storage"),
[`lib.rs:24`](../src/lib.rs#L24 "capsule_driver_usb_msc"),
[`Cargo.toml:31`](Cargo.toml#L31 "nonos_uas")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`usb_msc_wire`](fuzz_targets/usb_msc_wire.rs#L45 "assert") | Any bytes as a frame in the inbox: a frame is taken only with the magic and version of the wire and a payload length that names exactly the bytes after the header, its body that tail; a frame refused is answered under the op, flags and request id it names, or zeros when it is too short to name them. | nightly ([list](../../../fuzz/targets.json)) |
| [`usb_msc_xhci`](fuzz_targets/usb_msc_xhci.rs#L54 "assert") | Any bytes as a reply of driver.xhci0: taken only when the count received lies in the buffer and holds the magic, the id asked and a payload of at least its status that fits; its data length is the payload after a status of 0, any other status comes up as it came, anything else is the I/O error; the bytes moved and the data carried are the count at the data offset, the data copied only when the count fits the copy and the reply. | nightly ([list](../../../fuzz/targets.json)) |
| [`usb_msc_pull`](fuzz_targets/usb_msc_pull.rs#L72 "assert") | Any bytes as what befalls a bound stick through the shipping server on the scripted stick (feature `harness`): the kernel's writes, flushes and reads, a write error, the stick pulled out part way through a request, plugged back in, and passes with no request. Once a stick is pulled out holding writes no flush put down, no write or flush is answered done again; serving never ends for writes not flushed when none were done since a flush. | nightly ([list](../../../fuzz/targets.json)) |
| [`usb_msc`](fuzz_targets/usb_msc.rs#L42 "assert") | No reader panics; a configuration binds 1 to `MAX_BINDINGS` interfaces with IN and OUT bulk endpoints and bursts at most 15; a CSW passes only when it echoes the tag; READ CAPACITY(16) never wraps; an xHCI reply names no data past what came or the buffer. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/usb_msc_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run usb_msc
cargo +nightly-2026-01-16 fuzz run usb_msc_pull
cargo +nightly-2026-01-16 fuzz run usb_msc_wire
cargo +nightly-2026-01-16 fuzz run usb_msc_xhci
```

CI names each target in `fuzz/targets.json` as crate `userland/usb_msc_proofs` plus each target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"),
under the slug `userland-usb_msc_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

`corpus/usb_msc/` holds the 43 configurations of `../src/hostile_configs.rs`
as `hostile-*` inputs, each four zero knob bytes and then the
configuration. `../src/hostile_config_tests.rs` fails when one is stale, and
`NONOS_CORPUS=write` writes them. With them one pass of the corpus reaches
193 edges, where an empty start reaches 19 (cargo-fuzz 0.13.2). Anything
else libFuzzer grows under `corpus/` stays out of the tree (`.gitignore`).
A 300 s run from that corpus made 36,854,124 runs with no failure.

## Limits

- `usb_msc` run for 300 s on 2026-12-23, about 38 million inputs, no failure. With the bytes a
  passed CSW moved rounded down to even as a planted fault, it failed within 3 s; a target checks
  only what its assertions name.
- `usb_msc_wire` run for 300 s on 2026-12-23, about 76 million inputs, no failure. With a payload
  length shorter than the bytes after the header let through as a planted fault, it failed within
  3 s.
- `usb_msc_xhci` run for 300 s on 2026-12-23, about 63 million inputs, no failure. Two planted
  faults, a reply to another request taken and the data prefix left out of the bound, each failed
  within 3 s.
- `usb_msc_pull` run for 300 s on 2026-12-24, about 190 thousand inputs, no failure: each input
  drives the whole server, so it runs slowly. Four planted faults each failed within 120 s: a
  write done no longer marked, a flush done no longer clearing it, a let-go no longer ending
  serving for it, and a write that failed counted as done. The scripted controller does not fail
  the old slot of a stick plugged back in, so a stick is plugged back only once a request has
  seen it out; a real one fails that slot, and the driver lets it go on its port.

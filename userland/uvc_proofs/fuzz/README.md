# uvc_proofs fuzz

cargo-fuzz targets for what a UVC camera sends the driver: its configuration descriptors, its
answer to the probe control, and the payloads of its stream, read by
[nonos_uvc](../../nonos_uvc/src/lib.rs#L42 "camera")
([`Cargo.toml:17`](Cargo.toml#L17 "UVC descriptor walk")); and for the camera wire of
capsule_driver_uvc, mounted by its path
([`uvc_wire.rs:27`](fuzz_targets/uvc_wire.rs#L27 "capsule_driver_uvc")), and its OPEN listing as
[uvc_proofs](../README.md) mounts it.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`uvc_wire`](fuzz_targets/uvc_wire.rs#L43 "assert") | Any bytes as a request and as the status and data of a reply: a request is taken only with the magic and version of the wire and a payload length that fits in the bytes after the header, its body exactly that many bytes; a reply decodes back as the op and id it answers, its body the status and as much of the data as one chunk and its header carry. | nightly ([list](../../../fuzz/targets.json)) |
| [`uvc_stream`](fuzz_targets/uvc_stream.rs#L58 "assert") | Any bytes as descriptors, a probe answer and payloads: the walk and the probe read never panic; a frame bound taken is within the heap cap and what the agreed frame size can hold; the assembler, held to that bound or 512 bytes, hands out no frame past it and never holds more than twice it. | nightly ([list](../../../fuzz/targets.json)) |
| [`uvc_camera`](fuzz_targets/uvc_camera.rs#L128 "fuzz_target!(") | Any bytes as a configuration, as they are or built from ops that add formats, frames, alternate settings, endpoints, any descriptor and repeats: a camera taken has a format, every format an index past 0, every alternate setting past 0 an isochronous IN endpoint whose interval carries what its wMaxPacketSize says within USB's bounds; the OPEN listing ([`listing.rs`](../../capsule_driver_uvc/src/listing.rs#L26 "listing")) fits one reply, names at most 255 formats and reads back as the camera's ids and formats in order with their first 255 frames, stopping short only at 255 or when the next would not fit. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/uvc_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run uvc_stream
cargo +nightly-2026-01-16 fuzz run uvc_wire
cargo +nightly-2026-01-16 fuzz run uvc_camera
```

CI names each target in `fuzz/targets.json` as crate `userland/uvc_proofs` plus its target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from the list. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs them through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run").

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty, and `.gitignore` keeps the corpus
out of the tree. The assembler is held to at most 512 bytes so one input, at most 4096 bytes as
libFuzzer runs, can carry a frame past its bound
([`push.rs:23`](../../nonos_uvc/src/push.rs#L23 "push")).

## Limits

- `uvc_stream` run for 180 s on 2026-12-21, about 14 million inputs, no failure. With the assembler let take
  64 bytes past its bound as a planted fault, the run failed within 180 s.
- `uvc_wire` run for 300 s on 2026-12-23, about 72 million inputs, no failure. With the body of a
  request cut one byte short as a planted fault, it failed within 1 s.
- `uvc_camera` run for 300 s on 2026-12-24 from an empty corpus, about 3 million inputs, no
  failure. Two planted faults, the listing's format count let wrap past 255 and an endpoint of
  the reserved fourth transaction taken, each failed within seconds; the first, found in about
  1,500 inputs, is found only through the built configurations, not through raw bytes in 120 s.
- The rest of the capsule side (isochronous batches, the capture gate) is not fuzzed here; the
  proof crate tests it against a modelled webcam.

# uvc_proofs fuzz

cargo-fuzz target for what a UVC camera sends the driver: its configuration descriptors, its
answer to the probe control, and the payloads of its stream, read by
[nonos_uvc](../../nonos_uvc/src/lib.rs#L42 "camera")
([`Cargo.toml:17`](Cargo.toml#L17 "UVC descriptor walk")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`uvc_stream`](fuzz_targets/uvc_stream.rs#L58 "assert") | Any bytes as descriptors, a probe answer and payloads: the walk and the probe read never panic; a frame bound taken is within the heap cap and what the agreed frame size can hold; the assembler, held to that bound or 512 bytes, hands out no frame past it and never holds more than twice it. | nightly ([list](../../../fuzz/targets.json#L342 "uvc_stream")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/uvc_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run uvc_stream
```

CI names the target in `fuzz/targets.json` as crate `userland/uvc_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from the list. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs it through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run").

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty, and `.gitignore` keeps the corpus
out of the tree. The assembler is held to at most 512 bytes so one input, at most 4096 bytes as
libFuzzer runs, can carry a frame past its bound
([`push.rs:23`](../../nonos_uvc/src/push.rs#L23 "push")).

## Limits

- Run for 180 s on 2026-12-21, about 14 million inputs, no failure. With the assembler let take
  64 bytes past its bound as a planted fault, the run failed within 180 s.
- The capsule side (isochronous batches, the IPC wire, the capture gate) is not fuzzed here; the
  proof crate tests it against a modelled webcam.

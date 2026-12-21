# fido_proofs fuzz

cargo-fuzz targets for the reports a FIDO2 key sends on its channel and for the reader of its
GetInfo answer and the CBOR items under it, mounted by [fido_proofs](../README.md) from the driver
([`Cargo.toml:17`](Cargo.toml#L17 "GetInfo"), [`lib.rs:12`](../src/lib.rs#L12 "getinfo")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`ctaphid_stream`](fuzz_targets/ctaphid_stream.rs#L79 "assert_eq") | Any bytes as the reports a key sends on one channel: the assembler never panics and hears what a plain model of CTAPHID framing hears from the same reports, a whole message of the length its opening names and never past `MESSAGE_MAX`, a keepalive, an error with its code, or a broken message for a report out of sequence; an error ends the stream. | nightly ([list](../../../fuzz/targets.json)) |
| [`fido_getinfo`](fuzz_targets/fido_getinfo.rs#L36 "assert") | Any bytes as a GetInfo answer: the reader never panics; the item length it finds lies inside the bytes; it reads only an answer whose status is success; it keeps at most `MAX_VERSIONS` names, each a slice of the input. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/fido_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run ctaphid_stream
cargo +nightly-2026-01-16 fuzz run fido_getinfo
```

CI names the target in `fuzz/targets.json` as crate `userland/fido_proofs` plus each target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs it through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes
unless the entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes").

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree. The nesting the reader follows is bounded by `DEPTH`
([`cbor/item.rs:26`](../../capsule_driver_fido/src/cbor/item.rs#L26 "DEPTH")), so a deep input ends
at that bound.

## Limits

- Run for 120 s on 2026-12-20, about 19 million inputs, no failure; a target checks only what its
  assertions name.
- `ctaphid_stream` run for 300 s on 2026-12-21, about 9.6 million inputs, no failure. With the
  sequence a continuation must carry held instead of stepped as a planted fault, it failed within
  150 s.
- The channel allocation and the job around the assembler are not fuzzed here; the frame sweep
  and job tests of the proof crate cover them.

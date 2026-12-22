# power_proofs fuzz

cargo-fuzz target for the frames capsule_power reads and writes, through the
modules power_proofs mounts from it and from the shell's power-off client
([`Cargo.toml:17`](Cargo.toml#L17 "frames"),
[`Cargo.toml:31`](Cargo.toml#L31 "power_proofs")); see [power_proofs](../README.md).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`power_frames`](fuzz_targets/power_frames.rs#L58 "assert") | Any bytes as a `power` request or a `power.off` frame, often framed with a magic or cut to 20 octets, and as the answer the shell reads: nothing panics; a request read keeps its header and the payload its length names, and a refusal of one is a known status; a reply written reads back with the request's op, flags, id and status; only the shell's own frame ([`shells`](fuzz_targets/power_frames.rs#L40 "shells")) is a well formed power-off, and only it from the shell powers off; a refusal echoes the header cut or zero-padded to 20 octets, and the shell hears it as refused only when it answers the request it sent; shutdown is the shell's alone and reboot the shell's and the installers' alone. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/power_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run power_frames
```

CI names each target in `fuzz/targets.json` as crate `userland/power_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"), under the slug
`userland-power_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run under cargo-fuzz for this page. On 2026-12-22 a plain build, with no
  coverage instrumentation, ran 97,129,502 inputs in 121 s without a failure: a
  smoke run, not a fuzzing campaign. The same build, with the flags of a
  power-off frame left unchecked, failed within two minutes. A target checks
  only what its assertions name.
- The frames only: who sent a request is told by the kernel, which this
  target stands in for with fuzz bits, and nothing here powers off.

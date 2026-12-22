# nonos_bt_smp_proofs fuzz

cargo-fuzz target for Security Manager pairing, in
nonos_bt_smp ([`Cargo.toml:17`](Cargo.toml#L17 "Security Manager"),
[`Cargo.toml:31`](Cargo.toml#L31 "nonos_bt_smp")); see [nonos_bt_smp_proofs](../README.md).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`smp`](fuzz_targets/smp.rs#L64 "assert") | Any responder PDUs: one that reads frames back to the same octets, and Pairing parameters that read write back the same six; an initiator fed each in turn never panics, sends only PDUs that read, and once finished stays finished and sends nothing more. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_bt_smp_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run smp
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_bt_smp_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"), under the slug
`userland-nonos_bt_smp_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run under cargo-fuzz for this page. On 2026-12-22 a plain debug build, with no
  coverage instrumentation, ran 43,232 inputs in 120 s without a failure; each input
  draws a P-256 key pair, which bounds the rate. A smoke run, not a fuzzing
  campaign. Random responders never pass the confirm and DHKey checks, so the
  later states are reached only as far as a refusal; a target checks only what its
  assertions name.

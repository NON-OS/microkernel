# hda_proofs fuzz

cargo-fuzz target for the HDA driver's output planning
([`Cargo.toml:17`](Cargo.toml#L17 "output planning")): the target mounts
the driver's pure codec modules, from the pin configuration to the route
search, by path ([`codec_plan.rs:30`](fuzz_targets/codec_plan.rs#L30 "codec")),
so it fuzzes the code the driver runs on what its walk read from a codec;
see [hda_proofs](../README.md).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`codec_plan`](fuzz_targets/codec_plan.rs#L57 "assert") | Any codec description, built by [`codec`](fuzz_targets/codec_plan_model.rs#L30 "codec") with pins, mixers, selectors and DACs common and connections that name the codec's own widgets: `plan` never panics and gives the same answer twice; every route runs from an analog output pin of its output's kind to an analog DAC that plays 48 kHz 16-bit, through mixers and selectors only, each hop the input its widget's list names at that index, no widget twice, within the input amps the verb can name; outputs come speakers, then headphones, then line outs, each pin once, with presence sensing exactly where the pin and its configuration allow it; two routes through one selector pass the same input; a codec called display-only has output pins, all of them digital. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/hda_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run codec_plan
```

CI names each target in `fuzz/targets.json` as crate `userland/hda_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"), under the slug
`userland-hda_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run under cargo-fuzz for this page. On 2026-12-22 a plain build, with no
  coverage instrumentation, ran 58,147,412 inputs in 121 s without a failure: a
  smoke run, not a fuzzing campaign. The same build, with the search taking
  any DAC, failed within two minutes; with selectors free to pass two inputs
  at once it ran 55,275,012 inputs without finding the two routes that show
  it, which the guided runs are for. A target checks only what its
  assertions name.
- The walk that reads a codec over the CORB and RIRB is not here, nor the
  verbs `program` sends: only what is planned from the description.

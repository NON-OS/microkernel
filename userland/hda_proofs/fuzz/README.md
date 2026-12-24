# hda_proofs fuzz

cargo-fuzz target for the HDA driver's output planning
([`Cargo.toml:17`](Cargo.toml#L17 "output planning")): the target mounts
the driver's pure codec modules, from the pin configuration to the route
search, by path ([`codec_plan.rs:30`](fuzz_targets/codec_plan.rs#L30 "codec")),
so it fuzzes the code the driver runs on what its walk read from a codec;
see [hda_proofs](../README.md). A second target runs the walk itself on any
answers a codec gives, and a third the headphone jack's reads and switches.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`codec_plan`](fuzz_targets/codec_plan.rs#L57 "assert") | Any codec description, built by [`codec`](fuzz_targets/codec_plan_model.rs#L30 "codec") with pins, mixers, selectors and DACs common and connections that name the codec's own widgets: `plan` never panics and gives the same answer twice; every route runs from an analog output pin of its output's kind to an analog DAC that plays 48 kHz 16-bit, through mixers and selectors only, each hop the input its widget's list names at that index, no widget twice, within the input amps the verb can name; outputs come speakers, then headphones, then line outs, each pin once, with presence sensing exactly where the pin and its configuration allow it; two routes through one selector pass the same input; a codec called display-only has output pins, all of them digital. | nightly ([list](../../../fuzz/targets.json)) |
| [`codec_walk`](fuzz_targets/codec_walk.rs#L140 "fuzz_target!(") | Any answers to the verbs [`walk`](../../capsule_driver_hda/src/controller/codec/walk.rs#L48 "MAX_WIDGETS") sends, given in turn until they run out or over again for ever: nothing panics; the walk ends within a fixed number of verbs ([`codec_walk.rs:146`](fuzz_targets/codec_walk.rs#L146 "verbs")) and asks about no more widgets than it keeps ([`codec_walk.rs:149`](fuzz_targets/codec_walk.rs#L149 "widgets asked about")); the function group and every widget sit at a node a verb can name, widgets in the order the codec numbered them; each connection list is the answers expanded as HDA 1.0a 7.3.3.3 reads them ([`expand`](fuzz_targets/codec_walk_model.rs#L38 "fn expand")), cut at what the driver keeps; a pin's configuration, a converter's formats and each amp are the codec's own answers, or the function group's where the widget does not override them ([`as_read`](fuzz_targets/codec_walk.rs#L111 "fn as_read")); `plan` gives the same answer twice. | nightly ([list](../../../fuzz/targets.json)) |
| [`jack_follow`](fuzz_targets/jack_follow.rs#L96 "fuzz_target!(") | Any codec planned by `plan`, then any run of serving passes, time, unsolicited responses and any answer or none to each verb, through the driver's own [`jack`](../../capsule_driver_hda/src/controller/codec/jack.rs#L68 "plugged") reads and switches and its [`JackSchedule`](../../capsule_driver_hda/src/server/runner/jack_schedule.rs#L24 "POLL_MS"), followed as `jack_poll.rs` follows it: a read only when the wait ran out or an event came, never once the codec is lost, the wait doubling 0.5 s to 16 s; verbs only to the sensing pin, and to the outputs only for a change or a switch cut short before; after every answered read each output pin last set as `pin_ctl` gives for the state held, the speakers off exactly while headphones are in. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/hda_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run codec_plan
cargo +nightly-2026-01-16 fuzz run jack_follow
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
- `codec_walk` answers each verb itself, in place of the CORB and RIRB; the
  rings, their recovery and the verbs `program` sends are not here. On a
  machine with 4 cores, 300 s under cargo-fuzz ran 1,361,036 inputs without
  a failure. It found a function group named past node 0x7f taken as the
  group, where a verb asks another node
  ([`walk_afg.rs:49`](../../capsule_driver_hda/src/controller/codec/walk_afg.rs#L49 "0x7f")).
  With the range expansion of a connection list started one node early it
  failed within seconds; with the widget cap taken out of the walk, within
  2 s.
- `jack_follow` runs the jack's reads and switches through the driver's own
  `jack` and `JackSchedule`, with `follow` as `jack_poll.rs` has it written
  in the target, as that file needs the whole driver. 300 s under cargo-fuzz
  on 2026-12-24 ran about 5.8 million inputs without a failure. Its first
  run found a switch cut short left the speakers off with nothing plugged
  in ([`jack_poll.rs`](../../capsule_driver_hda/src/server/runner/jack_poll.rs#L44 "torn")).
  With the speakers left on for headphones in, and with the wait no longer
  doubling past one unanswered read, it failed within seconds.

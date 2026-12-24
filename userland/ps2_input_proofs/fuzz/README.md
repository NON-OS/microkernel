# ps2_input_proofs fuzz

A cargo-fuzz target for the bytes a PS/2 keyboard and mouse send, read as driver.ps2_input0 reads
them: the keyboard's framing
([`prefix.rs:53`](../../capsule_driver_ps2_input/src/poll/prefix.rs#L53 "pub fn take")), its
decode and post
([`post.rs:25`](../../capsule_driver_ps2_input/src/keymap/post.rs#L25 "pub fn publish")), and the
mouse's packets
([`parser.rs:47`](../../capsule_driver_ps2_input/src/mouse/parser.rs#L47 "pub fn absorb")), as
[ps2_input_proofs](../README.md) mounts them ([`Cargo.toml:34`](Cargo.toml#L34 "ps2_input_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`ps2_stream`](fuzz_targets/ps2_stream.rs#L86 "fuzz_target!(") | Any bytes as a keyboard stream and an aux stream, garbage and a device that stops part way through a key or a packet among them: nothing panics; a key whose last byte was its break is never held, so no noise or cut stream leaves a key stuck down once its break comes; a release carries the code its key was pressed with; the aux bytes, at any pace, give only mouse events within their bounds. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/ps2_input_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run ps2_stream
```

## Seeds and corpus

No seed script and no committed corpus: libFuzzer reaches makes, breaks, prefixes and whole
packets from an empty corpus, and `.gitignore` keeps the corpus out of the tree.

## Limits

- `ps2_stream` run for 300 s on 2026-12-24, about 4.8 million inputs, no failure. With a release
  that left its key held planted in the held-key set, it failed within 2 s.
- The serve loop's drain, which routes each byte by the controller's status, and the bring-up
  are covered by the tests of the proof crate, not fuzzed here.
- The target drives the framing, decode and post directly; a keyboard reset, which lets go of
  every held key in the serve loop's byte handling, is covered by the proof crate's
  `reset_tests`, not fuzzed here.

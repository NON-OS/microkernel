# image_codec_proofs fuzz

cargo-fuzz targets for image_codec, compiled from capsule_image_codec by
[image_codec_proofs](../README.md) ([`Cargo.toml:17`](Cargo.toml#L17 "image_codec"),
[`lib.rs:26`](../src/lib.rs#L26 "capsule_image_codec")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`image_decode`](fuzz_targets/image_decode.rs#L43 "assert") | `decode_sized` under PNG, BMP, GIF, JPEG and raw LZ4, overflow checks on: none panics; every input is decoded into a buffer holding every pixel of its reported size and at most `MAX_OUT_PIXELS`, or refused with one of the codec errnos. | nightly, seeded ([list](../../../fuzz/targets.json#L306 "image_decode")) |
| [`image_request`](fuzz_targets/image_request.rs#L35 "assert") | The request frame and the table of held outputs: neither panics; a frame parses only with the image_codec header and exactly the declared payload; outputs held and let go in any order never number more than `MAX_HELD`, each let go at most once and only after it was held. | nightly ([list](../../../fuzz/targets.json#L311 "image_request")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/image_codec_proofs/fuzz
python3 seed.py --out corpus/image_decode
cargo +nightly-2026-01-16 fuzz run image_decode
```

CI names each target in `fuzz/targets.json` as crate `userland/image_codec_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-image_codec_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L17 "Seed") writes the real images the decode proofs start from; each seed is
the op byte (PNG 0, BMP 1, GIF 2, JPEG 3, raw LZ4 4) then a whole image. CI seeds `image_decode`
with it. The corpus stays out of the tree (`.gitignore` line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.

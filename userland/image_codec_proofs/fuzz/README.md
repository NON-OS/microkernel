# image_codec_proofs fuzz

cargo-fuzz targets for image_codec, compiled from capsule_image_codec by
[image_codec_proofs](../README.md) ([`Cargo.toml:17`](Cargo.toml#L17 "image_codec"),
[`lib.rs:26`](../src/lib.rs#L26 "capsule_image_codec")), and for the toolkit's coefficient JPEG
decoder.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`image_decode`](fuzz_targets/image_decode.rs#L43 "assert") | `decode_sized` under PNG, BMP, GIF, JPEG and raw LZ4, overflow checks on: none panics; every input is decoded into a buffer holding every pixel of its reported size and at most `MAX_OUT_PIXELS`, or refused with one of the codec errnos. | nightly, seeded ([list](../../../fuzz/targets.json)) |
| [`image_request`](fuzz_targets/image_request.rs#L35 "assert") | The request frame and the table of held outputs: neither panics; a frame parses only with the image_codec header and exactly the declared payload; outputs held and let go in any order never number more than `MAX_HELD`, each let go at most once and only after it was held. | nightly ([list](../../../fuzz/targets.json)) |
| [`jpeg_coef`](fuzz_targets/jpeg_coef.rs#L31 "fuzz_target!(") | Any bytes as a JPEG through the coefficient decoder the browser and the audio player's cover art use, [`cost`](../../toolkit/src/image/jpeg/coef/cost.rs#L31 "pub fn cost") and [`decode_scaled`](../../toolkit/src/image/jpeg/coef/decode.rs#L31 "pub fn decode_scaled"), at any shift and bound: neither panics; a shift past 3 is refused; a picture hands its rows once each, top to bottom, each as wide as the picture; and when `cost` reads its frame, the picture is the size it gives at that shift ([`jpeg_coef.rs:56`](fuzz_targets/jpeg_coef.rs#L56 "the size at shift")), with no more coefficient bytes than the bound ([`jpeg_coef.rs:58`](fuzz_targets/jpeg_coef.rs#L58 "coefficient bytes over")). | nightly, seeded ([list](../../../fuzz/targets.json)) |
| [`video_thumb`](fuzz_targets/video_thumb.rs#L29 "fuzz_target!(") | Any AVI head and any frame size a header names, through the video player's [`extract`](../../capsule_video_player/src/catalog/thumb.rs#L33 "pub fn extract") over the stand-in decoder of `image_codec_proofs`: none panics; a size of no pixels, a side past `MAX_SIDE` or more than `MAX_PIXELS` is refused before anything is allocated for it; a thumbnail made is the thumbnail's size. | nightly ([list](../../../fuzz/targets.json)) |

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
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"), under the slug
`userland-image_codec_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L17 "Seed") writes the real images the decode proofs start from; each seed is
the op byte (PNG 0, BMP 1, GIF 2, JPEG 3, raw LZ4 4) then a whole image. CI seeds `image_decode`
with it. The corpus stays out of the tree (`.gitignore` line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.

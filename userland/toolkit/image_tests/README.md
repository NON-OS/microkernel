# toolkit image tests

Host tests for the image decoders of the toolkit, kept as a sibling crate so
`cargo test` never builds the binary of the toolkit, which needs the no_std
runtime.

- `tests/jpeg_fidelity.rs`: a sharp-edged baseline JPEG decodes to within a
  few levels of the output of a reference decoder (`fixtures/edge16.rgb`), which a
  quantisation table read in the wrong order would fail at every edge.
- `tests/scale_cover.rs`: the wallpaper scaler is exact at 1:1, keeps flat
  colours flat, averages by area when it shrinks, interpolates when it
  enlarges, and crops to a different aspect.

    cd userland/toolkit/image_tests
    cargo test

The fixtures are in `tests/fixtures/`.

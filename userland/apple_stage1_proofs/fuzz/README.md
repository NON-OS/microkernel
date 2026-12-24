# apple_stage1_proofs fuzz targets

cargo-fuzz targets for `nonos-apple-stage1`, the first stage on Apple
silicon. Each target drives one parser or device boundary with arbitrary
input and checks the properties its file states at the top, beyond the
absence of a panic. Every target here is registered in `fuzz/targets.json`
under `ci`.

| Target | Input |
|---|---|
| `adt_dart` | An M5-shaped ADT with two DARTs, damaged by the byte edits of the input, or the input itself |
| `carry_firmware` | The bytes behind the boot evidence, where the trackpad firmware is looked for |

Run one locally with a nightly toolchain and cargo-fuzz:

    cd userland/apple_stage1_proofs/fuzz
    cargo fuzz run adt_dart -- -max_total_time=60

A crash leaves its input under `artifacts/<target>/`; the corpus each run
grows is under `corpus/<target>/`.

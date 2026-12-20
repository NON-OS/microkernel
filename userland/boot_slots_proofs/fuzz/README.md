# boot_slots_proofs fuzz targets

cargo-fuzz targets for the kernel's `security::boot::slots` code. Each
target drives one parser with arbitrary input and checks the properties its
file states at the top, beyond the absence of a panic. Every target here is
registered in `fuzz/targets.json` under `ci`.

| Target | Input |
|---|---|
| `kernel_footer` | A signed kernel file: the input itself, or a body with a footer whose fields the input chooses |

Run one locally with a nightly toolchain and cargo-fuzz:

    cd userland/boot_slots_proofs/fuzz
    cargo fuzz run kernel_footer -- -max_total_time=60

A crash leaves its input under `artifacts/<target>/`; the corpus each run
grows is under `corpus/<target>/`.

# vmxnet3_proofs fuzz targets

cargo-fuzz targets for the vmxnet3 driver receive ring. Each target runs
the shipped source, mounted by path, on arbitrary input and checks the
properties its file states at the top, beyond the absence of a panic.

| Target | Input and property |
|---|---|
| `vmxnet3_rx` | rx_fill::fill over RxRing::consume, round after round of any completions the device writes, every pool byte marked by its slot and offset |

Every target here is registered in `fuzz/targets.json` under `ci`.

Run one locally with a nightly toolchain and cargo-fuzz:

    cd userland/vmxnet3_proofs/fuzz
    cargo fuzz run vmxnet3_rx -- -max_total_time=60

A crash leaves its input under `artifacts/<target>/`; the corpus each run
grows is under `corpus/<target>/`. See [fuzz/README.md](../../../fuzz/README.md)
for how CI runs them.

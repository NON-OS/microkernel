# virtio_net_proofs fuzz targets

cargo-fuzz targets for the receive path of the virtio-net driver. Each target
runs the shipped source, mounted by path, on arbitrary input and checks the
properties its file states at the top, beyond the absence of a panic.

| Target | Input and property |
|---|---|
| `virtio_net_rx` | take_one over whatever a device writes in the used ring: the used index, the entry id and length, at any ring position, and a caller buffer of any size |

Every target here is registered in `fuzz/targets.json` under `ci`.

Run one locally with a nightly toolchain and cargo-fuzz:

    cd userland/virtio_net_proofs/fuzz
    cargo fuzz run virtio_net_rx -- -max_total_time=60

A crash leaves its input under `artifacts/<target>/`; the corpus each run
grows is under `corpus/<target>/`. See [fuzz/README.md](../../../fuzz/README.md)
for how CI runs them.

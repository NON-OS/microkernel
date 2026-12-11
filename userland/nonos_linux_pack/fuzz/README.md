# nonos_linux_pack fuzz targets

cargo-fuzz targets for the Linux package pack format
(`userland/nonos_linux_pack`). Each target runs the shipped source, mounted
by path, on arbitrary input and checks the properties its file states at the
top, beyond the absence of a panic.

| Target | Input and property |
|---|---|
| `pack_parse` | The pack parser on bytes nobody vouched for |

`pack_parse` is listed in `fuzz/targets.json` under `not_in_ci`: CI does not
fuzz it, a run is by hand.

Run one locally with a nightly toolchain and cargo-fuzz:

    cd userland/nonos_linux_pack/fuzz
    cargo fuzz run pack_parse -- -max_total_time=60

A crash leaves its input under `artifacts/<target>/`; the corpus each run
grows is under `corpus/<target>/`. See [fuzz/README.md](../../../fuzz/README.md)
for how CI runs them.

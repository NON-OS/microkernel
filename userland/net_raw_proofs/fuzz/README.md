# net_raw_proofs fuzz targets

cargo-fuzz targets for net.raw (`userland/capsule_net_raw`): what it hears
off the lab card and what clients send it. Each target runs the shipped
source, mounted by path, on arbitrary input and checks the properties its
file states at the top, beyond the absence of a panic.

| Target | Input and property |
|---|---|
| `net_raw_hear` | A frame off the lab card read as ARP: never a panic, and a host learned only from ARP that names the address of the lab card, from a real sender |
| `net_raw_wire` | the request of a client: never a panic, never a body other than the one the header says, and a reply to it always carries its op and id back |

Every target here is registered in `fuzz/targets.json` under `ci`.

Run one locally with a nightly toolchain and cargo-fuzz:

    cd userland/net_raw_proofs/fuzz
    cargo fuzz run net_raw_hear -- -max_total_time=60

A crash leaves its input under `artifacts/<target>/`; the corpus each run
grows is under `corpus/<target>/`. See [fuzz/README.md](../../../fuzz/README.md)
for how CI runs them.

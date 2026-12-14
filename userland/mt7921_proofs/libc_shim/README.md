# mt7921_proofs_libc_shim

The `nonos_libc` that [`mt7921_proofs`](../README.md) links on the host in
place of the real libc, under the mounted MT7921 driver files
([`Cargo.toml`](Cargo.toml)). Broker DMA is host memory, the firmware package
is slots a proof fills, the clock is a counter and the console is a list of
lines ([`src/lib.rs:7`](src/lib.rs#L7 "broker")). No capsule and no image
links it.

| Module | What it stands in for |
|---|---|
| [`broker.rs`](src/broker.rs#L15 "MK_PCI_CFG_COMMAND") | device list, claim, and Command writes recorded; BAR0 is never mapped, the proofs build the window from the model |
| [`dma.rs`](src/dma.rs#L13 "MK_DMA_MAP_DMA32") | page-aligned zeroed grants below 4 GiB; `dma_at` turns a device address back into host memory |
| [`source.rs`](src/source.rs#L12 "SLOTS") | `MkInstallSource` slots, `-2` (ENOENT) for a missing file, and the kept `mk_debug` lines |
| [`services.rs`](src/services.rs#L10 "SEED") | kernel randomness, seeded or absent; the net.core owner; the serve-loop IPC calls |
| [`time.rs`](src/time.rs#L10 "NOW_MS") | an uptime clock that moves 1 ms per reading, so every wait ends |
| [`types.rs`](src/types.rs#L6 "bar") | the broker record types, mounted from the real libc |

The shim has no tests of its own.

# uhci_proofs_libc_shim

The smallest `nonos_libc` stand-in: one type, `DmaMapOut`, the record the broker writes back for a DMA map, field for field. It is all of libc that the schedule region of a companion host controller names.

Only [`uhci_proofs`](../) links it, as a dev-dependency in place of the real crate ([`Cargo.toml:21`](../Cargo.toml#L21 "uhci_proofs_libc_shim")). The mounted UHCI schedule files name this record and make no libc call, so nothing else is needed.

| Module | What it stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L16 "nonos_libc") | `DmaMapOut`: user address, device address, length and grant id |

It has no tests of its own; the proofs in the parent crate test through it. A call that the mounted driver files make and the shim does not provide is a build error there, never a silent default.

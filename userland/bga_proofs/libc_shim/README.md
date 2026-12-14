# bga_proofs libc_shim

A host stand-in for `nonos_libc` under the BGA display driver files, named `nonos_libc` on the library side so their `use` lines resolve unchanged ([`Cargo.toml:4`](Cargo.toml#L4 "nonos_libc")). Its user is [`bga_proofs`](../README.md) ([`../Cargo.toml:21`](../Cargo.toml#L21 "libc_shim")).

It exists to show what the driver writes and where. A test says what each BAR maps to and how long the broker says the mapping is, so a mapping shorter than the memory behind it shows any write past its end, and a register mapping given back holds poison until the release ([`src/lib.rs:21`](src/lib.rs#L21 "BAR")). The receive policy is the real libc bring-up, mounted by path, so the serve loop reads through the `recv_ready` the capsule links ([`src/bringup.rs:20`](src/bringup.rs#L20 "bringup")).

| File | Stands in for |
|---|---|
| [`src/records.rs`](src/records.rs), [`src/claim.rs`](src/claim.rs), [`src/pci.rs`](src/pci.rs) | the device list, the claim and its give-backs, the PCI command register |
| [`src/mmio.rs`](src/mmio.rs), [`src/watch.rs`](src/watch.rs), [`src/seal.rs`](src/seal.rs), [`src/hook.rs`](src/hook.rs) | BAR mappings, which BAR holds the registers, poison after unmap, the adapter answering each 16-bit write |
| [`src/mem.rs`](src/mem.rs), [`src/surface.rs`](src/surface.rs), [`src/surface_registry.rs`](src/surface_registry.rs) | surface memory, registration, `MkSurfaceShare` and release |
| [`src/service.rs`](src/service.rs), [`src/ipc.rs`](src/ipc.rs), [`src/idle.rs`](src/idle.rs) | service registry, inbox and replies, sleep, clock and log |
| [`src/proc_stat.rs`](src/proc_stat.rs) | `MkProcStat` with no process table |
| [`src/bringup.rs`](src/bringup.rs), [`src/safe_forms.rs`](src/safe_forms.rs) | the libc bring-up by path, and the safe wrappers |

## Limits

Everything is per thread and in host memory; no frame buffer is displayed, and no capability is enforced beyond what a test scripts.

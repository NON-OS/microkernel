# vmmouse_proofs_libc_shim

The `nonos_libc` that the VMware absolute pointer driver files see when `vmmouse_proofs` runs them on the host. `mk_hv_backdoor` answers as the kernel does: -19 on a host without a backdoor, -22 for a call outside the kernel allowlist, which is mounted by path from the kernel source.

Only [`vmmouse_proofs`](../) links it, as a dev-dependency in place of the real crate ([`Cargo.toml:17`](../Cargo.toml#L17 "vmmouse_proofs_libc_shim")). The real [libc](../../libc/README.md) calls the kernel, which a host test cannot do, so this crate answers each call the way the kernel would and records it for the test to read.

| Module | What it stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "nonos_libc") | Crate root; mounts the kernel backdoor rule and vendor check |
| [`backdoor.rs`](src/backdoor.rs#L17 "mk_hv_backdoor") | `mk_hv_backdoor`, checked against the allowlist, then the test host |
| [`input.rs`](src/input.rs#L17 "records") | Input event, a recording post, and the mounted libc `abs.rs` |
| [`ipc.rs`](src/ipc.rs#L17 "console") | The console and the sleep |
| [`safe_forms.rs`](src/safe_forms.rs#L17 "forms") | The safe libc wrappers over the raw calls above |

Some code is not faked but mounted from the shipping tree with `#[path]`, so the driver under test reaches it through the code it ships with: `userland/libc/src/surface_registry/abs.rs` ([`input.rs:22`](src/input.rs#L22 "abs")); `src/arch/x86_64/hypervisor/backdoor_rule.rs` ([`lib.rs:21`](src/lib.rs#L21 "backdoor_rule")); `src/arch/x86_64/hypervisor/vendor.rs` ([`lib.rs:25`](src/lib.rs#L25 "vendor")).

It has no tests of its own; the proofs in the parent crate test through it. A call that the mounted driver files make and the shim does not provide is a build error there, never a silent default.

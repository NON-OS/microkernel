# usb_hub_proofs_libc_shim

The `nonos_libc` that the wire of the hub capsule sees in `usb_hub_proofs`. It serves the one libc call that wire makes, `mk_ipc_call`: the reply is the bytes the test set, as many as fit, and the call returns how many it delivered, as the kernel does.

Only [`usb_hub_proofs`](../) links it, as a dev-dependency in place of the real crate ([`Cargo.toml:20`](../Cargo.toml#L20 "usb_hub_proofs_libc_shim")). The real [libc](../../libc/README.md) calls the kernel, which a host test cannot do, so this crate answers each call the way the kernel would and records it for the test to read.

| Module | What it stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "capsule") | `set_reply` and `mk_ipc_call` |
| [`safe_forms.rs`](src/safe_forms.rs#L17 "forms") | The safe `ipc_call` wrapper over the raw call |

It has no tests of its own; the proofs in the parent crate test through it. A call that the mounted driver files make and the shim does not provide is a build error there, never a silent default.

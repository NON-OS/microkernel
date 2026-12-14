# usb_proofs_libc_shim

The `nonos_libc` that the USB HID driver files see when `usb_proofs` runs them on the host: the input event and its post, the clock and an idle, and the debug line. Everything is per thread, so tests run side by side without seeing each other.

Only [`usb_proofs`](../) links it, as a dev-dependency in place of the real crate ([`Cargo.toml:21`](../Cargo.toml#L21 "usb_proofs_libc_shim")). The real [libc](../../libc/README.md) calls the kernel, which a host test cannot do, so this crate answers each call the way the kernel would and records it for the test to read.

| Module | What it stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "nonos_libc") | Crate root; `mk_debug` that discards, and `reset` |
| [`clock.rs`](src/clock.rs#L17 "advances") | A clock that moves only when a test advances it or the driver idles, with the idle total |
| [`post.rs`](src/post.rs#L17 "succeeds") | The input event kinds and a post that lands each event, in order, in a per-thread list |
| [`safe_forms.rs`](src/safe_forms.rs#L17 "forms") | The safe libc wrappers over the raw calls above |

It has no tests of its own; the proofs in the parent crate test through it. A call that the mounted driver files make and the shim does not provide is a build error there, never a silent default.

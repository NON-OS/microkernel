# capsule_wayland_proofs libc_shim

A host stand-in for `nonos_libc` under the files of the Wayland server, built under that crate name ([`Cargo.toml:15`](Cargo.toml#L15 "nonos_libc")). Users: [`capsule_wayland_proofs`](../README.md) and its sibling [`skeleton_shim`](../skeleton_shim/README.md), which puts window manager notices in this inbox ([`../Cargo.toml:25`](../Cargo.toml#L25 "capsule_wayland_proofs_libc_shim")).

It exists so a test, or the host server, reads back what the server said, registered and was sent. Each call is kept per thread in the world ([`src/lib.rs:18`](src/lib.rs#L18 "world.rs")): debug lines are kept and echoed to stderr, surfaces are kept with the address of their pixels, and the inbox is fed by the host instead of the input router. The delivery frame of the router is read by the real libc decoder, mounted by path ([`src/lib.rs:41`](src/lib.rs#L41 "delivery")).

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | `mk_debug`, `mk_mmap`, `mk_munmap`, `mk_surface_register` and the input event layout |
| [`src/world.rs`](src/world.rs) | per-thread state: surface handles shaped as the kernel gives them, shares, releases, the inbox, fence releases ([`world.rs:88`](src/world.rs#L88 "handle")) |
| [`src/mem.rs`](src/mem.rs) | zeroed, page-aligned anonymous pages; an unmap of pages a registered surface still names is counted ([`mem.rs:18`](src/mem.rs#L18 "unmap")) |
| [`src/safe_forms.rs`](src/safe_forms.rs) | the safe wrappers under the names libc gives them |

## Limits

A shared handle is the surface id itself, since one compositor maps it here ([`src/world.rs:101`](src/world.rs#L101 "shared")). No kernel object, capability or page table is involved.

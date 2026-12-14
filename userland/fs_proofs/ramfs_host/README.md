# fs_proofs_ramfs_host

`capsule_ramfs` as its request loop sees it, built for the host: the store,
the handle table, the wire codec and the request handlers, each mounted from
capsule source with `#[path]` under the module name the capsule gives it
([`src/lib.rs:17`](src/lib.rs#L17 "capsule_ramfs")). It is its own crate
because those files name `crate::store` and `crate::handles`, which in
[`fs_proofs`](../README.md) are other modules ([`Cargo.toml`](Cargo.toml)).
`fs_proofs` is its only user; it links the
[fs_proofs shim](../libc_shim/README.md) as `nonos_libc`.

| Path | Role |
|---|---|
| [`src/lib.rs`](src/lib.rs#L36 "Ramfs") | `Ramfs`, the capsule state, and `serve`, one turn of the receive loop |
| [`src/server.rs`](src/server.rs#L21 "dispatch") | the dispatch and handlers of the capsule, without its receive loop |

Only the receive loop is left out; `serve` decodes one request and
dispatches it, or returns `None` for a request the loop drops
([`src/lib.rs:48`](src/lib.rs#L48 "serve")). The crate has no tests of its
own; the ramfs tests in `fs_proofs/src/ramfs/` drive it.

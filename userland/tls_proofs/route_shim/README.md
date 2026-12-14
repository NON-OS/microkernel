# tls_proofs_route_shim

The `nonos_route_link` that `tls_proofs` builds against: the parts the RouteIo of a capsule reads. The shipped `Proxy`, its patience, the pick and the refusal are mounted by path from [nonos_route_link](../../nonos_route_link/README.md); only the stream is a stand-in, whose far end a test plays.

Only [`tls_proofs`](../) links it, as a dev-dependency in place of the real crate ([`Cargo.toml:23`](../Cargo.toml#L23 "tls_proofs_route_shim")). The real route link opens a stream through a relay network, which a host test must not reach.

| Module | What it stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "nonos_route_link") | Crate root; mounts route choice, patience, pick and refusal from the shipping crates |
| [`stream.rs`](src/stream.rs#L17 "RouteStream") | `Tunnel`, a RouteStream shaped as the real one, its far end a test `Peer` |

Some code is not faked but mounted from the shipping tree with `#[path]`, so the driver under test reaches it through the code it ships with: `userland/route_choice/src/choice.rs` ([`lib.rs:22`](src/lib.rs#L22 "choice")); `userland/nonos_route_link/src/patience.rs` ([`lib.rs:25`](src/lib.rs#L25 "patience")); `userland/nonos_route_link/src/pick.rs` ([`lib.rs:27`](src/lib.rs#L27 "pick")); `userland/nonos_route_link/src/refusal.rs` ([`lib.rs:29`](src/lib.rs#L29 "refusal")).

It has no tests of its own; the proofs in the parent crate test through it. A call that the mounted driver files make and the shim does not provide is a build error there, never a silent default.

# Tor protocol, as implemented: why this client and not Arti

This page covers why the capsule carries its own Tor client and does not use
Arti.

## Why this client, and not Arti

When NØNOS left the Anyone network for Tor, the choice was to keep this
client and bring it up to the Tor of the today, or to adopt Arti, the Rust client of the Tor Project. This client was kept. The comparison, measured on
2026-11-27:

| | this client | Arti 0.48.0 |
|---|---|---|
| Rust it runs, own code | 20,077 lines (`src/`) | 247,892 lines (its `tor-*` and `arti-*` crates) |
| Rust it builds from, with every crate it depends on | the above, `nonos_tls` (7,155), `nonos_equix` (1,547) and the shared NØNOS crypto crates | 2,830,620 lines in 386 crates |
| C it links | none | SQLite (270,066 lines) and zstd (59,350 lines), bundled |
| Runtime it needs | none: one IPC serve loop, sockets through `net.tcp` | `std`, tokio and mio, and a filesystem for its state and directory cache |
| Its host proofs | 269 in `anon_ntor_proofs`, 68 in `anon_onion_proofs`, 34 in `anon_tls12_proofs`, 18 in `anon_link_proofs` and 17 in `net_anon_proofs`, each mounting the shipped source by path | none of them carry over: they mount this source |

The Arti figures are for `arti-client` 0.48.0 with its default features off
and `tokio`, `rustls`, `onion-service-client`, `pt-client`, `bridge-client`
and `compression` on, every crate `cargo tree -e normal` lists for
x86_64 Linux (procedural macros, which run only at build time, included),
counted in `.rs` files outside `tests`, `benches` and `examples`. With its default features on it also links OpenSSL, through
`native-tls`.

The reasons, in order of weight:

- **The trusted computing base.** the crates of Arti are twelve times this
  client code, and with what they depend on, about a hundred times this
  client together with its TLS and Equi-X crates, plus 330,000 lines of C.
  All of it would sit inside the anonymity boundary.
- **The capsule authority.** This client holds Network, IPC, Memory and
  Crypto and nothing else; it touches no file. Arti keeps its state and
  directory cache in SQLite on disk, so the capsule would need a filesystem
  grant, and its state would outlive the boot. This service has never
  written anything to storage (README, "Privacy and persistence").
- **The runtime.** NØNOS `std` layer builds unmodified `std` crates, but
  there is no tokio or mio backend for it, and readiness waiting on
  `net.sockets` is still being built. Arti would wait on that work; this
  client does not.
- **The proofs.** The host proofs above hold this source to the known of Tor
  answers and to live Tor documents. Adopting Arti would leave them proving a
  client NØNOS no longer runs.

What Arti has that this client lacks is the Tor Project maintaining it as
the network changes. This client answers that by reading what the network
requires (`required-client-protocols`) and refusing to run past what it
speaks, and by each gap being listed in [`PROTOCOL.md`](../PROTOCOL.md) and its parts rather than left to be
found.

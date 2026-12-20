# capsule_net_anon: state, operating rules and release

This page covers the state the capsule owns, the rules it runs by, the
release target and its evidence, the non-goals, and how it is verified.

## State ownership

`net.anon` owns everything in `Manager` (`userland/capsule_net_anon/src/manager/state/manager.rs`): bootstrap stage and
retry time, anchored authority certificates, consensus entries, matched microdescriptors,
usable relays and weights, freshness and validity times, the single guard link, the circuit and
stream tables, id counters and cursors, and the chosen guard. `net.tcp` owns the TCP
connections. `crypto_pool` owns RSA verification. The kernel owns none of it.

Each stream belongs to the pid that opened it (`userland/capsule_net_anon/src/stream/owned.rs`). `OP_SEND`, `OP_RECV` and
`OP_CLOSE_STREAM` answer only that pid, and another caller naming the id gets `E_NO_STREAM`.
`OP_CLOSE_CIRCUIT` is refused while the circuit carries a stream another caller opened. Streams
the SOCKS front opens belong to the front, which keeps its own map per caller, so no API request
reaches them. `anon_ntor_proofs/src/tests/stream_owner_tests.rs` holds this.

## Operating rules

- Reach the network only through `net.tcp`; never hold a device or a direct socket.
- Three hops, always.
- Use a consensus only with a majority of authority signatures and only inside its validity
 window.
- One link to one guard, shared by all circuits.
- Answer every request, including malformed and early ones.
- Do not log destinations or payloads, and do not persist any state.

## Release target

The finished capsule bootstraps from the authorities, keeps a verified consensus fresh, builds
and rotates three-hop circuits, carries SOCKS5 and API streams with correct flow control, and
fails each request with the specific errno for its cause, with no state surviving the process
and no routing logic in the kernel.

## Release evidence

- `anon_ntor_proofs`: 126 tests pass on main (
 ). It includes the `ntor` of the capsule, `path/draw.rs`,
 `link/step.rs`, SHA-1, SHA-256 and `manager` sources by `#[path]`
 (`userland/anon_ntor_proofs/src/lib.rs`).
- `anon_link_proofs`: red on main in (rc 101), recorded as
 for want of `vectors/certs_cell.bin`. That vector is in the tree now, with `tls_leaf.der` and
 `source.txt`; no committed log shows the crate passing on it.
- No booted run and no live network log is committed yet; Nym and Tor are listed as not run.

## Release checklist

- `anon_link_proofs` green on its committed vector, in a committed log.
- `anon_ntor_proofs` stays green.
- A booted run logs consensus quorum, `link open to guard`, `circuit open` and a stream that
 returns data, committed in a log.
- A pcap of that run shows no traffic other than to authorities and the guard.
- Static gate passes for this README and the capsule manifest.

## Explicit non-goals today

Not implemented, as listed in `PROTOCOL.md`: conflux, congestion control, ntor v3 and TAP. Also
not here: IPv6 relay addresses, a persisted guard or consensus, bridges or pluggable
transports, and the fallback directory mirrors of Tor: the client bootstraps from the authorities'
DirPorts, where the client of Tor asks fallback relays over their ORPort first.

## Verification

- Static gate: `bash nonos-ci/run-static-checks.sh`
- Build: `make -B nonos-mk-net-anon`
- Kernel profile: `cargo check --no-default-features --features microkernel-desktop-base`
- Route report: `cd userland/route_proof_proofs && cargo test --release`
- Host proofs: `cd userland/anon_ntor_proofs && cargo test --release` and
 `cd userland/anon_link_proofs && cargo test --release`
- Runtime proof: boot with networking, watch the `[ANON]` serial markers reach `circuit open`,
 then fetch a page through the SOCKS front.

See [How the Nym and Tor transports are built](../../../docs/security/anonymity-transports.md).

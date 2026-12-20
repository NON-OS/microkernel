![Traffic leaving a NØNOS machine, and what each hop is allowed to know](doc/nym-mixnet.png)

# capsule_net_nym

## Role

The Nym mixnet client. It registers with a gateway, seals application data
into Sphinx packets addressed through three mix layers, and hands them to
`net.tcp` over a WebSocket. Sphinx is reimplemented here in `no_std` against
the published format, because the reference stack cannot be linked into a
kernel userland.

This capsule is the network path, not an option on it. `capsule_socks5` sits
in front of it and resolves `net.nym` deliberately rather than `net.tcp`
(`../capsule_socks5/src/setup.rs:33`), so nothing that reaches the network
through `capsule_socks5` has a direct route to fall back to. Other capsules
that hold the Network capability can still reach `net.tcp` directly
.

```text
capsule_socks5 / other callers
 |
 | NYM1 requests over IPC (service:4470)
 v
+----------------------------- net.nym ------------------------------+
| session table | Sphinx sealing (3 mix layers) | SURBs and replies |
| topology gate | gateway client (WS + register) | cover on request |
| directory sync (nym-api over TLS) |
+--------------------------------------------------------------------+
 | MkIpcCall | MkIpcCallTimeout
 v v
 net.tcp net.dhcp.client (lease status)
 |
 +--> entry gateway (WebSocket) --> mix 1 --> mix 2 --> mix 3 --> exit gateway
 +--> validator.nymtech.net (TLS, directory)
```

## Parts

- [The microkernel and interface contracts](docs/contracts.md)
- [Authority, trust, privacy and persistence](docs/trust.md)
- [The runtime lifecycle, reaching a gateway, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state ownership, operating rules and the release](docs/release.md)

## Explicit non-goals today

No direct clearnet route for callers, no route-signing key, no persisted identity or bandwidth
credit, no autonomous cover traffic schedule, and no `net.admin` principal (admin ops are denied).

## Verification

- Static gate: `bash nonos-ci/run-static-checks.sh`
- Build: `make -B nonos-mk-net-nym`
- Kernel profile: `cargo check --no-default-features --features microkernel-net-nym`
- Known answer tests: `cd userland/capsule_net_nym/tests/live_gateway && cargo test`
- Host proofs: `cd userland/nym_topology_proofs && cargo test --release`
- Host proofs: `cd userland/nym_reply_proofs && cargo test --release` (the reply path, and
 the session table per-client share and the closing of ended clients' sessions)

## Further reading

- [The Nym mixnet capsule](../../docs/security/anonymity-transports-nym.md), the handbook page.
- [The SOCKS5 bridge and network routes](../../docs/using/privacy-network.md),
 how callers reach this capsule and how the chosen network is read.

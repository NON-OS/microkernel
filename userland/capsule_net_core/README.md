# capsule_net_core

## Role

`capsule_net_core` is the integrated network core capsule. It binds the selected
network device path to smoltcp-backed interface state and exposes compact IPC
operations for DHCP status, DNS resolution, UDP sockets, and TCP sockets.

```text
browser / apps
    |
    | MkIpc socket operations
    v
net.core -- smoltcp iface/sockets --> net device client --> selected NIC capsule
    |
    `-- bounded replies to callers
```

## Parts

- [The microkernel contract, the interface, authority and privacy](docs/contract.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state, operating rules and release](docs/release.md)

## Explicit non-goals today

No raw NIC ownership, packet capture store, persistent DNS cache, browser
history, firewall policy, Tor/Nym routing policy, TLS verification, or GUI
rendering belongs in `net.core`. Those remain in driver capsules, browser
capsule, Nym capsule, or user-facing apps.

Listening TCP takes listens from net.sockets alone and only while the
Direct route is chosen (`src/listeners/gate.rs`); any other caller gets
`E_REFUSED` 14. A port has one listener; after each poll a listening socket
that took a SYN moves to its backlog of 4 and a fresh socket listens in its
place (`src/listeners/arm.rs`). `OP_ACCEPT` hands out the oldest connection
whose handshake is done, as its handle then the peer IPv4 address and port
(10 bytes), and answers `E_RX_EMPTY` at once when none is;
`OP_POLL` on a listener is readable while one waits. A route other than
Direct, or the owner of the listener ending, closes every listener at the next
reap.

Not done: no AAAA lookups, no IPv6, and one thread for every caller.

## Verification

- Static gate: `bash nonos-ci/run-static-checks.sh`
- Capsule build: `make nonos-mk-net-core`
- Kernel profile: `microkernel-net-core` in the root `Cargo.toml`
- Host proofs: `userland/net_proofs` (`core_table_tests.rs` runs the connection and port tables:
  ownership, the per-client share, the take-out of ended clients' entries, and the forget on a
  rebuilt stack).
- Host proofs: `userland/net_core_proofs` (the request header decode, the
  refusal and the reply).
- Runtime proof: DHCP/DNS/TCP socket transaction followed by a browser fetch
  rendered in the GUI through `net.core`.

See [the network stack](../../docs/using/wifi-and-networking.md).

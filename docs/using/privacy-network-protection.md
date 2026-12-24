# Privacy networks: what each one protects

What Nym, Tor and Direct each protect and leave open, what the kernel does not do, and what is tested.

## What each network protects, and what it does not

Nym mixnet:

- The destination sees a Nym exit, not this machine.
- The client makes a new identity every boot and keeps none, so a gateway cannot link two boots by the client identity ([`identity.rs:24`](../../userland/capsule_net_nym/src/state/identity.rs#L24 "fresh")). It still sees this machine address.
- The directory fetch goes to `validator.nymtech.net` over TLS, before any mixnet exists ([`live.rs:27`](../../userland/capsule_net_nym/src/directory_sync/live.rs#L27 "API_HOST")). Your local network and that server see that this machine uses Nym.
- Once the client holds a gateway link, it sends on two Poisson clocks. At each tick of the sending clock the oldest real packet queued leaves, or a drop cover when none waits; at each tick of the loop clock a loop cover leaves and comes back to this client ([`cover_clock.rs:16`](../../userland/capsule_net_nym/src/mixnet/cover_clock.rs#L16 "Poisson"), [`send.rs:52`](../../userland/capsule_net_nym/src/server/outbound/send.rs#L52 "tick")). When a packet leaves depends on the clocks, not on whether a program is using the link ([`cover_clock.rs:20`](../../userland/capsule_net_nym/src/mixnet/cover_clock.rs#L20 "never on whether")).
- The shipped rate is a mean gap of 200 ms on the sending clock and 2 s on the loop clock, about 5.5 packets per second in all ([`cover_clock.rs:33`](../../userland/capsule_net_nym/src/mixnet/cover_clock.rs#L33 "LOW_RATE")). The admin service can switch to the rates of the Nym client, about 55 packets per second ([`cover_clock.rs:36`](../../userland/capsule_net_nym/src/mixnet/cover_clock.rs#L36 "NYM_RATE"), [`set_cover.rs:17`](../../userland/capsule_net_nym/src/server/handlers/set_cover.rs#L17 "admin only")).
- The exit learns the host name you connect to. It sees the content too unless the program uses TLS.

Tor:

- Circuits always have three hops ([`limits.rs:65`](../../userland/capsule_net_anon/src/protocol/limits.rs#L65 "HOPS")).
- The directory comes from the nine Tor directory authorities, fetched over plain HTTP from the DirPort of each one; a consensus needs more than half of their signatures, five of nine, as the Tor client itself requires ([`types.rs:30`](../../userland/capsule_net_anon/src/directory/authority/types.rs#L30 "REQUIRED_SIGNATURES")). Your local network and the authorities see that this machine uses Tor. The Tor client itself bootstraps from fallback relays over their ORPort before it asks an authority; `net.anon` does not do that yet.
- One guard is kept until it fails three times ([`userland/capsule_net_anon/src/manager/guard_rule.rs:21`](../../userland/capsule_net_anon/src/manager/guard_rule.rs#L21 "GUARD_ATTEMPTS")). `net.anon` holds no FileSystem capability and writes nothing, so no guard survives a reboot ([`Capsule.mk:24`](../../userland/capsule_net_anon/Capsule.mk#L24 "FileSystem")).
- Someone who watches both this machine and the destination at once can match the traffic by timing.
- The exit learns the host name, and the content unless the program uses TLS.

Direct:

- Protects nothing beyond what the TLS of each program itself protects. Names are looked up in the clear.
- `net.nym` and `net.anon` still run. Both start on every boot that runs the network, whatever the choice, and reach for a gateway or fetch a directory and build a circuit while idle. Your local network sees that this machine runs Nym and Tor under every choice.

Reads wait longer on purpose through the two anonymity networks: a reader waits 60 seconds for the next bytes through Nym and 30 seconds through Tor ([`patience.rs:26`](../../userland/nonos_route_link/src/patience.rs#L26 "NYM_PATIENCE_MS"), [`patience.rs:28`](../../userland/nonos_route_link/src/patience.rs#L28 "TOR_PATIENCE_MS")).

## What the kernel does not do

The kernel does not enforce the choice. It requires the Network capability to reach `net.sockets`, `net.nym`, `net.anon`, `net.socks5` and the other network services, but it does not check which one a [capsule](../overview/glossary-boot-root-record.md#capsule) uses. Each program keeps the choice through `nonos_route_link`.

## What is tested

The host tests of this path passed on 2026-12-21: `route_link_proofs` (96 tests), `capsule_socks5_proofs` (142), `nym_topology_proofs` (28), `nym_reply_proofs` (114), `anon_ntor_proofs` (312), `anon_onion_proofs` (81), `anon_link_proofs` (22) and `net_anon_proofs` (35). A booted image carrying traffic through a live Nym gateway or a live Tor circuit is not tested in this release.

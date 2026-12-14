# nonos_raw_packet

`nonos_raw_packet` reads and writes the packets of `net.raw`: Ethernet II, ARP for IPv4, IPv4, TCP, UDP and ICMP, each read strictly from its RFC, the internet checksum, and the rule by which `net.raw` admits a packet a client built ([`lib.rs:16`](src/lib.rs#L16 "net")). Every reader returns `Bad` on malformed input instead of panicking or guessing, so a bad client packet is refused whole and a bad frame off the wire is dropped whole ([`Bad`](src/lib.rs#L35 "Bad")). Its users are `capsule_net_raw` and `capsule_lab_probe`, with `raw_packet_proofs` and `net_raw_proofs` (and their fuzz crates) on the host (their `Cargo.toml`). `no_std` in the capsule, `std` under `cargo test`.

## The admission rule

[`admit`](src/admit/rule.rs#L22 "admit") sends a client packet only when it could have come from no one but the lab card and goes nowhere but the lab, each part its own [`Refusal`](src/admit/lab.rs#L30 "Refusal") ([`admit.rs:21`](src/admit.rs#L21 "refusal")):

- it reads whole: IPv4 checksum holds, total length is exactly the bytes given, not a fragment, TTL above 0;
- its source is the lab card address, so nothing sent can speak for another host or the uplink;
- its destination is a host on one of the lab networks of the owner, not the card, a network or broadcast address, multicast or loopback ([`lab_host`](src/admit/lab.rs#L51 "lab_host"));
- it carries TCP, UDP or ICMP with its checksum holding, and an ICMP message is not an error report ([`admit.rs:29`](src/admit.rs#L29 "ICMP")).

Sending is paced per client by a token [`Bucket`](src/rate.rs#L23 "Bucket") on a clock the caller gives in milliseconds.

## What it holds

| File | Holds |
|---|---|
| [`src/ether.rs`](src/ether.rs#L37 "parse") | Ethernet II, one 802.1Q tag stepped over |
| [`src/arp.rs`](src/arp.rs#L37 "parse") | ARP for IPv4 over Ethernet (RFC 826) |
| [`src/ipv4.rs`](src/ipv4.rs#L31 "Header"), `ipv4/read.rs`, `ipv4/write.rs` | IPv4 header (RFC 791) |
| [`src/tcp.rs`](src/tcp.rs#L47 "parse"), `tcp/write.rs` | TCP header with pseudo-header checksum (RFC 793, RFC 9293) |
| [`src/udp.rs`](src/udp.rs#L36 "parse") | UDP (RFC 768); checksum 0 means none |
| [`src/icmp.rs`](src/icmp.rs#L42 "parse"), `icmp/quoted.rs` | ICMP (RFC 792) and the header an error quotes |
| [`src/checksum.rs`](src/checksum.rs#L42 "of") | internet checksum (RFC 1071) |
| [`src/cidr.rs`](src/cidr.rs#L20 "Cidr") | IPv4 networks |
| [`src/admit.rs`](src/admit.rs#L17 "net"), `admit/lab.rs`, `admit/rule.rs` | the admission rule |
| [`src/rate.rs`](src/rate.rs#L23 "Bucket") | the send rate |

## Run it

```
cargo test --manifest-path userland/raw_packet_proofs/Cargo.toml
```

The crate itself has no tests (0 run here on 2026-12-14); its proofs are in `userland/raw_packet_proofs` (not run here).

## Limits

- IPv4 only; an 802.3 frame with LLC and the frame check sequence are not handled here ([`ether.rs:19`](src/ether.rs#L19 "strip")).
- It decides; opening the lab card and holding sockets is `capsule_net_raw`.

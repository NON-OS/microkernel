# net_core_proofs fuzz targets

cargo-fuzz targets for net.core (`userland/capsule_net_core`): its
endpoint frame decoding, its watch hop, the DNS replies its lookups take,
the DHCP offers and acks its client takes and the IPv6 frames it drops.
Each target runs the shipped source, mounted by path, on arbitrary input
and checks the properties its file states at the top, beyond the absence
of a panic.

| Target | Input and property |
|---|---|
| `net_dhcp_reply` | Any bytes as the DHCP server's OFFER and ACK to the client of net.core, each given the transaction id and card address of the message it answers: the client never panics on them, and a lease it takes is of an address, router and resolver the replies carried |
| `net_dns_reply` | Any bytes as the reply of the server the lease named to a lookup of net.core, its query's id put first: smoltcp's DNS socket and the asks of net.core never panic on them, and an address the lookup ends with is four bytes the reply carried |
| `net_ipv6_inbound` | Any bytes as a frame the card of net.core receives, as they came and as the body of an IPv6 frame to the card: the stack never panics, takes each in the poll it arrives, holds no IPv6 address after, and sends nothing in IPv6 nor anything but its own DHCP client's |
| `net_tcp_passive` | A frame as the endpoint of the net.core receives it, through the header decode and, for LISTEN and ACCEPT, the body decode their handlers run: neither reads past the bytes sent, and each answers what a plain reading of the wire format says it should |
| `net_udp_poll` | Any frame a caller can send to the UDP POLL of the net.core: the header decode and the body decode never panic, and the port they yield is the one an independent reading of the same bytes gives |
| `net_watch_body` | Any body a caller can send to WATCH, UNWATCH or ARM on net.tcp or net.udp: the reads never panic, and each agrees with an independent reading of the same bytes, pad bytes included |
| `net_watch_hop` | Any sequence of WATCHes, level changes, sweeps, refused sends, ARMs, UNWATCHes and ended owners against the hop of the net.core: it never panics, every doorbell and ARM reply it writes reads back as one, carries only defined bits for keys its waiter watches, a waiter never has two doorbells out, and no seq is handed out twice |

Every target here is registered in `fuzz/targets.json` under `ci`.

Run one locally with a nightly toolchain and cargo-fuzz:

    cd userland/net_core_proofs/fuzz
    cargo fuzz run net_tcp_passive -- -max_total_time=60

A crash leaves its input under `artifacts/<target>/`; the corpus each run
grows is under `corpus/<target>/`. See [fuzz/README.md](../../../fuzz/README.md)
for how CI runs them.

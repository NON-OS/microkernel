# net_proofs fuzz targets

cargo-fuzz targets for the network capsules' parsers of untrusted input, and
the listener table of the net.core. Each target runs the shipped source, mounted by
path, on arbitrary input and checks the properties its file states at the
top, beyond the absence of a panic.

| Target | Input and property |
|---|---|
| `dns` | Any bytes as a DNS response: the reader never panics and never loops on compression pointers (a hang is a libFuzzer timeout), a skipped name ends inside the message, and an answer never carries the address of the other family |
| `net_listen` | net.core listener table (listeners/table.rs and gate.rs, as they ship) under any sequence of opens, closes, queued connections, takes, restores, drops and ended owners, checked after each step against a plain model of what every slot should hold |
| `net_packets` | Packets off the wire: the TCP, DHCP, ARP and ICMP parsers never panic, and the payload a parser hands on is a tail of the packet it was given |
| `net_dhcp_frame` | A frame the DHCP client reads before it has an address (capsule_net_dhcp frame/extract.rs): the BOOTP body handed out lies inside the frame, behind the Ethernet, IPv4 and UDP headers |
| `net_udp` | A UDP segment net.udp reads (capsule_net_udp udp/parse.rs): its payload lies inside it, the length the header names less the header; a datagram it builds reads back with its ports and payload unchanged |
| `net_udp_poll` | The reply net.ip sends net.udp to a poll for a datagram (capsule_net_udp ip_client/recv/poll.rs `poll_segment`, over the stand-in nonos_libc): the poll asks once for protocol 17; a reply is read only under net.ip's magic, version and poll op, its errno as `poll.rs` names it, with a body of at least the addresses and protocol inside the buffer; a segment is handed on only for protocol 17, its addresses and bytes at their places. A reply shorter than a header or than the payload it declares is not checked |
| `net_dhcp_poll` | The reply net.l2 sends the DHCP client to a poll for a frame (capsule_net_dhcp l2_client/rx.rs `poll_frame`, over the stand-in nonos_libc): the poll asks once with no payload; a reply is read only under net.l2's magic, version and poll op, its errno as `rx.rs` names it and its frame inside the buffer; the frame handed on is the bytes after the header that the reply declares. A reply shorter than a header or than the payload it declares is not checked |
| `net_ntp_recv` | The reply net.udp sends the clock to a receive for an NTP server's datagram (capsule_net_ntp udp_client/recv.rs `recv_from`, over the stand-in nonos_libc): the receive asks once for the local port; a reply is read only under net.udp's magic, version and receive op, its errno as `recv.rs` names it, with the source and port inside the buffer; the datagram handed on is its source, port and the bytes after them the reply declares. A reply shorter than a header or than the payload it declares is not checked |
| `net_dhcp_l2_calls` | The replies net.l2 sends the DHCP client to a MAC read, an address set and a frame sent (capsule_net_dhcp l2_client/mac.rs `read_mac`, set_ip.rs `set_ip`, tx.rs `send_frame`, over the stand-in nonos_libc): each call asks once with its op and its body behind the header; a reply is read only under net.l2's magic, version and the call's op, its errno refusing the call; a MAC is taken only from a reply declaring exactly six bytes, those bytes. A reply shorter than the buffer it is read into is not checked |
| `net_dhcp_ip_config` | Any lease, and the reply net.ip sends the DHCP client to the lease it installs or clears (capsule_net_dhcp ip_client/set_config.rs `apply_lease`, `clear_lease`, over the stand-in nonos_libc): each asks once with the set-config op and a nine-byte body of address, prefix and gateway, all zero for a clear; a reply is read only under net.ip's magic, version and that op, its errno refusing the lease. A reply shorter than a header is not checked |
| `sdk_fs_reply` | A vfs reply to the SDK's file client (sdk/nonos_std fs/reply.rs, mounted by `net_proofs::sdk_fs_reply`): taken exactly when it holds vfs's magic, version and the op asked and a zero status, its body the bytes after; a word read only from a body holding four bytes, a write count only when no more than was sent |
| `net_time` | An SNTP reply (capsule_net_ntp sntp.rs) and an HTTP Date value (htp_time date.rs), the two answers the clock is set from: a reply taken carries the nonce of its request, a date taken is IMF-fixdate inside the years four digits name |
| `net_roughtime` | A Roughtime stream, message and answer (userland/roughtime packet.rs, message.rs, verify.rs), the only answers the clock is set from: a packet taken lies inside its bytes, and no answer is believed under a key no one signed with |

Every target here is registered in `fuzz/targets.json` under `ci`.

Run one locally with a nightly toolchain and cargo-fuzz:

    cd userland/net_proofs/fuzz
    cargo fuzz run dns -- -max_total_time=60

A crash leaves its input under `artifacts/<target>/`; the corpus each run
grows is under `corpus/<target>/`. See [fuzz/README.md](../../../fuzz/README.md)
for how CI runs them.

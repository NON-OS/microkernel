# capsule_net_dhcp: lifecycle and failures

This page covers what the capsule keeps, its runtime lifecycle, its failure model, and what is implemented today.

## Privacy and persistence

The lease (address, prefix, gateway, DNS server, lease time, server identifier)
lives in memory ([`lease.rs:24-30`](../src/state/lease.rs#L24-L30 "Lease")). A DISCOVER broadcast carries the MAC `net.l2` gives for the card, as the protocol requires
([`mac.rs:17`](../src/l2_client/mac.rs#L17 "read_mac"), [`acquire.rs:40`](../src/dora/acquire.rs#L40 "new_request")).

## Runtime lifecycle

`_start` initialises the heap, loops `setup::run` behind
`mk_yield` until `net.l2` and `net.ip` are both registered, then
`acquire_initial_lease` tries the DORA ladder up to sixteen times with a longer
`mk_yield` backoff between tries ([`main.rs:40-69`](../src/main.rs#L40-L69 "_start")). Once a lease is taken or the tries are spent it
serves its inbox ([`runner.rs:17-18`](../src/server/runner.rs#L17-L18 "net")).

## Failure model

A frame that fails header parsing is still answered, under the op and request id
it names ([`parse_req.rs:17-18`](../src/server/parse_req.rs#L17-L18 "parse")). A lease-changing op from any
sender but Settings gets `E_PERM` ([`runner.rs:17-18`](../src/server/runner.rs#L17-L18 "net")). During acquisition `wait_for` reads at most
`MAX_POLL_ITERATIONS` frames for the matching transaction id and gives up
otherwise, so the ladder retries rather than hanging ([`wait_reply.rs:26`](../src/dora/wait_reply.rs#L26 "MAX_POLL_ITERATIONS"),
[`wait_reply.rs:40-45`](../src/dora/wait_reply.rs#L40-L45 "wait_for")). `dhcp_payload` drops a reply unless it is a UDP datagram from port 67
to port 68 ([`extract.rs:17-18`](../src/frame/extract.rs#L17-L18 "dhcp_payload")) and its framing passes the checks
`net.ip` would make: the IPv4 header checksum, a total length, no fragment ([`ipv4.rs:17-18`](../src/frame/ipv4.rs#L17-L18 "IPv4")),
and the UDP checksum when the sender computed one ([`udp.rs:17-18`](../src/frame/udp.rs#L17-L18 "UDP")). If the heap cannot initialise at
start, `_start` calls `mk_exit(1)` ([`userland/capsule_net_dhcp/src/main.rs:35-37`](../src/main.rs#L35-L37 "heap_init")).

## Current implemented surface

The five ops of the [interface contract](contracts.md#interface-contract), each with a handler in `server/handlers`
([`ops.rs:19-23`](../src/protocol/ops.rs#L19-L23 "OP_HEALTHCHECK")), and the DORA ladder in `dora` ([`acquire.rs:40-49`](../src/dora/acquire.rs#L40-L49 "msg")).
`install` writes the lease into `net.ip` with `OP_SET_CONFIG` ([`install.rs:17-18`](../src/dora/install.rs#L17-L18 "install")) and the address
into `net.l2` with `OP_SET_IP` ([`set_ip.rs:24`](../src/l2_client/set_ip.rs#L24 "OP_SET_IP")). The capsule frames and
unframes Ethernet, IPv4 and UDP itself because it runs before `net.ip` has an address
([`dhcp_frame_tests.rs:17-18`](../../net_proofs/src/dhcp_frame_tests.rs#L17-L18 "DHCP")).

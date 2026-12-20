# capsule_net_dhcp: lifecycle and failures

This page covers what the capsule keeps, its runtime lifecycle, its failure model, and what is implemented today.

## Privacy and persistence

the lease (address, prefix, gateway, DNS server, lease time, server identifier)
lives in memory (`userland/capsule_net_dhcp/src/state/lease.rs`). nothing is written to storage and no
secret is held. a DISCOVER broadcast carries the MAC of the card on the wire, as the
protocol requires.

## Runtime lifecycle

`_start` (`userland/capsule_net_dhcp/src/main.rs`) initialises the heap, loops `setup::run` behind
`MkYield` until `net.l2` and `net.ip` are both registered, then
`acquire_initial_lease` tries the DORA ladder up to sixteen times with a longer
`MkYield` backoff between tries. once a lease is taken or the tries are spent it
serves inbox 0 forever (`userland/capsule_net_dhcp/src/server/runner.rs`). it is not restarted.

## Failure model

a frame that fails header parsing is still answered, under the op and request id
it names, or under zeros when it is too short. a lease-changing op from any
sender but Settings gets `E_PERM`. during acquisition `wait_for` reads at most
`MAX_POLL_ITERATIONS` frames for the matching transaction id and gives up
otherwise, so the ladder retries rather than hanging. `dhcp_payload`
(`userland/capsule_net_dhcp/src/frame/extract.rs`) drops a reply unless its framing passes the checks
`net.ip` would make: the IPv4 header checksum, a total length that covers the
header and fits the frame, no fragment, and the UDP checksum when the sender
computed one. if the heap cannot initialise at start, `_start` calls
`mk_exit(1)`.

## Current implemented surface

the five ops of the [interface contract](contracts.md#interface-contract), each with a handler in `userland/capsule_net_dhcp/src/server/handlers`, and the DORA
ladder in `userland/capsule_net_dhcp/src/dora` (`discover`, `request`, `acquire`, `install`, `release`).
`install` writes the lease into `net.ip` with `OP_SET_CONFIG` and the address
into `net.l2` with `OP_SET_IP`, both over `MkIpcCall`. the capsule frames and
unframes ethernet, IPv4 and UDP itself (`userland/capsule_net_dhcp/src/frame`) because it runs before
`net.ip` has an address.

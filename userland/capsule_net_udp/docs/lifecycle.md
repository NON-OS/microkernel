# capsule_net_udp: lifecycle and failures

This page covers what the capsule keeps, its runtime lifecycle, its failure model, and what is implemented today.

## Privacy and persistence

datagrams wait in memory until their owner reads them. nothing is logged or
written to storage, and no payload outlives the process.

## Runtime lifecycle

spawned by the verified path. `setup` resolves `net.ip` through
`MkServiceLookup` and waits until it is registered, then the server loop takes
requests off inbox 0 with `MkIpcRecvFrom`, serves each one, and answers with
`MkIpcReply`. it is long lived and holds the one endpoint open; it is not
restarted per request.

## Failure model

- unknown ops are answered with `E_BAD_OP`, never dropped; a dropped frame
  would leave the caller blocked forever.
- errnos (`userland/capsule_net_udp/src/protocol/errno.rs`): `E_NO_PORT`, `E_PORT_IN_USE`,
  `E_NO_IP_LINK`, `E_RX_EMPTY`, and the header errors `E_BAD_MAGIC`,
  `E_BAD_VERSION`, `E_BAD_LEN`.
- when a bind is refused, `take_dead` frees the ports of every client that has
  ended and the bind is tried once more, so a service that restarts can bind
  its own port again.
- a malformed frame is answered rather than dropped.

## Current implemented surface

the five ops of the [interface contract](contracts.md#interface-contract), served on inbox 0. UDP header build and parse with
checksum, the per-port rx ring, and the `net.ip` client that sends and pulls
one segment on demand (`userland/capsule_net_udp/src/ip_client`). nothing else: no second endpoint.

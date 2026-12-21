# capsule_net_udp: lifecycle and failures

This page covers what the capsule keeps, its runtime lifecycle, its failure model, and what is implemented today.

## Privacy and persistence

Datagrams wait in memory, in the receive ring of their port, until their owner reads them
([`bind.rs:17`](../src/state/bind.rs#L17 "BindEntry")).

## Runtime lifecycle

`setup` resolves `net.ip` by service lookup and pulls the current source address
([`setup.rs:17-19`](../src/setup.rs#L17-L19 "Bring")); `_start` retries it with yields until it succeeds, then the server loop takes
requests, serves each one, and answers ([`main.rs:17-18`](../src/main.rs#L17-L18 "_start"), [`runner.rs:17-18`](../src/server/runner.rs#L17-L18 "run")).

## Failure model

- Unknown ops are answered with `E_BAD_OP`, never dropped ([`runner.rs:61`](../src/server/runner.rs#L61 "E_BAD_OP")).
- Errnos: `E_NO_PORT`, `E_PORT_IN_USE`, `E_NO_IP_LINK`, `E_RX_EMPTY`, and the header errors `E_BAD_MAGIC`,
  `E_BAD_VERSION`, `E_BAD_LEN` ([`errno.rs:19-27`](../src/protocol/errno.rs#L19-L27 "E_OK")).
- When a bind is refused, `take_dead` frees the ports of every client that has
  ended and the bind is tried once more ([`bind.rs:39`](../src/server/handlers/bind.rs#L39 "take_dead")), so a service that restarts can
  bind its own port again.
- A malformed frame is answered rather than dropped ([`runner.rs:47-48`](../src/server/runner.rs#L47-L48 "parsed")).

## Current implemented surface

The five ops of the [interface contract](contracts.md#interface-contract) ([`runner.rs:55-59`](../src/server/runner.rs#L55-L59 "OP_HEALTHCHECK")). UDP header build and
parse with checksum ([`build.rs:17`](../src/udp/build.rs#L17 "build")), the per-port receive ring, and the `net.ip` client that sends and
pulls one segment on demand ([`mod.rs:17`](../src/ip_client/mod.rs#L17 "net")).

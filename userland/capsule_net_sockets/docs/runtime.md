# capsule_net_sockets: runtime

How the socket layer starts and runs, how it fails, what it implements, its wire and state, and its operating rules.

## Runtime lifecycle

spawned by the verified path. it looks up `net.tcp`, `net.udp` and `net.dns`
once at setup, and `net.nym` again on use until it appears. the server loop
takes a request with `MkIpcRecvFrom`, dispatches it, and answers with
`MkIpcReply`. a stream connect does not block the service: it is recorded as
pending and the loop polls `net.tcp` every `PENDING_POLL_MS` until it is up,
fails or eight seconds pass. it is long lived and holds the one endpoint open.

## Failure model

- unknown ops are answered with `E_BAD_OP`, never dropped
  ([`src/server/runner.rs`](../src/server/runner.rs)).
- explicit errors for bad handle, table full and wrong socket state; errnos in
  [`src/protocol/errno.rs`](../src/protocol/errno.rs).
- on a mixnet socket, `OP_CONNECT_HOST` refuses any non-address name with
  `E_NAME_REFUSED` (15) and never asks `net.dns`: a mixnet frame carries an
  address, so a name could only reach the exit after a lookup in the clear.
  On a stream or datagram socket the same refusal holds unless the chosen
  network (`Field::NetworkRoute` in the policy store) is Direct; a store that
  does not answer is not Direct (`direct_chosen`,
  [`src/server/handlers/connect/handle_host.rs`](../src/server/handlers/connect/handle_host.rs)).
- a datagram `OP_BIND` that net.udp refuses because the chosen network is
  not Direct (net.core answers `E_REFUSED`,
  [`userland/capsule_net_core/src/server/handlers/udp/dispatch.rs:35`](../../capsule_net_core/src/server/handlers/udp/dispatch.rs#L35 "clear_send_allowed"))
  is answered `E_ROUTE_REFUSED`, the code 15 of `E_NAME_REFUSED`, EACCES
  to every runtime
  ([`src/protocol/errno.rs:41`](../src/protocol/errno.rs#L41 "E_ROUTE_REFUSED"),
  [`src/server/handlers/bind.rs:85`](../src/server/handlers/bind.rs#L85 "datagram_try")),
  and a bind to port 0 stops at that first refusal
  ([`src/server/handlers/ephemeral.rs:64`](../src/server/handlers/ephemeral.rs#L64 "Refused")).
  A net.udp that does not answer stays `E_NO_TRANSPORT`.
- a client that ended without closing its sockets has them freed, releasing
  their transports through the close handler `release`.
- a malformed frame is answered rather than dropped.
- `OP_LISTEN` opens a network listener only for the pid the service
  registry names as nsh.front (`listen_who.rs`), and only while the chosen
  network is Direct (`listen_route.rs`): such a listener takes connections
  from outside any mixnet. net.core takes a listen only from net.sockets and
  only on Direct, and release and production kernels refuse nsh.front. Any
  the listen of other sender is for loopback alone ([`src/loopback/listen.rs`](../src/loopback/listen.rs)).
- loopback, 127.0.0.0/8, is carried here (`src/loopback/`): a datagram goes
  into the queue of the socket bound to its port, and a stream connect pairs
  at once with the loopback listener on its port, whose ACCEPT takes it, or
  is refused with `E_CONN_REFUSED` (19). net.core, net.tcp and net.udp are
  never asked, whatever network is chosen. Bounds (`loopback/rules.rs`):
  64 datagrams or 128 KiB held per socket, 64 KiB unread per stream (a send
  past it waits for a read), 16 waiting connections per listener, and per
  process 8 loopback listeners and 64 loopback streams.

## Current implemented surface

the fourteen ops above, served on inbox 0. the per-pid handle table
(`src/sockets/`), the stream, datagram, mixnet and name clients
(`src/clients/`), the pending-connect poller
(`src/server/handlers/connect/pending/`), the mixnet framing
(`src/server/handlers/mixnet_frame/`) and the reaper
([`src/server/handlers/reap.rs`](../src/server/handlers/reap.rs)).

## Wire format

the 20 byte little-endian request/reply header, from [`src/protocol/header.rs`](../src/protocol/header.rs),
is the one the stack shares:

```text
offset  size  field
0       4     magic = 0x4E534B54 ("NSKT")
4       2     version = 1
6       2     op
8       2     errno (reply only; zero in a request)
10      2     reserved
12      4     request_id
16      4     payload_len
20      ...   payload
```

the body of each op follows the header: `OP_SOCKET` names family and kind,
`OP_CONNECT` and `OP_CONNECT_HOST` carry the target, `OP_SEND` and `OP_RECV` the
bytes. the writes of a mixnet socket are framed into bodies of at most `MAX_BODY`
bytes before they reach `net.nym`.

## State ownership

the handle table (`src/sockets/table/`) holds the owner pid of each socket, kind,
addresses and transport handle, keyed by pid and handle. it holds `TABLE_CAP`,
256, sockets with at most `PER_PID_MAX`, 128, per client. the kernel owns no
socket state; the transports own the connection and port state behind the
handles.

## Operating rules

- scope socket handles to caller identity; a request answers only its owner.
- route all transport work to `net.udp`, `net.tcp`, `net.dns` or `net.nym`.
- return explicit errors for bad handle, table full and wrong socket state.
- hold one client to `PER_PID_MAX` sockets, half the table, so no client can
  refuse every other socket on the machine.
- free the sockets of a client that ended without closing them, releasing their
  transports: looked for every two seconds while requests arrive, and at once
  when a socket cannot be opened ([`src/server/handlers/reap.rs`](../src/server/handlers/reap.rs)).
- answer unknown ops with `E_BAD_OP`.
- do not introduce Linux-shaped socket syscalls.

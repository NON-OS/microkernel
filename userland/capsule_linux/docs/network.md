# capsule_linux: network

How the sockets of a guest stay inside the family, and how a stream reaches an address outside it; part of [capsule_linux](../README.md).

## Network

The sockets of a guest stay inside the family, except a stream to an address outside
127.0.0.0/8. That stream follows the network the person chose, read for each connection the
way every capsule holding Network reads it: `nonos_route_link` pick over the policy store
default network and the anonymity networks that run (`net/guest_route.rs`). `net/routed/`
opens and carries it.

- The host goes by name. A name the guest looked up was answered here with a stand-in address
  in 100.64.0.0/10 (`net/dns/`); a connect to that address goes as the name, unresolved, and the
  exit resolves it. A literal address goes as its dotted quad. Nothing on this machine looks a
  name up, and nothing is ever sent in the clear.
- Tor: a net.anon stream, opened through its handle front (`net/routed/tor.rs`); once
  open the socket holds it as its own net.anon stream (`net/anon_*.rs`).
- Nym: one of the named streams of net.socks5, opened as the stream of an install is on Route::Nym,
  by `nonos_route_link` opening (`RouteOpening::begin_on`: a reset, the SOCKS5 greeting, a
  CONNECT naming the host as a DOMAINNAME, ATYP 3), and carried in slices of 50 ms so no guest
  waits on another (`net/routed/nym.rs`, `link.rs`, `pump.rs`). This capsule is one caller
  for every guest, so each stream names its own stream number at the proxy, 1 to 7: an eighth
  at once is ENOBUFS. net.sockets' mixnet socket is never used: its frames carry an address and
  refuse every name, which left a guest with no way to reach a host by name over Nym.
- Direct: Nym as well. A guest never reaches the network directly, whatever the default. That
  is deliberate (`net/guest_route.rs`).
- A close does not lose what was written. A Nym stream closed, or left by a guest that exits,
  with written bytes net.socks5 has not taken yet is kept, held by no socket, and carried on by
  the serve loop until they have gone, in order and once, for 10 s at most; when the family
  ends, the capsule carries them before it exits (`net/routed/closing.rs`, `linger.rs`,
  `queue.rs`). What came back unread is dropped, and SO_LINGER of 0 s drops the queue too, as
  The reset of Linux does. On Tor nothing is queued here: a write is told only what net.anon has
  already sent as RELAY_DATA, and the RELAY_END of the close follows it on the same circuit.
- Not ready yet: a default the policy store does not give (no store yet, or the restore not
  done), a network whose service has not registered, or net.anon with no directory, link or
  circuit, is asked again each second, up to the 45 s the open of an install allows
  (`nonos_route_link` OPEN_MS), and is then ENETUNREACH (`net/routed/retry.rs`). A default
  that cannot be read never becomes Nym. A blocking connect waits; a non-blocking one is
  EINPROGRESS and is told by POLLOUT and SO_ERROR, as on Linux. A destination that refuses (the
  the policy of the exit, the host, no exit for it) is refused at once and not asked again, and no
  failure on one network is answered by trying another.
- When a stream cannot open, the Terminal window of the run says so in one line, naming the
  network and a reason and never the host or the port, for example
  `[LINUX] net: Nym could not open a stream: the Nym mixnet is not connected yet`
  (`net/routed/line.rs`, `said.rs`). It is a private write to the window of the run, which never
  reaches serial; a run on no terminal says it on the debug channel, which a release keeps off
  serial.

A family holding NET_ANON also has a SOCKS endpoint at 127.0.0.1:9050, unless one of its own
sockets listens there (`net/routed/endpoint.rs`). It takes SOCKS5 with no authentication,
SOCKS4 and SOCKS4a, CONNECT only, to an IPv4 address or a name (`net/routed/socks/`). IPv6 is
refused with reply 8, BIND and UDP ASSOCIATE with reply 7, and a request longer than 512 bytes
is refused. A whole CONNECT is held to the same policy and route as a plain connect, and opens
on the chosen network by name: a name stays a name, a stand-in address goes back to being its
name, a literal address goes as its dotted quad. The reply is success once the stream is open,
or general failure, not allowed, network unreachable, host unreachable or connection refused
from why it did not; then the socket of the guest is the stream. No line names the destination, only
its length. So a program that speaks SOCKS needs nothing else, for example
`monero-wallet-cli --proxy 127.0.0.1:9050 --daemon-address <node>:18089`.

Datagrams outside the family stay ENETUNREACH, binds and listens outside loopback EACCES, a
raw internet socket EPERM (`net/policy.rs`), and any family but AF_INET and AF_UNIX, packet
sockets among them, EAFNOSUPPORT (`net/socket.rs`). net.anon has no half-close, so shutting only
the writing side of a Tor stream is EOPNOTSUPP, and a stream on Nym has none at all;
shutting both sides of a Tor stream closes it. A connect over Tor returns once net.anon
has sent the exit its BEGIN, so a far end that refuses is reported by the first read, as
ECONNREFUSED. net.anon gives one
caller at most 16 streams and this capsule is one caller for all its guests: a connect past
that is ENOBUFS. net.anon cannot be asked whether bytes wait without taking them, so a poll
or read takes them into the buffer of the socket, which never holds more than one 32 KiB reply
(`net/sock/anon_rx.rs`).

No role but install holds Network. The kernel lets this capsule, as a ForeignExec holder,
send to net.socks5 and net.anon alone among the network services
(`src/services/registry/policy.rs`, `admits_foreign`), and each of them serves its streams
only once the guest family holds a grant there. At the first stream of the family through a front
this capsule asks for one ([`src/linux/net/grant`](../src/linux/net/grant)): by the policy of its program, which the front
holds to the measurements the kernel recorded for the family (the policy and the program,
both verified by the start after the guest exists), or by the box of the run. A refused grant makes
the connect ENETUNREACH. The whole design is [`design/network-grant.md`](../design/network-grant.md).

A policy whose `net_dests_hash` names a destination list reaches only what the list allows,
the address or the name the guest looked up, on the ports it names (`app/reach.rs`,
`nonos_linux_policy::dests`). After an exec it is held to every list on the way, two at most;
a third takes NET_ANON away. Only a vendor row carries its list today (`dests=` in
`policies.txt`); a policy naming a list this capsule does not hold is served without NET_ANON.

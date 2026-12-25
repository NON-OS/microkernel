# net_core_proofs

Host-runnable proofs for `net.core` request header decode. The crate includes
the `src/protocol/` of the capsule, `userland/capsule_net_core/src/server/parse_req.rs`,
`userland/capsule_net_core/src/server/runner/refuse.rs` and `userland/capsule_net_core/src/server/respond.rs` by `#[path]` and runs it over a stand-in
`nonos_libc` (`net_proofs/shim`) that keeps each reply, so what is tested is
the code that ships.

- Whatever bytes a client sends, `parse` either accepts a request or refuses
  it, and a refused frame is answered: under the op and request id it names,
  or under zeros when it is too short to name them. Before this a frame too
  short to hold a header was dropped and its caller waited out its whole call
  timeout.
- A DNS lookup, asked as net.core asks it over smoltcp's DNS socket with
  the resolver played by the test (`src/dns/one_reply.rs`), takes an address
  only from the server's port 53, to its query's port, with its id, its
  question and a record for its name. A reply to another name or type, from
  anyone else or cut short at any length is waited past, and a damaged reply
  gives only an address it carried (`src/dns/reply_tests.rs`; the
  `net_dns_reply` fuzz target runs it on any bytes).
- With no DHCP server answering, the client asks every ten seconds for half
  a minute and then less often, up to once a minute, saying each longer
  wait on the log; a lease or another link starts it at ten seconds again.
  smoltcp alone asked every ten seconds for as long as no server answered
  (`src/dhcp/backoff_tests.rs`).
- The DHCP client, with the server played by the test
  (`src/dhcp/exchange.rs`), takes a lease only from an OFFER and an ACK to
  its own transaction. A NAK gives none, a reply is read only as far as
  its whole options, so no value comes from half an option, and a damaged
  reply gives only an address, router and resolver it carried
  (`src/dhcp/exchange_tests.rs`; the `net_dhcp_reply` fuzz target runs it
  on any bytes).
- A router advertisement, a neighbour solicitation, and an IPv6 frame of
  any bytes, malformed, cut short or by the tens of thousands in one poll,
  are dropped at the Ethernet header by a stack built without IPv6:
  nothing is answered, no address is taken, and nothing is left for the
  next poll (`src/dhcp/ipv6_inbound_tests.rs`; the `net_ipv6_inbound` fuzz
  target runs it on any bytes).
- No name is asked of the local network: net.core is built without
  multicast DNS, a `.local` name, like a `.onion` one, is asked of no
  server and is said in one line that does not name it, and no LLMNR or
  NetBIOS group, port or name appears in its source
  (`src/dns/discovery_tests.rs`, `src/dns/privacy_tests.rs`).

- The Wi-Fi state the bar reads with no lease bound (`OP_WIFI`, 7, one
  byte: 0 not known, 1 no card, 2 off, 3 searching, 4 joining, 5 joined) is
  answered from a byte autojoin keeps where it already looks at the card,
  with no driver call while net.core serves and no network name kept
  (`src/autojoin_tests/wifi_state_tests.rs`).
- A saved network lost on its own is joined again: the first try 2 s after
  the loss, each wait twice the last up to a minute, then a try every
  minute without end; the network heard again by the background scan is
  tried at once, so one back after an hour is joined within 30 s, and
  hearing it never makes the tries come faster than the back-off
  (`src/autojoin_tests/rejoin.rs`, `src/autojoin_tests/heard.rs`,
  `src/autojoin_tests/leave.rs`).
- Whether the bound network wants a sign-in (`OP_SIGN_IN`, 8, one byte)
  is said only when a public name came back with one of the network's own
  addresses and no public one since, on that lease alone; nothing is sent
  or opened for it (`src/dns/reach_tests.rs`).

Not covered here: the rest of the capsule. The connection and port tables are in
`net_proofs` (`core_table_tests.rs`).

Run: `cd userland/net_core_proofs && cargo test --release`. `nix flake check` runs it as
`proofs-net_core_proofs` (`tools/nix/checks.nix`): `cargo test --release` with overflow
checks on, then clippy; CI runs `nix flake check` in `.github/workflows/verify.yml`.

See [the network stack](../../docs/using/wifi-and-networking.md) and
[proofs](../../docs/overview/proving-the-kernel.md).

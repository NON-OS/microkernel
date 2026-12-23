# nsh.front / nsh.attest: ports, the clearnet listener and the build

This page lists the ports the capsules use, the rule for the clearnet listener against the mixnet, and how the crates build.

## Ports

- **TCP listener (the network port clients dial):** `nsh.front` binds
  `0.0.0.0:2222` (the nsh/1 default, as the `nshd` dev host uses;
  [`userland/capsule_nsh_front/src/server.rs:34`](../../userland/capsule_nsh_front/src/server.rs#L34 "LISTEN_PORT")). net.sockets opens a
  listener only for nsh.front, by the pid the service registry names
  ([`userland/capsule_net_sockets/src/server/handlers/listen_who.rs:25`](../../userland/capsule_net_sockets/src/server/handlers/listen_who.rs#L25 "listener_allowed")), and only while the route is Direct
  ([`userland/capsule_net_sockets/src/server/handlers/listen_route.rs:28`](../../userland/capsule_net_sockets/src/server/handlers/listen_route.rs#L28 "listen_route")).
- **One session at a time.** nsh.front serves one connection to
  completion before taking the next. While a session runs it asks the
  listener every 250 ms ([`userland/capsule_nsh_front/src/turn_away.rs:33`](../../userland/capsule_nsh_front/src/turn_away.rs#L33 "ASK_EVERY_MS")) for a newcomer and tells each one a plaintext
  `ABORT(BUSY)`, the nsh/1 answer from a host at its connection limit, so the
  client says the host is serving all the sessions it takes instead of
  waiting out its handshake timeout. Each newcomer told is held, its bytes
  read and dropped, until it closes or 2 s pass
  ([`userland/capsule_nsh_front/src/turn_away.rs:35`](../../userland/capsule_nsh_front/src/turn_away.rs#L35 "HOLD_MS")), so the close does not reset
  the connection before the answer is read; at most 4 are held
  ([`userland/capsule_nsh_front/src/turn_away.rs:37`](../../userland/capsule_nsh_front/src/turn_away.rs#L37 "HELD_MAX")), and one
  more is closed as soon as it is told. A connection the host cannot start
  a session for (its role table or bounds do not open) is told `BUSY` the
  same way ([`userland/capsule_nsh_front/src/session.rs:27`](../../userland/capsule_nsh_front/src/session.rs#L27 "BUSY"), [`userland/capsule_nsh_front/src/newcomers.rs:17`](../../userland/capsule_nsh_front/src/newcomers.rs#L17 "BUSY")).
- **Refusals on the serial line.** The client is told one reason code at
  most, and nothing for some refusals (nsh-v1-refusals.md). nsh.front
  writes the server whole `Why` for each one, a line
  `[NSH-FRONT] refused or ended: Login(Expired)`, on the
  serial console of a development image ([`userland/capsule_nsh_front/src/refused_said.rs:30`](../../userland/capsule_nsh_front/src/refused_said.rs#L30 "format")); a failed relay
  to nsh.attest has its own `[NSH-FRONT] attest relay` line
  ([`userland/capsule_nsh_front/src/relay_said.rs:61`](../../userland/capsule_nsh_front/src/relay_said.rs#L61 "extend_from_slice")). An image
  without capsule serial output writes neither: the Debug capability is
  optional ([`userland/capsule_nsh_front/Capsule.mk:23`](../../userland/capsule_nsh_front/Capsule.mk#L23 "CAPSULE_OPTIONAL_CAPS")).
- **IPC service ports (kernel endpoints, a separate namespace from TCP):**
  `nsh.attest` = service 4486 / reply 4487
  ([`userland/capsule_nsh_attest/Capsule.mk:17`](../../userland/capsule_nsh_attest/Capsule.mk#L17 "CAPSULE_SERVICE_ENDPOINT")); `nsh.front` = service 4488 / reply
  4489 ([`userland/capsule_nsh_front/Capsule.mk:16`](../../userland/capsule_nsh_front/Capsule.mk#L16 "CAPSULE_SERVICE_ENDPOINT")).

## The clearnet listener and the mixnet rule

NØNOS sends its network traffic over the mixnet. nsh.front is the one
exception: in the `standard` and `server` profiles and in a development
image it binds a clearnet TCP listener on `0.0.0.0:2222` through the
Direct route of net.sockets ([`tools/nix/config.nix:121`](../../tools/nix/config.nix#L121 "privacy")).

- **Where it is reachable.** The dev image boots under QEMU with user-mode
  networking. The guest only interface is the emulated NIC behind the QEMU
  NAT, which accepts no inbound connection except through a host port
  forward. `nix run .#qemu -- --forward 2222:2222` adds one bound to the
  loopback of the host (`hostfwd=tcp:127.0.0.1:2222-:2222`;
  [`tools/nonos_qemu/machine.py:171`](../../tools/nonos_qemu/machine.py#L171 "hostfwd")), so the listener is
  reachable from the test machine only, never from its public address. Do not
  use the make variable `QEMU_NET_MODE=hostfwd` for this: it binds its forwards on every
  host interface ([`mk/10-qemu.mk:141`](../../mk/10-qemu.mk#L141 "QEMU_NET")), and it already takes host port 2222 for the guest port
  22 ([`mk/10-qemu.mk:37`](../../mk/10-qemu.mk#L37 "QEMU_HOST_SSH_PORT")).
- **Only with `nonos-server`.** The `standard` and `server` profiles carry
  the capsules through `nonos-server`
  ([`tools/nix/config.nix:41`](../../tools/nix/config.nix#L41 "kernel")). A kernel built with
  `nonos-release`, or with `nonos-production` outside a development twin,
  refuses to compile with either capsule unless `nonos-server` is on
  ([`src/lib.rs:34`](../../src/lib.rs#L34 "compile_error")), and a build config that turns
  them on with neither `nonos-server` nor the development loader is
  refused ([`tools/nix/config.nix:382`](../../tools/nix/config.nix#L382 "assertMsg")). A development twin
  (`nonos-dev-twin` with `nonos-dev-attest`) can carry them.
  `make check-nsh-release-refused` proves the refusal for each feature in
  both postures, and
  checks that it is this refusal that stops the build, not some other error
  ([`mk/56-nsh-release.mk:28`](../../mk/56-nsh-release.mk#L28 "check-nsh-release-refused")).
- **The Direct route.** net.sockets opens a listener only when the chosen
  network is Direct. Under Nym or Tor,
  OP_LISTEN is refused with no transport ([`userland/capsule_net_sockets/src/server/handlers/listen_route.rs:32`](../../userland/capsule_net_sockets/src/server/handlers/listen_route.rs#L32 "E_NO_TRANSPORT")) and nsh.front keeps reopening
  without ever listening ([`userland/capsule_nsh_front/src/server.rs:36`](../../userland/capsule_nsh_front/src/server.rs#L36 "REOPEN_WAIT_MS")). An image that serves nsh must be set to Direct.
- **No host-side record.** nsh.front holds no filesystem capability
  ([`userland/capsule_nsh_front/Capsule.mk:19`](../../userland/capsule_nsh_front/Capsule.mk#L19 "CAPSULE_REQUIRED_CAPS")) and keeps
  no session record in this version: the record the server hands it is
  dropped ([`userland/capsule_nsh_front/src/shell.rs:77`](../../userland/capsule_nsh_front/src/shell.rs#L77 "_")). The client receives the whole signed record at the session end
  and keeps it with `--records` (`nsh-v1-record.md`, "Keeping records on a
  host").
- **Before a real host.** A host that accepts nsh/1 on a public network
  needs a decision on the mixnet rule: nsh over the mixnet, or a documented
  exception. That decision is not made here.

## Build

Every crate builds from committed files alone, for the guest target
(`../x86_64-nonos-user.json`, `-Zbuild-std=core,alloc`): there is no
identity directory and no `include_bytes!` in nsh.front
([`userland/nsh_front_proofs/src/tests/no_identity.rs:45`](../../userland/nsh_front_proofs/src/tests/no_identity.rs#L45 "nsh_front_compiles_in_no_identity_and_holds_no_secret_key")). The kernel carries the capsules
through `nonos-server` or in a development twin; `make
check-nsh-release-refused` proves the gate (nsh-server-runbook.md,
section 1).

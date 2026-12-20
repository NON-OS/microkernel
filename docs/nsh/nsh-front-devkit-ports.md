# nsh.front / nsh.attest: ports, the clearnet listener and the build

This page lists the ports the capsules use, the rule for the clearnet listener against the mixnet, and how the crates build.

## Ports

- **TCP listener (the network port clients dial):** `nsh.front` binds
  `0.0.0.0:2222` (the nsh/1 default, as the `nshd` dev host uses). Binding a
  non-loopback address requires the Direct route; a test or VPS guest serving nsh
  has it. **nsh.front is the first in-guest capsule to open a `net.sockets`
  listener** (OP_SOCKET/OP_BIND/OP_LISTEN/OP_ACCEPT); only net.sockets' own
  tests have exercised that server path before, so a boot test is also the
  first exercise of inbound TCP for a guest caller, verify it there.
- **One session at a time.** nsh.front serves one connection to
  completion before taking the next. While a session runs it asks the
  listener every 250 ms for a newcomer and tells each one a plaintext
  `ABORT(BUSY)`, the nsh/1 answer from a host at its connection limit, so the
  client says the host is serving all the sessions it takes instead of
  waiting out its handshake timeout. Each newcomer told is held, its bytes
  read and dropped, until it closes or 2 s pass, so the close does not reset
  the connection before the answer is read; at most 4 are held, and one
  more is closed as soon as it is told. A connection the host cannot start
  a session for (its role table or bounds do not open) is told `BUSY` the
  same way (`capsule_nsh_front/src/turn_away.rs`, `newcomers.rs`).
- **Refusals on the serial line.** The client is told one reason code at
  most, and nothing for some refusals (nsh-v1-refusals.md). nsh.front
  writes the server whole `Why` for each one, a line
  `[NSH-FRONT] refused or ended: Login(Expired)`, on the
  serial console of a development image (`capsule_nsh_front/src/refused_said.rs`); a failed relay
  to nsh.attest has its own `[NSH-FRONT] attest relay` line. An image
  without capsule serial output writes neither.
- **IPC service ports (kernel endpoints, a separate namespace from TCP):**
  `nsh.attest` = service 4486 / reply 4487; `nsh.front` = service 4488 / reply
  4489. Both were free in the `44xx` net block.

## The clearnet listener and the mixnet rule

NØNOS sends its network traffic over the mixnet. nsh.front is the one
exception, and only in a development image: it binds a clearnet TCP listener
on `0.0.0.0:2222` through net.sockets' Direct route.

- **Where it is reachable.** The dev image boots under QEMU with user-mode
  networking. The guest only interface is the emulated NIC behind the QEMU
  NAT, which accepts no inbound connection except through a host port
  forward. `nix run .#qemu -- --forward 2222:2222` adds one bound to the
  loopback of the host (`hostfwd=tcp:127.0.0.1:2222-:2222`), so the listener is
  reachable from the test machine only, never from its public address. Do not
  use the make variable `QEMU_NET_MODE=hostfwd` for this: it binds its forwards on every
  host interface, and it already takes host port 2222 for the guest port
  22.
- **Never in a release.** No profile in `tools/nix/config.nix` lists
  `nonos-capsule-nsh-front` or `nonos-capsule-nsh-attest`, and a kernel
  built with `nonos-release` (every profile whose loader is not the
  development one) or with `nonos-production` and no `nonos-dev-attest`
  (every `microkernel-<capsule>` production profile) refuses to compile with
  either one (`src/lib.rs`). A development twin keeps `nonos-production` from
  its desktop features and adds `nonos-dev-attest`, so it can carry them.
  `make check-nsh-release-refused` proves the refusal for each feature in
  both postures, and
  checks that it is this refusal that stops the build, not some other error.
- **The Direct route.** net.sockets opens a listener only when the chosen
  network is Direct, as it allows a name lookup. Under Nym or Tor,
  OP_LISTEN is refused with no transport and nsh.front keeps reopening
  without ever listening. A dev image that serves nsh must be set to Direct.
- **No host-side record.** nsh.front holds no filesystem capability and keeps
  no session record in this version: the record the server hands it is
  dropped. The client receives the whole signed record at the session end
  and keeps it with `--records` (`nsh-v1-record.md`, "Keeping records on a
  host").
- **Before a real host.** A host that accepts nsh/1 on a public network
  needs a decision on the mixnet rule: nsh over the mixnet, or a documented
  exception. That decision is not made here.

## Build

Every crate builds from committed files alone, for the guest target
(`../x86_64-nonos-user.json`, `-Zbuild-std=core,alloc`): there is no
identity directory and no `include_bytes!` in nsh.front
(`nsh_front_proofs`, `no_identity`). The kernel carries the capsules
through `nonos-server` or in a development twin; `make
check-nsh-release-refused` proves the gate (nsh-server-runbook.md,
section 1).

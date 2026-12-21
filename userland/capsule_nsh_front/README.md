# capsule_nsh_front

## Role

`capsule_nsh_front` is `nsh.front`, the network-facing half of the nsh/1
server. It listens on a `net.sockets` stream, drives the sans-IO `nsh_server`
for each connection, and serves a minimal shell behind the sealed session. For
the attestation challenge, the host signatures and the machine records it
asks `nsh.attest`, which holds the keys. It holds no host secret itself
([`main.rs:17-22`](src/main.rs#L17-L22 "nsh")). It serves one connection at a time on TCP
port 2222; a newcomer meanwhile is told `BUSY`
([`server.rs:34-46`](src/server.rs#L34-L46 "LISTEN_PORT"),
[`newcomers.rs:40`](src/newcomers.rs#L40 "busy")).

The protocol is in [nsh/1](../../docs/nsh/README.md), and the first boot of the server profile, seal and enrolment are in the
[runbook](../../docs/nsh/nsh-server-runbook.md).

## Microkernel contract

Set in [Capsule.mk](Capsule.mk#L16-L17 "CAPSULE_SERVICE_ENDPOINT"):

```text
CAPSULE_REQUIRED_CAPS = 0x0000001D
service    nsh.front                     (service:4488)
reply      endpoint.nsh.front.reply      (reply:4489)
```

The manifest grants `CoreExec`, `Network`, `IPC` and `Memory`, and nothing
else ([Capsule.mk](Capsule.mk#L19 "CAPSULE_REQUIRED_CAPS"),
[`caps.toml:6-10`](../../abi/caps.toml#L6-L10 "CORE_EXEC")). It does not grant `AttestRead`, so
it cannot read the attestation document or the TPM; it can only ask `nsh.attest` for them
([`spawn.rs:38`](../../src/userspace/capsule_nsh_front/spawn.rs#L38 "AttestRead")). `Debug` is
granted only to a build that compiles `capsule-serial-debug`
([`spawn.rs:56`](../../src/userspace/capsule_nsh_front/spawn.rs#L56 "serial_debug_cap")).

The kernel starts the capsule only when the image is built with
`nonos-capsule-nsh-front` ([`spawn_nsh.rs:37`](../../src/userspace/init/spawn_plan/network/spawn_nsh.rs#L37 "nonos")),
which the `nonos-server` feature turns on ([`Cargo.toml:512`](../../Cargo.toml#L512 "nonos")). Setup
waits for its two peers, `net.sockets` and `nsh.attest`, and opens the listener before it takes
the first client ([`setup.rs:36-44`](src/setup.rs#L36-L44 "wait"),
[`server.rs:40-41`](src/server.rs#L40-L41 "setup")).

## Layout

| File | What it holds |
|---|---|
| `main.rs`, `setup.rs`, `server.rs` | startup, waiting for the two peers, the listener and the accept loop ([main.rs](src/main.rs#L62 "_start"), [setup.rs](src/setup.rs#L36 "wait"), [server.rs](src/server.rs#L39 "run")) |
| `session.rs`, `accepted.rs`, `read.rs` | one connection driven through `nsh_server`, and what each accept and read means ([session.rs](src/session.rs#L17 "nsh_server"), [accepted.rs](src/accepted.rs#L17 "accept"), [read.rs](src/read.rs#L17 "read")) |
| `newcomers.rs`, `turn_away.rs`, `unready.rs`, `limits.rs` | `BUSY` for newcomers, why the host cannot serve yet, and the time bounds on a connection ([newcomers.rs](src/newcomers.rs#L17 "BUSY"), [turn_away.rs](src/turn_away.rs#L17 "Connections"), [unready.rs](src/unready.rs#L17 "Why"), [limits.rs](src/limits.rs#L17 "bounds")) |
| `sock.rs`, `net_ask.rs`, `net_rule.rs` | the client of `net.sockets`, and the `nslookup` and `ping` a session may ask for ([sock.rs](src/sock.rs#L17 "net"), [net_ask.rs](src/net_ask.rs#L17 "nslookup"), [net_rule.rs](src/net_rule.rs#L17 "Direct")) |
| `attest.rs`, `host.rs`, `relay.rs`, `reply.rs` | the calls relayed to `nsh.attest`: the attestation bridge, the keys of the host as this capsule reaches them (never the keys), and the reply checks ([attest.rs](src/attest.rs#L17 "bridge"), [host.rs](src/host.rs#L17 "keys"), [relay.rs](src/relay.rs#L17 "nsh"), [reply.rs](src/reply.rs#L17 "reply")) |
| `records.rs`, `marks.rs`, `clock.rs` | the records of the machine for one connection, the newest role table and revocation list served, and the host clock ([records.rs](src/records.rs#L17 "records"), [marks.rs](src/marks.rs#L17 "role"), [clock.rs](src/clock.rs#L17 "clock")) |
| `shell.rs`, `shell_host.rs`, `procs.rs` | the shell behind the session (`nonos_shell::term`: the line editor and the shared session), what it may ask of this machine, and the process table for `ps` ([shell.rs](src/shell.rs#L17 "shell"), [shell_host.rs](src/shell_host.rs#L17 "shell"), [procs.rs](src/procs.rs#L17 "ps")) |
| `hello.rs`, `session_start.rs` | how long a connection may stay silent once served, and the server for one connection built from the host keys and the records ([hello.rs](src/hello.rs#L17 "silent"), [session_start.rs](src/session_start.rs#L18 "server")) |
| `rng.rs`, `refused_said.rs`, `relay_said.rs` | the entropy the server signs with, and the serial lines for a refusal and for a failed relay ([rng.rs](src/rng.rs#L17 "entropy"), [refused_said.rs](src/refused_said.rs#L17 "serial"), [relay_said.rs](src/relay_said.rs#L17 "serial")) |

## Proofs

The server is proved against the client, in memory and over TCP, by
`userland/nsh_server_proofs` ([lib.rs](../nsh_server_proofs/src/lib.rs)).

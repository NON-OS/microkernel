# nsh.front / nsh.attest: architecture

This page covers how nsh.front and nsh.attest split the work of an in-guest nsh/1 host.

## Architecture

nsh/1 attests the **host** (the NØNOS machine). The kernel forbids a TPM quote
(`MkAttestDoc`) to any process that holds `Network`
(`src/syscall/caps/checks/system.rs`: `grants(AttestRead) && !reaches_network()`).
So the host is split across two capsules:

- **`nsh.front`**, holds `Network` (and IPC, Memory, CoreExec), not
  `AttestRead`. It listens on a `net.sockets` stream socket, drives the sans-IO
  `nsh_server` state machine per connection, relays the 32-byte
  attestation challenge of each handshake to `nsh.attest` over IPC, and runs a minimal in-guest
  shell behind the sealed session.
  Crate: `userland/capsule_nsh_front` (bin `nsh_front`).
- **`nsh.attest`**, holds `AttestRead`, Crypto and FileSystem (and IPC,
  Memory, CoreExec), not `Network`. It answers one measured caller,
  `nsh.front`, turning a challenge into the kernel real NONOSATT v5
  document (`sys_attest_doc`) and the registry (`sys_attest_entries`). It
  also holds the host hybrid keys, which the machine makes at its first
  boot and seals to its TPM, signs each digest the server of nsh.front asks it
  to, and reads the enrolment of the machine itself, role table and revocation list
  for each connection (nsh-server-runbook.md, sections 3 to 5). Because it has no network, the quote never
  leaves the machine through it; because `nsh.front` has no `AttestRead`, it
  can never fetch a quote itself. The quote `nsh.front` presents is bound to
  that session transcript and host keys, so it is useless to anyone else.
  Crate: `userland/capsule_nsh_attest` (bin `nsh_attest`).

The IPC between them is `userland/nsh_front_wire` (a 12-byte header + body,
shared so the format cannot drift). `nsh.attest` only answers the pid the
kernel bound the `nsh.front` service name to ([`userland/capsule_nsh_attest/src/caller.rs:36-43`](../../userland/capsule_nsh_attest/src/caller.rs#L36-L43 "is_front")).

The session shell (`capsule_nsh_front/src/shell.rs`) is the shared NØNOS shell
behind a terminal (`nonos_shell::term`): the line editor every NØNOS shell types
into and the command language the GUI terminal reads: pipes and the filters
after `|`, `if`/`for`/`while`, variables, aliases and history. The
terminal of the client is in raw mode, so every key reaches the editor, which echoes and
draws it: a two-line prompt, colours as the line is typed, history
suggestions, Tab completion with a menu, Ctrl-R, commands over several lines.
`WINDOW` frames size it. A command is recorded once, whole, before its output; the keys that
made it are drawn, never recorded as commands. Command output reaches the
terminal with every control character but the line end and tab shown escaped
(`nonos_shell::term::visible`), so no command, and no name it prints, can send
the client terminal an escape.
`help` (also `commands`) lists every name it runs. Each builtin asks the
machine only through `nonos_shell::host::Host`, which nsh.front answers from
its own grant (`capsule_nsh_front/src/shell_host.rs`): randomness, the clocks,
memory, the process table (`ps`), the measured-boot state (`attest`, `pcr`),
and the kernel service registry (`service NAME...`, also `svc`, which prints
the port of each name and serving pid; a name is 1 to 64 bytes of printable ASCII
and is checked before the kernel is asked). Under Network, and only while
the chosen network is Direct, `nslookup HOST` and `ping HOST`: the route is
read before either is asked (`nonos_route_link::direct_refusal`), and off
Direct the session prints why and that nothing was sent; net.core refuses a
lookup in the clear off Direct as well. A lookup goes to `net.dns` and waits
at most 6 s; `ping` sends 4 ICMP echoes through `net.ip`, each waited for at
most 1 s, so it holds the session about 4 s at most. A host name is 1 to 253
letters, digits, dots and hyphens; nothing else reaches the resolver.
A session runs inside nsh.front, so the shell itself holds a login to its
role capabilities (`nonos_shell::session::Who::caps`): `service` runs only
if the role holds IPC, and `nslookup` and `ping` only if it holds Network,
which no shipped role does at login (nsh-v1-roles.md). A refused command says
which capability the role lacks and asks the machine nothing.
nsh.front holds no filesystem capability, so no file is read and `diff` says
so. What the terminal other commands would need, none of which nsh.front
holds: `fs` commands and redirects to files need FileSystem; `git` needs
FileSystem and Network; `market` needs AppInstall; `nox` install needs
AppInstall and SpawnWindow; `jobs`, `bg`, `fg`, `tool` and `linux` need
SpawnWindow and every capability of the tool started; `log`, `capsules` and
`receipt` need AttestRead, which the AttestRead versus Network split keeps
from nsh.front. An escalation is refused, as no second-session launcher
exists in the guest yet.
The client sends the terminal size at login and again whenever it changes
(`nsh_client/src/connect/resize.rs`), each as a `WINDOW` frame.

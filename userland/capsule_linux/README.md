# capsule_linux

`capsule_linux` is the Linux personality. It runs unmodified x86_64 Linux binaries in
processes that hold no NONOS capabilities and answers every syscall they make. Per
`Cargo.toml`, the kernel holds no Linux knowledge: syscall numbers, structs, errnos and the
filesystem view all live in this capsule. It also installs Alpine, Debian/Kali and pacman
packages (`src/linux/install/`). The page is
[`docs/userland/linux-personality.md`](../../docs/userland/linux-personality.md).

## Role

`src/linux/start.rs` either serves an `install <name> <hash>` request (`src/linux/request.rs`)
or picks a program, calls `mk_foreign_spawn`, prepares the private directories of the family, loads
the image (`src/linux/image/`), and enters the serve loop. Main modules under `src/linux/`:

- `abi/`: numbers, errnos and names. `call/`: one file per family of calls.
- `serve/`: the loop, dispatch and per-area tables (`table_file.rs`, `table_net.rs`, ...).
- `guest/`: a hosted process: descriptors, memory, signals, links.
- `file/`: the filesystem view of the guest over the store, path walk, epoll, eventfd, timerfd.
- `net/`: family-local sockets, and streams carried through `net.socks5` or `net.anon` (`net/routed/`).
- `unix/`, `wayland/`: the display connection and a Wayland server for guest windows.
- `console/`, `terminal*.rs`: terminal runs. `install/`: fetch, authenticate, unpack.
- `attest*.rs`, `origin.rs`: proving a program before it runs. `app/`: the policy it is
  bound to: the vendor (`policies.txt`, compiled into `nonos_linux_policy::vendor`), a
  vouched file beside it, or the default of the project.

## How a guest syscall is served

`serve/loop_impl.rs` blocks in `mk_foreign_wait` (up to 250 ms) for a `ForeignFrame`. The
family (`serve/family.rs`) finds the owning guest and calls `serve/dispatch.rs::answer`, which
routes process, futex, sleep and blocking I/O calls first and sends the rest to
`serve/table.rs::plain`. The result is either `Answer::Reply(value)`, returned through
`mk_foreign_reply` unless a caught signal is delivered in its place (`serve/deliver.rs`), or
`Answer::Park`, which leaves the thread inside its syscall until a later
settle pass wakes it. A number nothing serves goes to `serve/unserved.rs`, which logs its name
and returns `ENOSYS`. Guest memory is read and written with `mk_peer_read` and
`mk_peer_write` (`guest/mem_copy.rs`).

## Capabilities

From `Capsule.mk`:

```make
# = CoreExec 0x1 | IPC 0x8 | Memory 0x10 | Crypto 0x20 | FileSystem 0x40
#   | Debug 0x100 | GfxQuery 0x800 | GfxCreate 0x1000 | StoreWrite 0x4000000
#   | ForeignExec 0x100000000 = 0x104001979
CAPSULE_REQUIRED_CAPS    := 0x104001979
CAPSULE_OPTIONAL_CAPS    := 0x600000004
```

The comment says no other capsule holds ForeignExec, and that Network (0x4), LocalSign
(0x200000000) and StreamImport (0x400000000) are optional: the install role asks for all three,
StreamImport so it may start the model fetcher within its own capabilities. No other role asks
for any of them, so no run of a guest holds Network, the right to vouch or the right to feed the
data volume. Extra instance endpoints for the install, run and terminal roles are listed in
`CAPSULE_INSTANCE_ENDPOINTS`.

## Interface

Service `service:4936:app.linux`, reply `reply:4937:endpoint.app.linux.reply`, plus the
instance endpoints above. Arguments: `install <name> <hash>` or `run <name> [cli]`
(`src/linux/run_mode.rs`).

The exit code of the installer is its reason (`install/why.rs`), which the store shows in words.

## Boxed runs

The terminal `linux --box <box> <program> [args]` runs the program held to a named box
(`src/linux/boxed/`, armed in `terminal_box.rs`):

- `strict`: no network; only the `/tmp` of the run is written.
- `offline`: no network; the image is read-only, and the folders of the run (`/tmp`, `/home`,
  `/root`, `/run`, `/var/tmp`, `/dev/shm`) are written.
- `allow:<folder>,...`: only the folders named, each inside those, are written. A destination
  item (`net:<IPv4 or name>:<port>`) lets the run open TCP streams to it, over the anonymity
  network, and to nothing else. Such a box runs in the same terminal role as any other; the
  anonymity front grants its family the network on the box the kernel kept in the run argv
  (`src/linux/net/grant`, `design/network-grant.md`); the report names each destination reached
  (`boxed/connected.rs`, `boxed/net_report.rs`).

Each box grants a terminal and execve; every program the run execs is held to it too. The box
narrows the policy of the program (`app/identity_box.rs`) and never widens it, but for one case:
a program with no policy of its own (the default of the project) gets NET_ANON from a box naming
destinations, held to exactly that list, and so does each such program the run execs. A
program whose published policy grants no network has none in any box. Each box has one hash,
BLAKE3 under `NONOS.linux.box.v1` of its canonical form (`boxed/hash.rs`).

At the end the run sends a `BOX REPORT v1` to the terminal that started it: the box and its hash,
what the program actually had (the box narrowed by its own policy), each kind of refused action
with its count and first three examples, whether it started, and the exit status, followed by one
`[BOX] v=1 preset=... policy=... refused=N <kind>=N ... started=yes|no exit=N source=capsule_linux`
line. The terminal names the run a key ahead of its words (`--box-key=<hex>`), and every report
frame opens with `TAG_BOX` and that key (`boxed/frames.rs`), so the guest, which writes the same
channel and never sees the key, cannot forge the report; the terminal draws it after the run
output ends and writes the `[BOX]` line to the serial log. A full inbox is waited on, not dropped.
A run that stops before its guest starts still reports why (`start_stop.rs`). A refused action is
counted once for each kind per call. The counts are the enforcement of this capsule, not the kernel
sealed histogram, which counts by errno.

The app_id of the program is noted to slot 0 of the seal of the kernel before its guest starts
(`seal_note.rs`, I-C6), so a family running a proved program is kept to be proved; the
the BusyBox of capsule, whose app_id no verifier takes, is not noted.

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
this capsule asks for one (`src/linux/net/grant`): by the policy of its program, which the front
holds to the measurements the kernel recorded for the family (the policy and the program,
both verified by the start after the guest exists), or by the box of the run. A refused grant makes
the connect ENETUNREACH. The whole design is `design/network-grant.md`.

A policy whose `net_dests_hash` names a destination list reaches only what the list allows,
the address or the name the guest looked up, on the ports it names (`app/reach.rs`,
`nonos_linux_policy::dests`). After an exec it is held to every list on the way, two at most;
a third takes NET_ANON away. Only a vendor row carries its list today (`dests=` in
`policies.txt`); a policy naming a list this capsule does not hold is served without NET_ANON.

## Wayland

`src/linux/wayland/` is the server a guest window talks to. What it does, plainly:
- A window is shown whole and takes input everywhere, so a region (`region.rs`) and a
  surface opaque and input regions, transform and scale change nothing. They are still
  objects a client can name, destroy and reuse.
- The commit of Only a toplevel reaches the screen (`commit.rs`). Subsurfaces are kept as
  objects; their pixels are not composed onto the window yet.
- An XRGB8888 buffer is shown opaque (`opaque.rs`); only ARGB8888 and XRGB8888 are taken.
- A guest selection and primary selection are its own (`clip/`): offered to all its devices,
  read by its clients, never offered to another guest. Text alone goes to and from the user
  clipboard service, only within 5 s of a key or button the focused window got (`clip/desk.rs`).
  A drag is cancelled at once, and a cursor shape a guest asks for changes nothing: the
  cursor is the compositor.
- Decorations are always server-side (`decoration.rs`): the window manager frames a guest
  window like any other.
- zxdg_output_manager_v1 says the one screen logical place and size, as wl_output does.
  wp_viewporter makes viewports, but their source and destination change nothing: a buffer is
  shown at its own size (`route_output.rs`).
- xdg_activation_v1 issues tokens, done on commit, but activating changes nothing: a guest has
  one window and focus is that of the person. A single-pixel buffer is a real wl_buffer, but only
  pixels from shared memory are shown, so a commit of one shows nothing (`route_misc.rs`).
- A popup is dismissed as soon as it is asked for (`route_rest.rs`): the window of a guest is one
  surface, and a menu it opens is not shown. Moving, resizing and minimizing are the window
  those of manager, which the person drives, so a guest asking does nothing. The cursor is the
  compositor, so a cursor surface is taken and never shown, and touch is never sent
  (`route_seat.rs`). Every object a request makes is made, so a request naming an id the
  client never made, or one already gone, is its own mistake: it is answered with
  wl_display.error (invalid_object), which ends the client, and nothing more from it is
  served (`display_error.rs`).
- Keys are sent as the evdev keys of a US board, with the xkb modifier masks (`evdev.rs`,
  `xkb_mods.rs`); buttons as BTN_LEFT onward, the wheel as axis events (`pointer_codes.rs`).
  Other layouts need the scancode in the input event. No leave events are sent: the router
  sends input only while the window has focus.

## Installing a shipped Qwen tier

A name in the `qwen-` namespace is never looked up in a package index
(`install/family.rs`, `apps.rs::wanted`). A shipped tier installs its program from the store
(BLAKE3 equal to the pin of the market) and treats its model as a dependency
(`install/model_dep.rs`): a file the data volume holds under its pin is kept, one it lacks
is imported from the disk plan when the disk carries it, and otherwise the tier word
(`App::tier`) is handed to `tool.model-fetch` as `get <tier>` (`install/fetcher.rs`), its
output drained and never logged. The exit status of the fetcher (`capsule_model_fetch/src/exit.rs`,
included by `#[path]`) and then the import record of each file, which must be its pin, decide
the result: reasons 10 to 18 (no data volume, locked, no network, unknown tier, SHA-256
mismatch, download stopped, no room, another download running, file names too long for the
volume). A name in the namespace that is no shipped tier is reason 13. Proofs:
`userland/model_fetch_proofs`.

## State and privacy

- Guest paths are confined under the family root (`file/root.rs`); the shared tree is written
  by installs only, and each family has private directories cleared on exit (`start.rs`).
  They live in the store every capsule shares, so together they hold at most 16 MiB and 128
  names (`file/system/declared/sizes.rs`), ENOSPC past either (`file/system/space/quota.rs`).
- `net/offline.rs` refuses a new internet socket once a model is held, and refuses to open a
  model while an internet socket is open.
- A program read from the store is checked by `prove` in `start_guest.rs` before it runs, and
  refused if the check fails (`origin.rs`, `attest.rs`).
- Package keyrings are pinned at build time by `build.rs`.

## What a guest can make this capsule hold

Everything a guest buffers is the memory of this capsule, and a guest is code nobody here wrote,
so each table and queue it can grow has a ceiling, refused with the errno Linux uses there:

- Tasks: 512 processes, threads and unwaited children per family, EAGAIN from fork and clone
  past it, reported as RLIMIT_NPROC (`call/spawn/tasks.rs`).
- Files being written: the family copies together stay within the private quota, ENOSPC
  past it (`file/system/space/quota.rs`); a hard link never crosses mounts (EXDEV).
- Locks: 4096 records per family, ENOLCK past it (`file/locks/lock/room.rs`).
- Datagrams: each waiting one is charged its payload and the 576 bytes against of an sk_buff
  SO_RCVBUF, as Linux charges it (`net/sock/gram_room.rs`).
- The display connection: past 1 MiB of unread events the server stops serving the client
  requests, and past 1 MiB of waiting requests a write is EAGAIN (`unix/conn.rs`); a
  committed frame is at most 16 MiB and is asked of the heap, not demanded
  (`wayland/frame_len.rs`).

These bound each structure; together they still exceed the 64 MiB heap a run gets, so a guest
that fills many of them at once can end its own family.

## Build and test

- Build: `make nonos-mk-linux` (`nonos-mk/capsule.mk`); `build.rs` reads `NONOS_PACMAN_*` and
  `NONOS_DEB_*` settings.
- Host tests: `userland/capsule_linux_proofs`, and `userland/model_fetch_proofs` for the Qwen
  tier install. `nix flake check` runs each as a check (`tools/nix/checks.nix`), and
  `.github/workflows/verify.yml` runs `nix flake check`.

## Not done yet

- Uncovered calls return `ENOSYS`; `abi/x86_64-syscalls.txt` is the coverage denominator.
- `abi/wayland-wanted.txt` says its list is "not checked against a running client yet".
- Per `build.rs`, the pacman keyring is empty unless `NONOS_PACMAN_KEYRING` is set, so every
  pacman install is refused by default.

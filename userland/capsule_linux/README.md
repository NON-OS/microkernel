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
- `attest*.rs`, `origin.rs`: proving a program before it runs. The one program that runs with
  no proof is one a toolchain image made in its own folders, in the box that made it
  (`app/made_here.rs`). `app/`: the policy a program is bound to: the vendor (`policies.txt`, compiled into `nonos_linux_policy::vendor`), a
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

## Parts

- [Capabilities, the interface, and boxed runs](docs/authority.md)
- [Network: family-local sockets and routed streams](docs/network.md)
- [Wayland, and installing a shipped Qwen tier](docs/wayland.md)
- [State and privacy, and what a guest can make this capsule hold](docs/state.md)
- Design notes: [how an install reaches a mirror](design/install-network.md),
  [package trust anchors](design/package-trust.md) and [the socket model](design/socket-model.md)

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

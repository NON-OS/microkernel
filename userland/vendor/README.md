# vendor

Third-party crates with a NONOS arm added, which a program built from
`userland/upstream-src` takes in place of the crates.io release through
the `[patch.crates-io]` of its `.cargo/config.toml`. This page is for
someone changing one of them or reading what NONOS adds to it.

| Crate | Release | What NONOS adds | Taken by |
|---|---|---|---|
| `tokio` | 1.53.0 | NONOS arms of the TCP types ([`net/tcp`](tokio/src/net/tcp)); child processes ([`process/nonos`](tokio/src/process/nonos)); `signal::ctrl_c` ([`signal/nonos.rs`](tokio/src/signal/nonos.rs)) | `tokio-smoke` |
| `mio` | 1.2.2 | a selector, TCP, UDP and a waker over net.sockets ([`sys/nonos`](mio/src/sys/nonos)) | `tokio-smoke` |
| `socket2-shim` | 0.6.5 | the whole crate: IPv4 sockets over net.sockets, sharing the descriptor table of std | `tokio-smoke` |
| `is-terminal` | 0.4.17 | the NONOS answer of `is_terminal` | `sd` |

## tokio on NONOS

With every feature (`full`), tokio builds for NONOS. What differs from
Linux:

- `process`: a child is started by `std::process` of the NONOS standard
  library, which the capsule needs the ProcessSpawn capability for. NONOS
  gives a process no signal for the end of its child, so a thread asks for
  it every 10 ms ([`child.rs`](tokio/src/process/nonos/child.rs)); the
  pipes are read and written on the blocking pool, as on Windows
  ([`stdio.rs`](tokio/src/process/nonos/stdio.rs)). A pipe taken back as
  a `Stdio` while a read or write still holds it is refused with
  `ResourceBusy`.
- `signal::ctrl_c`: the Terminal owns Ctrl-C and ends the program in the
  foreground itself, so the future never completes, as the NONOS arm of
  `ctrlc` waits ([`nonos.rs`](../upstream-src/ctrlc-3.5.2/src/platform/nonos.rs)).
  `signal::unix` and `signal::windows` are not built.

`tokio-smoke` builds tokio with `process` and `signal`, so every build of
it compiles both arms. Neither has been run on a booted image yet.

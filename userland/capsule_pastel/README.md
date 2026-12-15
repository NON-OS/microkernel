# capsule_pastel

`pastel` 0.12.0 from crates.io (https://github.com/sharkdp/pastel) generates, analyzes, converts and
manipulates colors. This directory holds only the capsule declaration that packages the upstream
binary for NONOS; the source lives in `userland/upstream-src/pastel`. It is for someone at the
terminal working with color values, who reaches it from the terminal.

## Role

A command-line tool capsule. `mk/20-build.mk` lists `pastel` in `NONOS_TOOL_BINS` and builds it with
`cargo install --path . --locked` from `userland/upstream-src/pastel` for the `x86_64-nonos-user` target,
with `-Zbuild-std=std,panic_abort`, the nonos-rt start object linked in, and
`--no-default-features`. The result lands in `target/upstream-pastel/bin/pastel`, which
`CAPSULE_PREBUILT_BIN` in `Capsule.mk` hands to `nonos-mk/capsule.mk`. The vendored `Cargo.toml`
ends with a `[patch.crates-io]` block that replaces getrandom and atty with the copies in
`userland/upstream-src/getrandom-0.2.17` and `userland/upstream-src/atty-0.2.14`. The program source
itself is the crates.io source.

`--locked` holds every dependency to the committed `Cargo.lock`. `nix build` makes the same
binary from the same lock with `--frozen` (`tools/nix/capsules.nix`).

The kernel embeds the ELF, certificate, manifest and attestation trailer through the generated block
in `src/userspace/tool_capsules/apps.rs` (feature `nonos-tool-capsules`). `run_named` in
`src/userspace/tool_capsules/run.rs` spawns it on request, parented to the caller, with the argument
vector the caller passed (`src/userspace/tool_capsules/spec.rs`).

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x59`, with `CAPSULE_CAPS_CEILING := 0x59`:

- `0x01` CoreExec: run at all.
- `0x08` IPC: reach other services, including the vfs capsule for any file it opens.
- `0x10` Memory: the std heap.
- `0x40` FileSystem: any file it opens; the std layer asks vfs, which serves only a holder
  of FileSystem.

This is `SANDBOX_CAPS` in `src/userspace/tool_capsules/spec.rs`, the same set for every crates.io
tool. No Network, Debug or graphics bit is declared.

Endpoints: service `service:4904:tool.pastel`, reply `reply:4905:endpoint.tool.pastel.reply`.

## Interface

There is no IPC protocol of its own: the capsule runs upstream `main` with an argv. The terminal
maps the typed name `pastel` to service `tool.pastel`
(`userland/capsule_terminal/src/command/builtin/tool.rs`), calls `mk_tool_run`, and attaches the
child to its tty so it feeds stdin and drains stdout. The Launchpad of a `desktop-dock` build lists the same service, and no image
turns that feature on (`userland/capsule_desktop_shell/Capsule.mk:33-40`); the service is listed
in `userland/capsule_desktop_shell/src/state/tool_apps.rs`. Files the tool opens go through the std
layer in `toolchain/nonos-std/sys/fs/nonos`, which asks the vfs capsule over IPC.

## State and privacy

The capsule keeps nothing between runs: each invocation is a fresh process that exits when upstream
`main` returns. It reads and writes only what its arguments and stdin point it at. It holds no
network, device, graphics or key material authority.

## Build and test

- Upstream binary: `make nonos-mk-upstream-tools` (or the file target
  `target/upstream-pastel/bin/pastel`).
- Capsule ELF: `make nonos-mk-pastel` (the include sits in `mk/20-build.mk`); certificate, manifest
  and trailer: `make nonos-mk-pastel-sign`.
- Boot self-test: the kernel feature `nonos-tool-selftest` runs `pastel --version` once at boot and
  frames its output with `TOOL-SELFTEST` markers (`src/userspace/init/tool_selftest.rs`).

No proof crate covers this capsule.

## Not done yet

- No test in the repository runs `pastel` beyond the single `--version` call of the boot self-test.
- The kernel registry and the desktop `TOOL_APPS` table are generated from `userland/apps.list`, but
  the terminal `TOOLS` table (`userland/capsule_terminal/src/command/builtin/tool.rs`) and the
  self-test list in `src/userspace/init/tool_selftest.rs` name `pastel` by hand.

Handbook: [libc and std](../../docs/userland/libc.md),
[capsule catalogue](../../docs/using/apps.md).

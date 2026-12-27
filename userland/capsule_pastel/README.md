# capsule_pastel

`pastel` 0.12.0 from crates.io (https://github.com/sharkdp/pastel) generates, analyzes, converts and manipulates colors, per the vendored
manifest [Cargo.toml](../../userland/upstream-src/pastel/Cargo.toml#L16 "version"). This directory holds only the capsule declaration that
packages the upstream binary for NONOS ([Capsule.mk](Capsule.mk#L8 "CAPSULE_SLUG")); the source lives in
`userland/upstream-src/pastel`. It is for someone at the terminal working with color values,
who reaches it from the terminal.

## Role

A command-line tool capsule. `mk/20-build.mk` lists `pastel` in `NONOS_TOOL_BINS`
[`mk/20-build.mk:561`](../../mk/20-build.mk#L561 "NONOS_TOOL_BINS") and builds it in `nonos_upstream_tool_rule`
[`mk/20-build.mk:575`](../../mk/20-build.mk#L575 "nonos_upstream_tool_rule"): `cargo install --path . --locked` from
`userland/upstream-src/pastel` with `-Zbuild-std=std,panic_abort`
[`mk/20-build.mk:581`](../../mk/20-build.mk#L581 "install"), [`mk/20-build.mk:584`](../../mk/20-build.mk#L584 "locked"), the nonos-rt start object
passed as a link argument [`mk/20-build.mk:580`](../../mk/20-build.mk#L580 "RUSTFLAGS"), and `--no-default-features`
[`mk/20-build.mk:571`](../../mk/20-build.mk#L571 "NONOS_TOOL_FEATURES_DEFAULT"). The result lands in `target/upstream-pastel/bin/pastel`,
which `CAPSULE_PREBUILT_BIN` [Capsule.mk](Capsule.mk#L22 "CAPSULE_PREBUILT_BIN") hands to `nonos-mk/capsule.mk`
[`nonos-mk/capsule.mk:96`](../../nonos-mk/capsule.mk#L96 "_NONOS_CAPSULE_PREBUILT_BIN").
The vendored `Cargo.toml` ends with a `[patch.crates-io]` block
[Cargo.toml](../../userland/upstream-src/pastel/Cargo.toml#L111 "patch") that replaces getrandom and atty with the
copies in `userland/upstream-src/getrandom-0.2.17`, `userland/upstream-src/getrandom-0.3.1` and `userland/upstream-src/atty-0.2.14`.
The program source itself is the crates.io source.

`--locked` holds every dependency to the committed `Cargo.lock`. `nix build` makes the same
binary from the same lock with `--frozen` [`tools/nix/capsules.nix:379`](../../tools/nix/capsules.nix#L379 "frozen").

The kernel embeds the ELF, certificate, manifest and attestation trailer
[embed_macro.rs](../../src/userspace/tool_capsules/embed_macro.rs#L18 "ELF") through the generated block
[`src/userspace/tool_capsules/apps.rs:41`](../../src/userspace/tool_capsules/apps.rs#L41 "tool") (feature `nonos-tool-capsules`
[`Cargo.toml:237`](../../Cargo.toml#L237 "nonos")). `run_named`
[`src/userspace/tool_capsules/run.rs:42`](../../src/userspace/tool_capsules/run.rs#L42 "run_named") spawns it on request, parented to the
caller, with the argument vector the caller passed
[`src/userspace/tool_capsules/spec.rs:98`](../../src/userspace/tool_capsules/spec.rs#L98 "spawn_with_args").

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x59`, with `CAPSULE_CAPS_CEILING := 0x59`
[Capsule.mk](Capsule.mk#L20 "CAPSULE_REQUIRED_CAPS"):

- `0x01` CoreExec: run at all.
- `0x08` IPC: reach other services, including the vfs capsule for any file it opens.
- `0x10` Memory: the std heap.
- `0x40` FileSystem: any file it opens; the std layer asks vfs, which serves only a holder
  of FileSystem [fs_gate.rs](../../userland/capsule_vfs/src/server/fs_gate.rs#L23 "FileSystem").

This is `SANDBOX_CAPS` [`src/userspace/tool_capsules/spec.rs:88`](../../src/userspace/tool_capsules/spec.rs#L88 "SANDBOX_CAPS"), the same set for
every crates.io tool. No Network, Debug or graphics bit is declared.

Endpoints: service `service:4904:tool.pastel`, reply `reply:4905:endpoint.tool.pastel.reply`
[Capsule.mk](Capsule.mk#L14 "CAPSULE_SERVICE_ENDPOINT").

## Interface

There is no IPC protocol of its own: the capsule runs upstream `main` with an argv. The terminal
maps the typed name `pastel` to service `tool.pastel`
[tool.rs](../../userland/capsule_terminal/src/command/builtin/tool.rs#L36 "pastel"), calls `mk_tool_run`
[`userland/capsule_terminal/src/command/builtin/tool_spawn.rs:60`](../capsule_terminal/src/command/builtin/tool_spawn.rs#L60 "mk_tool_run") and attaches the child to its tty
[`userland/capsule_terminal/src/command/builtin/tool_spawn.rs:70`](../capsule_terminal/src/command/builtin/tool_spawn.rs#L70 "attach_streams"), so it feeds stdin and drains
stdout. The Launchpad of a `desktop-dock` build lists the same service
[tool_apps.rs](../../userland/capsule_desktop_shell/src/state/tool_apps.rs#L20 "ToolApp"), and no image turns that
feature on [Capsule.mk](../../userland/capsule_desktop_shell/Capsule.mk#L33 "desktop"). Files the tool opens go through
the std layer in `toolchain/nonos-std/sys/fs/nonos`, which asks the vfs capsule over IPC
[mod.rs](../../toolchain/nonos-std/sys/fs/nonos/mod.rs#L17 "vfs_pool").

## State and privacy

The capsule keeps nothing between runs: each invocation is a fresh process that exits when upstream
`main` returns. It reads and writes only what its arguments and stdin point it at. It holds no
network, device, graphics or key material authority [spec.rs](../../src/userspace/tool_capsules/spec.rs#L88 "SANDBOX_CAPS").

## Build and test

- Upstream binary: `make nonos-mk-upstream-tools`
  [`mk/20-build.mk:586`](../../mk/20-build.mk#L586 "nonos") (or the file target
  `target/upstream-pastel/bin/pastel`).
- Capsule ELF: `make nonos-mk-pastel` [`nonos-mk/capsule.mk:255`](../../nonos-mk/capsule.mk#L255 "nonos"), with the include in
  `mk/20-build.mk` [L719](../../mk/20-build.mk#L719 "include"); certificate, manifest and trailer:
  `make nonos-mk-pastel-sign` [`nonos-mk/capsule.mk:370`](../../nonos-mk/capsule.mk#L370 "sign").
- Boot self-test: the kernel feature `nonos-tool-selftest`
  [Cargo.toml](../../Cargo.toml#L239 "nonos") runs `pastel --version` once at boot
  [tool_runs.rs](../../src/userspace/init/tool_runs.rs#L36 "tool") and frames its output with `TOOL-SELFTEST`
  markers [L67](../../src/userspace/init/tool_runs.rs#L67 "ok").

No proof crate covers this capsule.

## Not done yet

- No test in the repository runs `pastel` beyond the single `--version` call of the boot self-test.
- The kernel registry and the desktop `TOOL_APPS` table are generated from `userland/apps.list`
  [nonos-app](../../tools/nonos-app#L318 "regen_registry"), but the terminal `TOOLS` table
  [tool.rs](../../userland/capsule_terminal/src/command/builtin/tool.rs#L33 "TOOLS") and the self-test list
  [tool_runs.rs](../../src/userspace/init/tool_runs.rs#L32 "TOOLS") name `pastel` by hand.

Handbook: [libc and std](../../docs/userland/libc.md),
[capsule catalogue](../../docs/using/apps.md).

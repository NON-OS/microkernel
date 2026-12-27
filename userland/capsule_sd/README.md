# capsule_sd

`sd` 1.0.0, the find-and-replace tool from crates.io, built for NONOS and signed as a capsule.
This directory holds only the capsule declaration (`Capsule.mk`); the source is vendored
byte-identical under `userland/upstream-src/sd-1.0.0`.

## Build

`mk/20-build.mk` builds it with `cargo install --path . --locked` from the vendored source for
the `x86_64-nonos-user` target, with `-Zbuild-std=std,panic_abort` and the nonos-rt start
object linked in. The result is `target/upstream-sd/bin/sd` (`make nonos-mk-upstream-sd`), which
`CAPSULE_PREBUILT_BIN` hands to `nonos-mk/capsule.mk`. It is built from a path because cargo
honours `[patch]` only there: `sd-1.0.0/.cargo/config.toml` replaces is-terminal with
`userland/vendor/is-terminal` and errno with `userland/upstream-src/errno-0.3.14`. The program
source itself is unmodified. `nix build` makes the same binary from the same lock with
`--frozen` (`tools/nix/capsules.nix`).

## Capabilities and endpoints

`CAPSULE_REQUIRED_CAPS := 0x59`, with the same ceiling: CoreExec (0x1), IPC (0x8), Memory (0x10)
and FileSystem (0x40), the crates.io tool sandbox (`SANDBOX_CAPS` in
`src/userspace/tool_capsules/spec.rs`). FileSystem lets it read and rewrite the files it is
given through vfs. No Network, Debug, graphics or device bit.

Service `service:4822:tool.sd`, reply `reply:4823:endpoint.tool.sd.reply`.

## How it runs

`sd` is a tool of the Terminal registry: `userland/apps.list` names it, and
`tools/nonos-app regen` writes its entry into `src/userspace/tool_capsules/apps.rs` under the
feature `nonos-capsule-sd`, which `nonos-tool-capsules` turns on with the other tools. Typed at
the Terminal, `sd` runs `tool.sd` from the tool table
(`userland/capsule_terminal/src/command/builtin/tool.rs`). At boot only the self-test of a test
build starts it, as `sd --version` (`src/userspace/init/tool_runs.rs`).

Handbook: [libc and std](../../docs/userland/libc.md),
[capsule catalogue](../../docs/using/apps.md).

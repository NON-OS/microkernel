# capsule_ripgrep

`rg`, ripgrep 14.1.1 from crates.io, built unmodified for NONOS and signed as a capsule
([`mk/20-build.mk:451`](../../mk/20-build.mk#L451 "UPSTREAM_RIPGREP_VERSION")). This directory
holds only the capsule declaration ([Capsule.mk](Capsule.mk#L16 "CAPSULE_SLUG")); no source of
ripgrep lives in the tree.

## Build

`mk/20-build.mk` fetches the crate from crates.io
([`mk/20-build.mk:463-465`](../../mk/20-build.mk#L463-L465 "curl")), checks its sha256
([`mk/20-build.mk:466`](../../mk/20-build.mk#L466 "UPSTREAM_RIPGREP_SHA256")), replaces its
`Cargo.lock` with `tools/nix/locks/ripgrep-14.1.1.Cargo.lock`, the published lock with advisory
fixes ([`mk/20-build.mk:450-452`](../../mk/20-build.mk#L450-L452 "tools"),
[`mk/20-build.mk:468`](../../mk/20-build.mk#L468 "UPSTREAM_RIPGREP_LOCK")), and builds it with
`cargo install --path . --locked` for the target JSON of the user target, with
`-Zbuild-std=std,panic_abort` and the nonos-rt start object passed as a link argument
([`mk/20-build.mk:466-470`](../../mk/20-build.mk#L466-L470 "RUSTFLAGS")), so the `main` of the
program runs on the NONOS std layer. The result is `target/upstream-rg/bin/rg`
([`mk/20-build.mk:458`](../../mk/20-build.mk#L458 "UPSTREAM_RIPGREP_BIN")), built by
`make nonos-mk-upstream-ripgrep` ([`mk/20-build.mk:477`](../../mk/20-build.mk#L477 "nonos")),
which `CAPSULE_PREBUILT_BIN` ([Capsule.mk](Capsule.mk#L30 "CAPSULE_PREBUILT_BIN")) hands to
`nonos-mk/capsule.mk`
([`nonos-mk/capsule.mk:96`](../../nonos-mk/capsule.mk#L96 "_NONOS_CAPSULE_PREBUILT_BIN")).
`nix build` fetches the same crate by the same sha256
([`tools/nix/capsules.nix:309-313`](../../tools/nix/capsules.nix#L309-L313 "ripgrepCrate")), puts
the same lock in place and builds with `--frozen`
([`tools/nix/capsules.nix:368-378`](../../tools/nix/capsules.nix#L368-L378 "lib")).

## Capabilities and endpoints

`CAPSULE_REQUIRED_CAPS := 0x59`, with the same ceiling
([Capsule.mk](Capsule.mk#L28-L29 "CAPSULE_REQUIRED_CAPS")): CoreExec (0x1), IPC (0x8), Memory
(0x10) and FileSystem (0x40). That is the crates.io tool sandbox, `SANDBOX_CAPS`
([`src/userspace/tool_capsules/spec.rs:88`](../../src/userspace/tool_capsules/spec.rs#L88 "SANDBOX_CAPS")),
and the registry spawns every tool with that word.
FileSystem is for the files it searches, which the std layer opens through vfs, and vfs serves
only a holder of it ([`fs_gate.rs:23`](../capsule_vfs/src/server/fs_gate.rs#L23 "FileSystem")).
No Network, Debug, graphics or device bit is declared.

Service `service:4820:tool.ripgrep`, reply `reply:4821:endpoint.tool.ripgrep.reply`
([Capsule.mk](Capsule.mk#L22-L23 "CAPSULE_SERVICE_ENDPOINT")).

## How it runs

`rg` is a tool of the Terminal registry: `userland/apps.list` names it
([`userland/apps.list:13`](../apps.list#L13 "ripgrep")), and `tools/nonos-app regen` writes its
entry into the kernel registry under the feature `nonos-capsule-ripgrep`
([`src/userspace/tool_capsules/apps.rs:105-112`](../../src/userspace/tool_capsules/apps.rs#L105-L112 "tool.ripgrep")),
which `nonos-tool-capsules` turns on with the other tools. Typed at the Terminal, `rg` runs
`tool.ripgrep` ([`tool.rs:42`](../capsule_terminal/src/command/builtin/tool.rs#L42 "rg")). At boot
only the self-test of a test build starts it, as `rg --version`
([`src/userspace/init/tool_runs.rs:40`](../../src/userspace/init/tool_runs.rs#L40 "rg")).

Handbook: [libc and std](../../docs/userland/libc.md),
[capsule catalogue](../../docs/using/apps.md).

# ADR 0006: cargo and rustc in one process, and every process they start

Part of [ADR 0006](0006-clang-lld-image-bound.md), status accepted
with conditions after the third security review. It holds the reading
of cargo and rustc behind the [rustc](0006-clang-lld-image-bound-rustc.md)
page.

Two sources were read, each held to its sha256: the cargo 0.95.0 crate of
the crates.io index (paths under `cargo-0.95.0/`), and the rustc-src
tarball of the pinned nightly of `tools/nonos_rustc/pins.py` (paths under
`rustc-nightly-src/`), whose cargo is 0.95.0 too; `rustc.rs` and
`target_info.rs` were compared and are the same text in both.

## Options weighed for who starts a build script

- **A build plan.** rustc-test would read the plan of cargo and start
  each step itself. `--build-plan` was taken out of cargo in
  1.93.0-nightly (`cargo-0.95.0/src/doc/src/reference/unstable.md:2322`).
  Rejected.
- **A target runner.** `target.<triple>.runner` wraps only what
  `target_process` starts, `cargo run` and `cargo test`; a build script
  starts through `host_process`, which takes no runner
  (`cargo-0.95.0/src/cargo/core/compiler/compilation.rs:233`). Rejected.
- **cargo in the process of rustc-test.** cargo as a library, driven by
  `compile_with_exec` with an `Executor` of its own
  (`cargo-0.95.0/src/cargo/ops/cargo_compile/mod.rs:141`). Chosen, with
  the two patches below, because the `Executor` covers only the compile
  commands (`cargo-0.95.0/src/cargo/core/compiler/mod.rs:125`).

## Every process cargo and rustc start in a build of ripgrep

| Start | Where | Route under this record |
|---|---|---|
| a compile command | `cargo-0.95.0/src/cargo/core/compiler/mod.rs:166`, through the `Executor` | rustc in the process of rustc-test |
| `rustc -vV` | `cargo-0.95.0/src/cargo/util/rustc.rs:66`, run by `cmd.output()` at line 264 | in the process, by patch 0002 |
| `rustc --print=file-names`, `sysroot`, `split-debuginfo`, `crate-name`, `cfg` | `cargo-0.95.0/src/cargo/core/compiler/build_context/target_info.rs:186-230`, through the same cache | in the process, by patch 0002 |
| `rustc --crate-type` for a type not probed above | `target_info.rs:561-566`, `exec_with_output` | in the process, by patch 0002 |
| `rustc --print=target-spec-json` | `target_info.rs:321-350`, only with `-Zbuild-std` | never taken: the build passes no `-Zbuild-std`, and the hook refuses it |
| `rustc --print` of `cargo rustc` | `cargo-0.95.0/src/cargo/ops/cargo_compile/mod.rs:228` | never taken: no such command is run |
| a build script | `cargo-0.95.0/src/cargo/core/compiler/custom_build.rs:586` | the tool form, a start of rustc-test |
| the linker of each binary and build script | `rustc-nightly-src/compiler/rustc_codegen_ssa/src/back/link.rs:1576`, spawned at lines 1593 and 1640 | lld in the process, by patch 0003 |

A build script runs by the tool form, and cargo reads its directives
inside rustc-test; the `Executor` refuses the link arguments and the link
paths they would add ([rustc](0006-clang-lld-image-bound-rustc.md), T3).

**Patch 0002, the probes.** `Cache::cached_output` (`rustc.rs:255`) and
`discover_crate_type` (`target_info.rs:561`) ask a hook first when one
is set; the hook takes the arguments of the command and answers its exit
code, stdout and stderr. rustc-test sets it to run `rustc_driver` in its
own process, as a compile step runs
([`compile.rs:21`](../userland/nonos_rustc/drive/compile.rs#L21 "rustc")),
with its standard streams sent to files under its root for that call and
an empty standard input for the `-` the probes compile. The hook refuses
any other command, so a probe cargo adds later fails the build instead of
starting a process.

**Patch 0003, the link.** `exec_linker` (`link.rs:1576`) hands the
arguments of the linker command to a hook when one is set and takes its
answer as the output of the linker, on both the plain and the `@`-file
path. rustc-test links lld as libraries, as cc-test does
([`drive.cpp`](../userland/nonos_llvm/cc/drive.cpp)), and its hook is
`lld::lldMain` with the ELF driver. The target names `rust-lld`, flavor
`ld.lld`
([`x86_64-nonos-user.json`](../userland/x86_64-nonos-user.json)), and the
build scripts take the same linker
([`config.rs:65`](../userland/nonos_rustc/drive/config.rs#L65 "rust-lld")).

**Why the link cannot be a start.** rust-lld is lld with LLVM linked
statically, expected over 16 MiB as ld.lld is (main page). A start made
by rustc-test is a ProcessSpawn call without SpawnBroker, held to 16 MiB
under [ADR 0004](0004-spawn-image-staged-in-frames-bounds.md), so every
link would be refused by the bound.

## Tests

| New test | What it proves |
|---|---|
| `userland/nonos_rustc/test/host.sh`, a new check | on Linux, rustc-test builds ripgrep with `RUSTC`, `RUSTC_WRAPPER` and the linker each a program that writes a mark and fails: the build passes and no mark is written |
| a new `patches.sh` beside `userland/nonos_rustc/test/host.sh` | patches 0002 and 0003 apply to the pinned tarball; with no hook set, cargo and rustc start processes as before |

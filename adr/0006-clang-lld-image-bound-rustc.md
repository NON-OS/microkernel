# ADR 0006, extended: rustc and cargo on NONOS, and who starts what they build

**Status:** accepted with conditions after the third security review,
2026-12-12; implementation lands one condition set at a time, each with
its tests. A change to the trust path (spawn, capabilities). It extends
[ADR 0006](0006-clang-lld-image-bound.md) from clang and ld.lld to rustc,
cargo and rust-lld. The link and cargo in the process of rustc-test are
built ([`userland/nonos_rustc`](../userland/nonos_rustc/README.md)); the
recipe has run its proof; rustc, cargo and rustc-test have not been
linked for NONOS yet.

## Context

[`userland/nonos_rustc/build.sh`](../userland/nonos_rustc/build.sh) cross
builds rustc, cargo and rust-lld of the pinned nightly as static PIEs on
the NONOS C library, running as `x86_64-unknown-linux-musl` and building
for `x86_64-nonos-user`. No NONOS rustc is measured yet; from the Linux
build of the same commit, stripped, `librustc_driver` is 129 704 840
bytes, `libLLVM` 162 461 256 and cargo 32 604 984, so rustc and cargo are
expected over `ELF_MAX`
([`bounds.rs:27`](../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX")).
rustc-test, which carries a pack of the toolchain, is expected near or
over the loader span of 256 MiB
([`image_pages.rs:27`](../src/elf/loader/core/image_pages.rs#L27 "IMAGE_PAGES_MAX")).

Building ripgrep starts children: rust-lld for each link, the nine build
scripts of the packages it takes
([`cargo.md`](../userland/nonos_rustc/cargo.md)), and the programs the run
steps check. Before this record cargo was itself a child, given
rustc-test as its `RUSTC_WRAPPER`, and started the build scripts; it now
runs in rustc-test
([`cargo_lib.rs:48`](../userland/nonos_rustc/drive/cargo_lib.rs#L48 "build")).

## Why the first version cannot work

It had cargo, holding ProcessSpawn and LocalSign from rustc-test, start
and tag the build scripts. cargo started by rustc-test is a local build,
held to `LOCAL_CEILING`, CoreExec, IPC, Memory and FileSystem
([`rules_admit.rs:39`](../src/security/local_build/rules_admit.rs#L39 "LOCAL_CEILING")),
and a compile-time assert keeps LocalSign and ProcessSpawn out of it
([`rules_admit.rs:43`](../src/security/local_build/rules_admit.rs#L43 "assert")).
A local child reaches neither `MkProcSpawn` nor `MkToolRun`
([`src/syscall/microkernel/tool_run.rs:48`](../src/syscall/microkernel/tool_run.rs#L48 "current_is_local_build")).
So cargo as a child can start nothing. The ceiling and the assert stay;
the design changes so that no child needs ProcessSpawn or LocalSign.

## Decision

The options weighed and the reading of cargo and rustc behind each step
below are on the [cargo](0006-clang-lld-image-bound-cargo.md) page.

- rustc-test links cargo as a library and builds ripgrep through
  `compile_with_exec`. Its `Executor` runs each compile command in the
  process of rustc-test with `rustc_driver`, as compile steps run
  ([`cargo_rustc.rs:81`](../userland/nonos_rustc/drive/cargo_rustc.rs#L81 "run")),
  one at a time (jobs 1). The environment cargo sets on each command is
  passed as `--env-set` rather than set on the process, so no rustc reads
  that of another; `-Zunstable-options --env-set` was checked with the
  pinned nightly.
- cargo also runs rustc outside the `Executor`, for `-vV` and the
  `--print` probes. A patch to cargo hands those to a hook that runs
  `rustc_driver` in the same process, and refuses any other.
- rustc runs the linker as a child. A patch to rustc hands the linker
  command to a hook instead, and rustc-test answers it with lld linked in,
  as cc-test does. A start of rust-lld would be of the spawn class of
  [ADR 0004](0004-spawn-image-staged-in-frames-bounds.md), held to 16
  MiB, which rust-lld is expected over.
- So no cargo, rustc or linker process and no `RUSTC_WRAPPER` remain.
  rustc-test starts only the build scripts and the programs of the run
  steps, through the tool form of the
  [start](0006-clang-lld-image-bound-start.md) page, under the conditions
  cc-test meets: LocalSign and ProcessSpawn on a development kernel alone,
  a private root per run in the tree `/tmp/rustc`, each build script at
  the directory of its unit below it, at most 4 live children
  ([root](0006-clang-lld-image-bound-root.md)), a serial line per start,
  cap_audit, and no other start route
  ([routes](0006-clang-lld-image-bound-routes.md)). Each is of
  the spawn class: an image over 16 MiB is refused by the bound and the
  step records the errno.
- Every child, build script or test program, is a local build held to
  `LOCAL_CEILING` and to rustc-test: it starts nothing and mints nothing.
- A build script reaches lld and rustc, which run inside rustc-test
  with its root, only through the directives cargo reads from its
  output. Before rustc runs, the `Executor` refuses a compile command
  that carries: a `-C link-arg` or `-C link-args` other than those of its
  own flags, the runtime object of its sysroot
  ([`config.rs:46`](../userland/nonos_rustc/drive/config.rs#L46 "link-arg")),
  so none a `cargo::rustc-link-arg*` directive adds; a `-L` other than
  `dependency=` naming exactly a deps directory of this build, as the
  layout cargo holds for it names them, since a script may print
  `cargo::rustc-link-search=dependency=` too and cargo passes a link path
  on to the commands of the units that depend on it; a `-l` whose name
  holds `/` or `..`, or that carries `+verbatim`. So no script steers the
  link onto another unit, the pack or the sysroot (T3 of the
  [fourth review](0006-clang-lld-image-bound-review-4.md)).

**What a build script that starts a program meets.** serde, serde_core
and zmij run `$RUSTC --version`, and anyhow compiles a probe with
`$RUSTC`. Each is refused EPERM by the capability check of the C library
([`spawn.c:296`](../userland/nonos_musl/overlay/src/nonos/spawn.c#L296 "CAP_PROCESS_SPAWN"))
and each script has its own answer: serde and serde_core emit no version
cfgs, zmij takes the newest compiler, anyhow builds without its nightly
backtrace API. `$RUSTC` is rustc-test, which on Linux answers
`--version` alone, so the cfgs of the two builds are the same.

Proc-macros stay refused ([`procmacro.py`](../tools/nonos_rustc/procmacro.py)); ripgrep takes none.

## Tests

| New test | What it proves |
|---|---|
| `kernel_proofs/src/process/local_build/ceiling_tests.rs` | `LOCAL_CEILING` is CoreExec, IPC, Memory and FileSystem, no more; the assert stays |
| `userland/nonos_rustc/test/host.sh`, a new check | on Linux, rustc-test builds ripgrep with cargo, the probes and the link in its process: every build script is a child of rustc-test, and nothing else starts (cargo page) |
| `userland/nonos_rustc/test/host.sh`, T3 | a build script that prints `cargo::rustc-link-arg=-o` with the path of another unit fails the build, and that file is not written; so does one that prints `cargo::rustc-link-search=dependency=` or `native=` with any path, and one that prints `cargo::rustc-link-lib=static:+verbatim=../x.a` or a name with `/`, each before rustc runs |
| the steps of rustc-test, as for cc-test | booted: the `[TOOL-START]` line for each build script and run step, the probes of the build scripts recorded as refused |

## Consequences

cargo and lld inside rustc-test add about 32 MiB and more to a program
already expected near the loader span. The pack of the toolchain stays in
the image, unpacked under `tool/` of the run root, which no build script
and no other program reaches. If the build runner finds the image over
the span, the pack moves to a file inside the root of rustc-test; that
root, the place of the file and its writer are set in this record and
reviewed before it is built. Nothing here changes a release image.

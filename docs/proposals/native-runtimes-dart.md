# Dart: ahead of time, the snapshot linked in

Part of the [native runtimes plan](native-runtimes-plan.md). This page
gives the one Dart route that needs no JIT, where its sources come from,
and why it costs six units. It is for someone choosing the Dart units.

## The route

The Dart VM has three modes: the JIT, the JIT with a kernel snapshot, and
AOT, where `gen_snapshot` compiles the whole program on the build machine
and `dart_precompiled_runtime` runs it with no compiler inside. Only AOT
writes no code at run time. `dart compile exe` puts the snapshot in an ELF
file that the runtime maps from disk and makes executable; NONOS maps no
file and changes no live page (see [the gaps](native-runtimes-gaps.md)).
`gen_snapshot --snapshot_kind=app-aot-assembly` writes the same snapshot
as assembly instead, which `nonos-cc` assembles and links into one static
program with the runtime. Nothing is mapped or made executable at run
time: the code is in the text of the program.

## The sources

| What | Where | Pin |
|---|---|---|
| Release metadata | `storage.googleapis.com/dart-archive/channels/stable/release/latest/VERSION`: 3.14.3, 2026-12-08 | read, not fetched by a build |
| Prebuilt SDK for the build machine (with `gen_snapshot` for x64 Linux) | `dartsdk-linux-x64-release.zip` of the same directory, with a `.sha256sum` beside it | sha256 of that file |
| `dartaotruntime_linux_x64` | 5,728,016 bytes in the same directory: a runtime for Linux and glibc, not usable on NONOS | not used |
| Source of the VM | no tarball: the release directory holds the SDK, Debian packages and API documents only. The source is the `dart-lang/sdk` repository at the release tag and every repository its `DEPS` file names, fetched by `gclient` | D1 below |

nixpkgs packages Dart from the prebuilt SDK and pins no source of it.
Debian has no Dart SDK (its `dart` source package is another program).

## The units

| Unit | What |
|---|---|
| D1 | the sources: the `sdk` repository at the tag and the repositories of `DEPS` that the runtime build reads (`runtime/`, double-conversion, zlib, BoringSSL for `dart:io` sockets), each pinned by commit and Nix hash in the pattern of `tools/nix/git-sources.json`, with a check that refuses a `DEPS` entry the build reads and the pins leave out; no `gclient` fetch |
| D2 | the build of `dart_precompiled_runtime` for `x86_64-nonos-user`: the `gn` files of the release with the toolchain of the tree in place of the prebuilt clang that `DEPS` names; compressed pointers off; the profiler off |
| D3 | `gen_snapshot` from the pinned prebuilt SDK, a hello program as assembly, linked, the native check, the call probe |
| D4 | `dart-test`: chosen tests of `tests/language` and `tests/corelib` of the tag, each compiled ahead on the build machine, linked into one program by case, in the runner pattern of `userland/nonos_ocaml/suite`; the Linux reference is the same set on the host |
| D5 | the dev-only capsule, the steps file, the `dart` suite of `tools/nonos_libc_compare` |
| D6 | aarch64 |

`gen_snapshot` of the prebuilt SDK and the runtime built in D2 must be of
one release, as the snapshot format changes between releases; D3 checks
the version string of both.

## What Dart asks of NONOS

| Part | On NONOS |
|---|---|
| the isolates, the GC threads, the message loop | pthreads, futex and epoll of the C library |
| the heap | anonymous `mmap`; with compressed pointers the VM reserves 4 GiB at once, which NONOS would map whole, so D2 builds without them |
| the sampling profiler | a signal to another thread; built off |
| `Process.run`, `Process.start` | `fork` and `exec` are ENOSYS; the tests that use them are skips |
| `dart:ffi` callbacks made at run time | code written at run time; refused, the tests are skips |
| the JIT VM, `dart run` | needs memory written and then executed: an ADR first, not in this plan |

## Trust path

AOT needs no ADR. A JIT Dart VM would need the ADR of
[the gaps page](native-runtimes-gaps.md), section on the kernel.

## Before 2026-12-14

No. D1 alone is a pin of tens of repositories by commit, and no source of
the VM is in the tree or in a tarball the build machine can fetch whole.
The size of the Linux reference is read from the tag in D4.

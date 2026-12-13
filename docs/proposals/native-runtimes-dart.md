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
| Source of the VM | no tarball: the release directory holds the SDK, Debian packages and API documents only. The source is the `dart-lang/sdk` repository at the release tag and the repositories its `DEPS` file names | commit and Nix tree hash in [`tools/nix/dart-sources.json`](../../tools/nix/dart-sources.json) (D1 below) |

nixpkgs packages Dart from the prebuilt SDK and pins no source of it.
Debian has no Dart SDK (its `dart` source package is another program).

## The pins (D1)

[`tools/nix/dart-sources.json`](../../tools/nix/dart-sources.json) holds
the release, the SDK zip by the sha256 of its `.sha256sum`, and eight git
sources, each by commit, the path `DEPS` gives it and the tree hash
fetchgit gives it:

| Path under the sdk | Repository | Why the runtime build reads it |
|---|---|---|
| `.` | `dart.googlesource.com/sdk.git` at the tag 3.14.3 | `runtime/`, `build/`, `.gn`, and `double-conversion`, which the sdk holds in `third_party/` |
| `third_party/zlib` | `chromium/src/third_party/zlib.git` | `//third_party/zlib` of `runtime/bin/BUILD.gn` |
| `third_party/boringssl/src` | `boringssl.googlesource.com/boringssl.git` | `//third_party/boringssl` of `runtime/bin/BUILD.gn`, for `dart:io` sockets |
| `third_party/icu` | `chromium/deps/icu.git` | `//third_party/icu:icuuc` of `runtime/vm/BUILD.gn` |
| `third_party/perfetto/src` | `external/github.com/google/perfetto` | `//third_party/perfetto:libprotozero` of `runtime/vm/BUILD.gn` |
| `third_party/libcxx`, `libcxxabi`, `libc` | `llvm-project/libcxx`, `libcxxabi`, `libc` | `build/config/BUILDCONFIG.gn` and `build/secondary/third_party/libcxx` |

The cipd entries the build reads are named in `replaced` with what takes
their place: `gn` and `ninja` of nixpkgs, the toolchain of the tree for the
prebuilt clang, the NONOS C library for the two Debian sysroots. The sdk
has no `buildtools/` of its own: its gn files are all in `build/`.

`python3 -m nonos_dart check` (in `tools/`) fetches the sdk at the pinned
commit, holds it to its tree hash and refuses a `DEPS` entry the build
reads and the pins leave out, a pin of another commit or repository, and a
pin the build does not read
([`tools/nonos_dart/check.py:25`](../../tools/nonos_dart/check.py#L25 "problems")).
What the build reads is every path the gn files of `.gn`, `build/` and
`runtime/` and the `#include` lines of `runtime/` name, and the entries of
`DEPS` that hold those paths, for a Linux x64 build host
([`tools/nonos_dart/reads.py:90`](../../tools/nonos_dart/reads.py#L90 "read_entries")).
`python3 -m nonos_dart verify --zip` fetches every pin again and holds it
to its hash; `self-test` runs the check over a small tree, with and without
one pin. The tests of `tools/nonos_dart` run in the static lane, with
`test_reverts.py`, which undoes each refusal and needs its test to fail.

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
the version string of both. On an x86-64 Linux host, the pinned SDK says
`Dart SDK version: 3.14.3 (stable) (Tue Dec 8 00:01:08 2026 -0800) on
"linux_x64"` for `gen_snapshot --version`, its `revision` file names the
commit of the sdk pin, and `gen_snapshot --snapshot_kind=app-aot-assembly`
of a hello program writes a snapshot of hash
`6b959e9909a17b8e29b0663a6d99e646` with the features `product x64 linux
no-compressed-pointers`. That hash is the MD5 of the fifteen files of
`runtime/vm` that the version script of the pinned sdk names, so a
runtime built from the pins takes the snapshot when it is built with the
same features.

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

D1: `DEPS` names 78 entries, 40 of them git repositories, of which the
runtime build reads seven, pinned with the sdk.

D2 and D3 are built ([`userland/nonos_dart`](../../userland/nonos_dart/README.md)):
`dartaotruntime` (the `dart_precompiled_runtime` of the table above, under
the name of the gn files of 3.14.3) and the engine archive of the same VM,
by the gn files of the tag with `nonos-cc` and `nonos-c++` in place of the
prebuilt clang, and `dart-hello`, a hello program compiled ahead and linked
with the archive into one static program, which `tools/nonos-native-check`
holds and whose snapshot is of the release of the runtime
([`tools/nonos_dart/agree.py`](../../tools/nonos_dart/agree.py)). Its
objects linked with the stock musl print what `dartaotruntime` of the SDK
prints for the same program on Linux. The VM runs on a thread `main`
starts. On the main thread the C library gave a stack of one page, as
`pthread_getattr_np` of musl measured it with `mremap`, which NONOS
refuses; it now gives the 2 MiB the kernel maps
([`pthread_getattr_np.c`](../../userland/nonos_musl/overlay/src/thread/pthread_getattr_np.c)),
and the thread stays. No booted run is recorded. The size of the Linux reference is
read from the tag in D4.

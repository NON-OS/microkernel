# Dart: the pins (D1)

The release, the SDK zip and the git sources the Dart route pins, and how each is held; part of [Dart: ahead of time, the snapshot linked in](native-runtimes-dart.md).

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

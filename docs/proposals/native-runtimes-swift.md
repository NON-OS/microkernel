# Swift: Embedded Swift, then the full standard library

Part of the [native runtimes plan](native-runtimes-plan.md). This page
gives the two Swift routes, what each runs on NONOS and what each costs.
It is for someone choosing the Swift units and a reviewer checking that
neither needs a JIT.

## The sources and the compiler

- The compiler runs on the build machine and is never built: the nixpkgs
  of `flake.lock` carries `swiftPackages.swiftc` 6.2.4, in its binary cache
  as a 231,989,177 byte download (869,668,152 bytes in the store, with
  `llvm-17.0.0-lib` of 585,321,528 bytes beside it), held to that version
  by [`tools/nix/pins.nix`](../../tools/nix/pins.nix). Its standard
  library package moves `lib/swift/embedded` and `lib/swift_static` to its
  development output (`pkgs/development/compilers/swift/by-name/st/stdlib/package.nix`
  of nixpkgs, 63,060,416 bytes), which holds the embedded `Swift.swiftmodule`
  for `x86_64-unknown-linux-gnu` alone, with its Unicode data tables.
- The sources of the runtime: nixpkgs pins the 22 repositories of the
  Swift release in `pkgs/development/compilers/swift/sources.json` by
  hash (`swift`, `swift-corelibs-libdispatch`, `swift-foundation`,
  `swift-foundation-icu`, `swift-corelibs-foundation` and the others).
  Debian 13 carries Swift 6.2.3 as one tarball, `swiftlang_6.2.3.orig.tar.xz`,
  242,807,484 bytes, sha256
  `aecd40a4ffcc7484ba74d0736d4d520b5b45e405bbe0ec5bad68591f1ec4adab`,
  from the `Checksums-Sha256` of `swiftlang_6.2.3-1.dsc`, one release
  before the compiler. The runtime and the compiler must be of one
  release, so the source is the `src` of `swiftc` of the same nixpkgs
  (`swift-6.2.4-RELEASE`, held to its hash in `sources-6.2.json`), which
  [`userland/nonos_swift/swift.sh`](../../userland/nonos_swift/swift.sh)
  holds to the version of the compiler.

## Route 1: embedded Swift (S1, S2)

Embedded Swift compiles a whole program with no runtime metadata, no
reflection and no `any` of a class-bound existential; the generic code of
the standard library is specialised into the program. The object it
writes calls only a few C library functions (`malloc`, `free`,
`posix_memalign`, `putchar`), so it links with `nonos-cc` against the C
library like any C object.

| | |
|---|---|
| What runs | structs, enums, classes with reference counting, generics, closures, `String` with Unicode (the data tables of the standard library are linked as an archive), integer and floating point, arrays and dictionaries |
| What does not | Foundation, `Codable`, `Mirror`, existentials of non-class protocols, concurrency (experimental in Embedded Swift and left out) |
| Gaps of NONOS met | `arc4random_buf`, which `Dictionary` and `Set` seed their hashing from, now in the C library ([`arc4random.c`](../../userland/nonos_musl/overlay/src/nonos/arc4random.c "arc4random_buf")); nothing else: no threads, no signals, no `dlopen`, no code written at run time |
| Target | `x86_64-unknown-linux-gnu` with `-enable-experimental-feature Embedded -wmo`, then `nonos-cc`; the native check holds every object |
| Suite | the executable tests of `test/embedded` of the pinned `swift` source: each compiled on the build machine as a module of one program, one case each build lit runs of a test (`-Onone`, `-O`, `-Osize` where it runs all three), the `CHECK` lines of each test matched as FileCheck matches them ([`userland/nonos_swift`](../../userland/nonos_swift/README.md)) |
| Linux reference | the same objects linked with the stock musl: `SUMMARY total 141 pass 75 fail 0 crash 0 timeout 0 skip 66` |
| Units | S1 (compiler, x86_64, the suite and the dev-only capsule `swift-embedded-test`), S2 (aarch64) |

S1 does not satisfy a full Swift row: it is the language without its
runtime. It is listed first because it costs two units and gives a
working native Swift compiler pipeline that S3 reuses.

## Route 2: the standard library and its runtime (S3 to S7)

| Unit | What it builds |
|---|---|
| S3 | the Swift runtime and standard library (`stdlib/public`) for `x86_64-unknown-linux-musl`, built by the cached compiler over the headers of the C library and libc++, static only; the backtracer and the crash handler off |
| S4 | `swift-corelibs-libdispatch` over the threads, futex, epoll, eventfd and timerfd of the C library |
| S5 | `swift-foundation`, FoundationEssentials alone: FoundationInternationalization needs the ICU data, which does not fit in a 16 MiB program |
| S6 | `swift-test`: chosen executable tests of `test/stdlib` run with `StdlibUnittest` in process (`--stdlib-unittest-in-process`), as its out-of-process mode starts a child |
| S7 | aarch64 |

The runtime writes no machine code at run time; it finds its metadata
through the sections of the static program. `Process` of Foundation needs
`posix_spawn` of a program the store carries, and a case that starts one
is a skip. Concurrency runs on the executor of libdispatch.

## Trust path

Neither route needs an ADR. The Swift REPL and `swift run` of a script
compile and run code in memory through LLDB and a JIT; they are not part
of either route.

## Before 2026-12-14

S1 is built and checked on the host: `swift-hello` and
`swift-embedded-test` pass `tools/nonos-native-check`, and the Linux
reference above passes. No booted run has been recorded. `Dictionary` and
`Set` needed `arc4random_buf`, which the C library has since added.

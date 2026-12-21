# nonos_swift: embedded Swift for NONOS

Swift programs compiled as Embedded Swift by the pinned Swift compiler and
linked with the NONOS C library, and `swift-embedded-test`, the program of
the development capsule
[`userland/capsule_swift_embedded_test`](../capsule_swift_embedded_test/README.md).
This page is for someone building them, changing what the test program
carries or reading its records. It is the first unit (S1) of
[the Swift route](../../docs/proposals/native-runtimes-swift.md).

## The compiler and the sources

- The compiler runs on the build machine and is never built here: the
  `swiftPackages` of the nixpkgs of `flake.lock`, Swift 6.2.4, held to that
  version by [`tools/nix/pins.nix`](../../tools/nix/pins.nix).
  [`tools/nix/shell.nix`](../../tools/nix/shell.nix) names three paths of
  it: `NONOS_SWIFT_FRONTEND`, the `swift-frontend` of `swiftc`;
  `NONOS_SWIFT_RESOURCE`, the `lib/swift` of the dev output of `stdlib`,
  which holds the embedded standard library for `x86_64-unknown-linux-gnu`
  and its Unicode data tables; and `NONOS_SWIFT_SRC`, the source of
  `swiftc` (nixpkgs holds it to its hash in `sources-6.2.json`), whose
  `test/embedded` the test program carries.
- [`swift.sh`](swift.sh) refuses a frontend found on `PATH`, a resource
  directory without the embedded `Swift.swiftmodule`, and a frontend and
  source of two releases.
- [`swiftc.sh`](swiftc.sh) compiles one file as Embedded Swift
  (`-enable-experimental-feature Embedded`), the whole module in one job,
  into a position independent object. The object calls only functions of
  the C library (`malloc`, `free`, `posix_memalign`, `putchar`, `memmove`
  and the like), so `nonos-cc` links it like any C object.

## What runs and what does not

Embedded Swift has no runtime metadata, no reflection and no existential
of a protocol that is not class bound; the generic code of the standard
library is specialised into the program. It writes no code at run time,
starts no thread and takes no signal.

- [`hello.swift`](hello.swift): a class with reference counting and a
  `deinit`, generics, closures, an enum with payloads, `String` with
  Unicode, floating point. Its output on Linux is
  [`hello.expected`](hello.expected) ([`test/hello.sh`](test/hello.sh)).
- `Dictionary` and `Set` seed their hashing from `arc4random_buf`, which
  musl 1.2.6 does not have and the NONOS C library adds over `getrandom`
  ([`arc4random.c`](../nonos_musl/overlay/src/nonos/arc4random.c "arc4random_buf")).
  The dictionary and set tests of `test/embedded` ask for macOS, and stay
  skips of the list for that reason.

## swift-embedded-test

- [`suite/cases.txt`](suite/cases.txt): the executable tests of
  `test/embedded` (a file with `REQUIRES: executable_test`), 75 run lines
  of 50 tests and 66 skip lines, each skip with its reason, as
  [`tools/nonos_swift/select.py`](../../tools/nonos_swift/select.py) makes
  it of the pinned source. A test runs when its REQUIRES the build meets,
  its RUN lines are `%target-run-simple-swift` lines or a compile, a link
  with `Inputs/print.c` and `%target-run %t/a.out | %FileCheck %s`, with
  flags of a whole-module compile alone (`-wmo` is the one flag dropped, as
  the frontend compiles the whole module anyway; `-g` is kept), its CHECK
  lines the runner matches, and it neither calls `exit` nor defines a C
  symbol by name. Each `%target-run-simple-swift` line is a build of its
  own, as lit runs each: a test with K of them is the run lines `NAME#1` to
  `NAME#K` ([`tools/nonos_swift/runs.py`](../../tools/nonos_swift/runs.py)),
  so the `-Onone`, `-O` and `-Osize` builds of 16 tests are all cases.
- [`suite/build.sh`](suite/build.sh) compiles each run line as a module
  `tN` whose main is `swift_case_N`
  ([`suite/build.sh:57`](suite/build.sh#L57 "entry-point-function-name")),
  with the flags of its build. The modules are of different flags
  (`-Onone`, `-O`, `-Osize`, `-throws-as-traps`,
  `-enforce-exclusivity=none`), so the same runtime and standard library
  symbol has different code in different objects: `llvm-objcopy` makes
  every symbol a module defines local but its `swift_case_N`
  ([`suite/build.sh:58`](suite/build.sh#L58 "keep-global-symbol")), and
  each case runs its own copy of that code. The objects are linked with the
  runner, the table of
  [`tools/nonos_swift/gen.py`](../../tools/nonos_swift/gen.py) and the
  Unicode data tables into one static PIE of about 1.2 MiB, held to
  `tools/nonos-native-check` and to 16 MiB.
- The runner calls the main of a case with its standard output in a file
  ([`suite/case.h:66`](suite/case.h#L66 "run_case")) and holds that output
  to the CHECK lines of the test as FileCheck does
  ([`suite/check.h:69`](suite/check.h#L69 "meets")): `CHECK`,
  `CHECK-NEXT`, `CHECK-SAME`, `CHECK-EMPTY`, `CHECK-NOT` and `CHECK-LABEL`
  of the default prefix, a space matching any run of spaces and tabs. A
  case passes when its main returns 0 and its output meets them. Records
  go to a descriptor of their own; the place of a run is kept in
  `/tmp/swift-embedded-test.at` (`place.h` of
  [`userland/nonos_perl/suite`](../nonos_perl/suite)), so
  `swift-embedded-test resume` goes on after a batch of 240 s or after a
  case that ended the process, which it records as a `CRASH`.

## Installed size

Nothing is installed on NONOS for Swift: the compiler runs on the build
machine, and Embedded Swift links the parts of the standard library a
program uses into that program.

## Checks

- `suite/check.sh`: the runner over [`suite/fixture/cases.c`](suite/fixture/cases.c),
  ten cases, one for each rule, and a case that ends the process; the
  records of a run and a resume are
  [`suite/fixture/records.expected`](suite/fixture/records.expected).
  [`test/reverts.sh`](test/reverts.sh) undoes eight rules of the runner one
  at a time; each is caught by those records.
- [`test/filecheck.sh`](test/filecheck.sh): on the Linux reference, the
  output of every run line passes FileCheck of LLVM, and the output of
  each run line against the CHECK lines of the next is refused or passed
  alike by the runner and by FileCheck (45 of the 75 pairs refused).
- [`suite/host.sh`](suite/host.sh): the Linux reference, the same objects
  linked with the stock musl of the pinned tarball (it reads no NONOS C
  library; `NONOS_SWIFT_HOST` names where that musl is built):
  [`test/swift-embedded-test.expected`](test/swift-embedded-test.expected),
  `SUMMARY total 141 pass 75 fail 0 crash 0 timeout 0 skip 66`.
- `python3 -m unittest discover -s tools/nonos_swift -t tools`: the reading
  of REQUIRES, RUN and CHECK lines, the list and the table.
- [`test/swift-embedded-test.steps`](test/swift-embedded-test.steps) drives
  the capsule on a development image; `python3 -m nonos_libc_compare
  LINUX_LOG SERIAL_LOG --suite swift` compares the two. No booted run has
  been recorded.

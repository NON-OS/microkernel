# Plan: native runtimes for R, Swift, Dart, .NET and Julia

Status: plan. R and the first Swift unit are built, the rest is not. These
pages are for someone choosing the next language port of NONOS, and for a
reviewer checking why the ports come in this order and which of them touch
the trust path.

## What counts as native

A runtime is native when it is built for the NONOS user target
(`x86_64-nonos-user`, then `aarch64-nonos-user`) against the NONOS C
library (`userland/nonos_musl`) or the NONOS Rust std platform layer
(`toolchain/nonos-std`), and no code of the language traps into the kernel
by itself. `tools/nonos-native-check` refuses an object or a program that
does ([`tools/nonos-native-check:17`](../../tools/nonos-native-check#L17 "trap into the kernel")).
A runtime under the Linux personality (`userland/capsule_linux`) is not
native and no route on these pages uses it.

## Kotlin is already served

Kotlin/JVM runs on the Java runtime of `userland/nonos_java`. The tree
holds its suite (`userland/nonos_kotlin/suite`), its steps file
(`userland/nonos_kotlin/test/kotlin-test.steps`), its compare suite
([`tools/nonos_libc_compare/suites.py:69`](../../tools/nonos_libc_compare/suites.py#L69 "kotlin"))
and its capsule, `java-test`, which starts it as `java-test kotlin`
([`userland/capsule_java_test/Capsule.mk:11`](../../userland/capsule_java_test/Capsule.mk#L11 "java-test kotlin")).
Kotlin is therefore not in this plan. Kotlin/Native is a separate port with
a backend target and a runtime of its own (`userland/nonos_kotlin/README.md`).

## The order

Each language is ranked by value over cost. Value is how much of the
language a NONOS program gets. Cost is in units: one unit is one commit of
the size of the GHC port (`userland/nonos_haskell` and
`userland/capsule_haskell_test`): recipe, pins, native check, a dev-only
test capsule, its steps file, its compare suite and a Linux reference.

| Rank | Language | Route | Units | Trust-path ADR | Booted run before 2026-12-14 | Page |
|---|---|---|---|---|---|---|
| 1 | R | R 4.6.2 built with the flang of the pinned Nix tree on the build machine and flang-rt for NONOS | 3 | none; R1 adds one row to a seal check that keeps its refusal, designed on [its page](native-runtimes-r-tests.md) | R1 can be built and committed; the booted run is a guest job not counted on | [R](native-runtimes-r.md) |
| 2 | Swift | Embedded Swift first, then the standard library, the runtime and FoundationEssentials for NONOS | 2, then 5 | none | no | [Swift](native-runtimes-swift.md) |
| 3 | Dart | AOT only: the snapshot as assembly linked into one program with the precompiled runtime | 6 | none for AOT; one for the JIT VM | no | [Dart](native-runtimes-dart.md) |
| 4 | .NET | NativeAOT, with the runtime archives built for NONOS | 7 | none for NativeAOT; one for CoreCLR or the Mono JIT | no | [.NET](native-runtimes-dotnet.md) |
| 5 | Julia | no route without a JIT | 15 or more | one, before any unit | no | [Julia](native-runtimes-julia.md) |

R is first because it needs no JIT, no signal between threads and no
change of the kernel: its gaps are the dynamic loader and a Fortran
compiler, both answered on the build machine. Swift is second because its
runtime writes no code at run time and its compiler, Swift 6.2.4, is in the
binary cache of the nixpkgs of `flake.lock`. Dart and .NET need their runtimes built from
sources that no tarball holds whole, and .NET also needs threads stopped
by a signal. Julia cannot run without code written at run time.

## Why no booted pass is promised

A booted run is a guest job on the build runner. No unit here is booted
yet, so every NONOS outcome on these pages is a prediction. R1 is the only
unit small enough to be built, checked on the build machine and committed
before 2026-12-14; its booted run waits for a guest job.

## Pins

Every source is pinned by sha256 through `pkgs.fetchurl`, as
`tools/nix/haskell-test.nix` pins GHC. Where nixpkgs already pins a
source or caches a compiler, the plan reads it from the nixpkgs revision of
`flake.lock`. The sizes and store paths quoted on these pages come from a
nixpkgs unstable tree of the same LLVM 21.1.8 and its binary cache; the
first unit of each language reads them again at the pinned revision.

## Pages

- [The gaps of NONOS each runtime meets](native-runtimes-gaps.md)
- [R: the route and its evidence](native-runtimes-r.md)
- [R1: the first unit, fully specified](native-runtimes-r-unit.md)
- [R1: the case set and the runner](native-runtimes-r-runner.md)
- [R1: tests, reverts and registration](native-runtimes-r-tests.md)
- [Swift](native-runtimes-swift.md)
- [Dart](native-runtimes-dart.md)
- [.NET](native-runtimes-dotnet.md)
- [Julia](native-runtimes-julia.md)

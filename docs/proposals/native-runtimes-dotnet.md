# .NET: NativeAOT, with its runtime built for NONOS

Part of the [native runtimes plan](native-runtimes-plan.md). This page
compares the .NET routes, says which one needs no JIT and lists what that
one asks of NONOS. It is for someone choosing the .NET units and a reviewer
checking which routes need an ADR.

## The routes

| Route | What runs on NONOS | Code written at run time | Verdict |
|---|---|---|---|
| CoreCLR with RyuJIT | the full runtime | yes: every method is compiled on first call; its W^X mode maps the same memory twice, through a shared file | needs an ADR; not costed |
| Mono with its JIT | the runtime of the Mono 6.14 tree | yes | needs an ADR; not costed |
| Mono interpreter only | IL interpreted; the transitions to native code are made by trampolines that the JIT writes at run time unless the whole class library is compiled ahead (`--aot=full,interp`, as for iOS) | none with full AOT | possible, but the Mono class library is the old .NET Framework set and the Mono 6.14 tree is no longer the runtime of current .NET; ranked below NativeAOT |
| NativeAOT | ILCompiler (`ilc`) compiles the program and the class library it uses to one object on the build machine; the runtime is a static library linked with it | none | chosen |

## The sources

- .NET 10.0.16 is the latest runtime
  (`builds.dotnet.microsoft.com/dotnet/release-metadata/10.0/releases.json`,
  which gives the sha512 of every file).
- The NativeAOT compiler for a musl target:
  `runtime.linux-musl-x64.microsoft.dotnet.ilcompiler` 10.0.16 on
  nuget.org, 13,860,400 bytes, holds `tools/ilc`, the JIT libraries it
  compiles with (`libclrjit_*.so`, `libjitinterface_x64.so`) and sources
  under `native/src`, and no runtime archive. The runtime archives
  (`libRuntime.WorkstationGC.a`, `libbootstrapper.o`,
  `libSystem.Native.a`) and the class library it compiles are in
  `microsoft.netcore.app.runtime.nativeaot.linux-musl-x64` 10.0.16, built
  for Linux and musl, not for NONOS. Both are of the VMR commit the
  nuspec of each names.
- The source: nixpkgs builds .NET 10 from the VMR, the one repository that
  holds the runtime, the SDK and their tools, pinned by
  `pkgs/development/compilers/dotnet/10.0/release-info.json` (`tarballHash`
  and the source-built artifacts tarball with its hash). The SDK for the
  build machine, `dotnet-sdk_10`, is in the binary cache of a nixpkgs
  unstable tree, 177,766,723 bytes; N1 reads it again at the pinned
  revision.

## The units

| Unit | What |
|---|---|
| N1 | a probe that does not count as native: a hello program compiled by the pinned musl `ilc`, linked with its prebuilt archives and `nonos-cc`; the native check and the call probe list every trap and refused call |
| N2, N3 | the NativeAOT runtime (`src/coreclr/nativeaot/Runtime`), the GC and `System.Native` of the VMR built for `x86_64-nonos-user` with the toolchain of the tree, static only |
| N4 | the gaps below answered in the runtime, each refused with the errno Linux gives where it cannot be |
| N5 | `dotnet-test`: chosen tests of `src/tests` of the VMR runtime that NativeAOT builds as single programs, linked one program by case; the Linux reference is the same set on linux-musl-x64 |
| N6 | the dev-only capsule, steps file, `dotnet` compare suite |
| N7 | aarch64 |

## N1: the probe

[`tools/nix/dotnet-sources.json`](../../tools/nix/dotnet-sources.json)
pins the three packages by size, sha256 and the sha512 NuGet publishes,
and the SDK, the musl loader and the libraries `ilc` loads by Nix store
path and NAR hash; [`tools/nonos_dotnet`](../../tools/nonos_dotnet/__init__.py)
holds each before use
([`held.py:46`](../../tools/nonos_dotnet/held.py#L46 "problems"),
[`store.py:39`](../../tools/nonos_dotnet/store.py#L39 "problems")) and
holds the packages to one release and commit
([`agree.py:79`](../../tools/nonos_dotnet/agree.py#L79 "problems")).
[`userland/nonos_dotnet`](../../userland/nonos_dotnet/README.md) compiles a
hello program with the pinned `ilc` and links it with `nonos-cc`:
`tools/nonos-native-check` takes the program and its parts, and the same
parts linked with the stock musl print the expected lines on Linux. The
call probe and the cases of the C library give the gaps N4 answers:

- the runtime makes the page of its GS cookie in `.rodata` writable with
  `mprotect` before any output; NONOS changes no live mapping
  ([`map.c:111`](../../userland/nonos_musl/overlay/src/nonos/map.c#L111 "__nonos_mprotect")),
  so the runtime does not start (exit code 255 under the probe with a
  rule that refuses it); a runtime built in N2 can keep the cookie in
  writable data;
- the barrier of `FlushProcessWriteBuffers`: `membarrier` is refused
  ([`sys.c:725`](../../userland/nonos_musl/overlay/src/nonos/sys.c#L725 "SYS_membarrier")),
  and the fallback `mprotect` of a live page fails the same way, unchecked
  by the release build, so the barrier is lost (the row below);
- the main thread stack: `mremap` is refused
  ([`sys.c:647`](../../userland/nonos_musl/overlay/src/nonos/sys.c#L647 "SYS_mremap")),
  so musl gives the runtime a main thread stack of one page;
- the probe refuses the `clone` of the finalizer thread
  ([`sys.c:730`](../../userland/nonos_musl/overlay/src/nonos/sys.c#L730 "SYS_clone")),
  a call the C library never makes; with a local rule that lets it
  through, the program runs to its last line;
- `get_mempolicy` (no case) and `prctl` (`EINVAL`,
  [`sys.c:726`](../../userland/nonos_musl/overlay/src/nonos/sys.c#L726 "SYS_prctl"))
  are answered and the runtime goes on;
- the reads under `/proc` and `/sys` and the 256 MiB reservation of the GC
  pass through the probe; what NONOS answers is not predicted.

No source of the VMR of 10.0.16 is pinned: `releases.json` names none,
and the nixpkgs of `flake.lock` pins the VMR of 10.0.12 (tag `v10.0.112`),
whose tarball cache.nixos.org serves. N2 builds one release: the VMR at
the commit of the pins, or that of 10.0.12 with N1 pinned again at it.

## What NativeAOT asks of NONOS

| Part | On NONOS | Answer |
|---|---|---|
| GC suspension of a thread running managed code | a signal to that thread; NONOS delivers none | none in the C library: with one managed thread and the finalizer waiting in native code no suspension signal is sent; a program with a second managed thread that never calls out could stop the GC. A full answer needs the kernel to move a computing thread, the subject of ADR 0002, widened |
| `FlushProcessWriteBuffers` | `membarrier`, ENOSYS, then a page toggled with `mprotect`, ENOSYS on a live page | N4: on a single core it is a barrier; on more it needs a kernel call, a trust-path design |
| the GC region range | a reservation of hundreds of GiB by default | `GCRegionRange` and `GCHeapHardLimit` set small in the program |
| `Process.Start` | `fork`, `exec` ENOSYS | tests skipped |
| delegates passed to native code as closures | thunk pages from a template in the program | no code written; kept |

## Trust path

NativeAOT itself needs no JIT ADR. Two of its gaps are kernel changes:
the signal to a computing thread and a process-wide memory barrier. Each
is a design first, before N4 can serve a program with several managed
threads. CoreCLR and the Mono JIT need the JIT ADR.

## Before 2026-12-14

No. N1 is a probe, not a port: the program it builds is predicted to stop
at its start at the first gap above, and N2 is a build of the VMR runtime that no
unit has tried.

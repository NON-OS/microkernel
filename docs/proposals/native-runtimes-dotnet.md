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
| N4 | the [gaps](native-runtimes-dotnet-probe.md#n4-the-gaps-and-their-answers) answered in the runtime, each refused with the errno Linux gives where it cannot be |
| N5 | `dotnet-test`: chosen tests of `src/tests` of the VMR runtime that NativeAOT builds as single programs, linked one program by case; the Linux reference is the same set on linux-musl-x64 |
| N6 | the dev-only capsule, steps file, `dotnet` compare suite |
| N7 | aarch64 |

## Parts

- [N1: the probe, and N4: the gaps and their answers](native-runtimes-dotnet-probe.md)
- [MkMprotect: a call that changes the protection of a page](native-runtimes-dotnet-mprotect.md)

## What NativeAOT asks of NONOS

| Part | On NONOS | Answer |
|---|---|---|
| GC suspension of a thread running managed code | a signal to that thread; NONOS delivers none | none in the C library: with one managed thread and the finalizer waiting in native code no suspension signal is sent; a program with a second managed thread that never calls out could stop the GC. A full answer needs the kernel to move a computing thread, the subject of ADR 0002, widened |
| `FlushProcessWriteBuffers` | `membarrier`, ENOSYS for every command, then a page made read-write and `PROT_NONE` with `mprotect`, both 0 by MkMprotect | on a single core it is a barrier; on more it rests on the TLB round of MkMprotect, which the guest job of `dotnet-hello` on more than one core is to show |
| the GC region range | a reservation of hundreds of GiB by default | `GCRegionRange` and `GCHeapHardLimit` set small in the program |
| `Process.Start` | `fork`, `exec` ENOSYS | tests skipped |
| delegates passed to native code as closures | thunk pages from a template in the program | no code written; kept |

## Trust path

NativeAOT itself needs no JIT ADR. Three of its gaps are kernel changes:
the signal to a computing thread, the change of protection of a live page
(without it the runtime does not start) and a process-wide memory
barrier. The change of protection is [MkMprotect](native-runtimes-dotnet-mprotect.md); the barrier rests
on its TLB round on x86 until the guest job shows it, with `membarrier`
still `ENOSYS`. The signal is a design first, reviewed before any kernel
code lands. CoreCLR and the Mono JIT need the JIT ADR.

## Before 2026-12-14

No. N1 is a probe, not a port: the program it builds stopped at its start
at the first [N4 gap](native-runtimes-dotnet-probe.md#n4-the-gaps-and-their-answers), which MkMprotect now answers, and no booted run
has been recorded; N2 is a build of the VMR runtime that no
unit has tried.

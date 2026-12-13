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
call probe, with the clone and mprotect rules of
[`rules_library.h`](../../userland/nonos_lua/test/rules_library.h), and
the cases of the C library give the gaps N4 answers. The probe predicts
exit code 255 and no output.

No source of the VMR of 10.0.16 is pinned: `releases.json` names none,
and the nixpkgs of `flake.lock` pins the VMR of 10.0.12 (tag `v10.0.112`),
whose tarball cache.nixos.org serves. N2 builds one release: the VMR at
the commit of the pins, or that of 10.0.12 with N1 pinned again at it.

## N4: the gaps and their answers

Each call site is read from the line tables of the release objects
(source lines of .NET 10.0.16).

| Gap | Call site | Answer on NONOS |
|---|---|---|
| the GS cookie | `InitGSCookie`, `nativeaot/Runtime/startup.cpp:202` and 219: `mprotect` of the page of `__security_cookie` (`.rodata`, the first, read-only `PT_LOAD` of the program image) to `PROT_READ \| PROT_WRITE`, then back to `PROT_READ` | `ENOSYS`: no NONOS call changes the protection of a live page ([`map.c:118`](../../userland/nonos_musl/overlay/src/nonos/map.c#L118 "NONOS has no call that changes a live mapping")); the runtime does not start (exit code 255). Answered by the kernel call below, a design for review; a runtime built in N2 can also keep the cookie in writable data |
| `membarrier` | `CanFlushUsingMembarrier`, `gc/unix/gcenv.unix.cpp:161` to 166 | `ENOSYS` for every command, `QUERY` too, as a kernel built without it ([`sys.c:725`](../../userland/nonos_musl/overlay/src/nonos/sys.c#L725 "SYS_membarrier")); .NET reads it as no barrier call and takes its fallback |
| the fallback barrier | `FlushProcessWriteBuffers`, `gc/unix/gcenv.unix.cpp:462` and 469: the helper page made read-write, then `PROT_NONE` | the first asks the protection the page has and is 0, as on Linux ([`map.c:120`](../../userland/nonos_musl/overlay/src/nonos/map.c#L120 "old == prot")); the second is `ENOSYS`, unchecked by the release build, so on more than one core the barrier is lost. Answered by the same kernel call |
| `get_mempolicy` | `NUMASupportInitialize`, `gc/unix/numasupport.cpp:60` | `ENOSYS`, as a kernel built without NUMA ([`memlock.c:65`](../../userland/nonos_musl/overlay/src/nonos/memlock.c#L65 "SYS_get_mempolicy")); .NET reads it as a machine without NUMA |
| `clone` | `pthread_create` from `PalStartBackgroundWork`, `nativeaot/Runtime/unix/PalUnix.cpp:824` (the finalizer), and `CreateSignalHandlerThread`, `native/libs/System.Native/pal_signal.c:538` | not a gap: the stock musl makes the call with `CLONE_VM` and `CLONE_THREAD`; the C library starts the thread over MkThreadSpawn ([`clone.c:27`](../../userland/nonos_musl/overlay/src/thread/clone.c#L27 "CLONE_VM")) and never makes it. The runtime makes no raw `clone` |
| the main thread stack | `pthread_getattr_np` of musl | `mremap` is refused ([`sys.c:647`](../../userland/nonos_musl/overlay/src/nonos/sys.c#L647 "SYS_mremap")): a stack of one page, which the hello program never reaches |
| `prctl` | thread names | `EINVAL` ([`sys.c:726`](../../userland/nonos_musl/overlay/src/nonos/sys.c#L726 "SYS_prctl")), which the runtime ignores |

The reads under `/proc` and `/sys` and the 256 MiB reservation of the GC
pass through the probe; what NONOS answers is not predicted. With a rule
that lets the `mprotect` of the program image through, the probe run
prints every line of the expected output and exits 0, so the GS cookie
is the one gap that stops the hello program.

## Design for review: a call that changes the protection of a page

Kernel ops are a trust path, so this is a design, not code. Two of the
gaps above need it: the cookie page of the program image and the
`PROT_NONE` half of the fallback barrier. MkMmap refuses a fixed range
over a mapped page
([`mmap.rs:68`](../../src/syscall/microkernel/memory/mmap.rs#L68 "any_mapped")),
and the C library serves `mprotect` only by unmapping and mapping a
`PROT_NONE` range again, zeroed. MkMmap also maps every page readable
whatever the protection asked
([`mmap.rs:49`](../../src/syscall/microkernel/memory/mmap.rs#L49 "PagePermissions::READ")),
so a `PROT_NONE` page of NONOS can be read today.

- **The call.** MkMprotect(addr, len, prot) on the pages of the calling
  process: page-aligned `addr`, `len` rounded up to pages, `prot` of read,
  write and execute only.
- **Refusals, before any page changes.** An unknown bit, an unaligned
  address or write with execute: `EINVAL`, as `flags_refused`
  ([`consts.rs:44`](../../src/syscall/microkernel/memory/consts.rs#L44 "flags_refused")).
  A page outside user space or not mapped: `ENOMEM`, as Linux. A page of a
  device window or a surface another process maps: `EACCES`; their
  protection is set by the broker and the surface registry. Execute gained
  by a page that is not executable now, or write asked of a page that is
  executable now: `EACCES`, so no page holds code written at run time (a
  JIT stays the subject of its own ADR).
- **The change.** The frames stay; each page gets the new permissions
  with `protect_span_in_asid`
  ([`span_protect_in_asid.rs:35`](../../src/memory/paging/manager/api/span_protect_in_asid.rs#L35 "protect_span_in_asid"))
  on the address space of the caller, with one TLB round. `PROT_NONE`
  keeps the frame and clears the user bit, so a touch faults. Image pages
  are private copies made at load
  ([`run.rs:61`](../../src/elf/loader/core/load_segment/run.rs#L61 "populate_page")),
  so a writable cookie page changes no other process.
- **The barrier.** The round selects the CPUs that run the address space
  and waits for each acknowledgement
  ([`round.rs:51`](../../src/memory/paging/manager/shootdown/round.rs#L51 "select(asid)"),
  [`round.rs:61`](../../src/memory/paging/manager/shootdown/round.rs#L61 "wait_for_acks")),
  which is what the fallback of `FlushProcessWriteBuffers` asks of
  `mprotect`. Whether an acknowledged round orders the memory writes of the
  interrupted threads as `membarrier` would, and what the call answers when
  a round is cut short, is for the review to settle; until then
  `membarrier` stays `ENOSYS`.
- **The C library.** `__nonos_mprotect` asks MkMprotect for a range it does
  not serve itself and keeps its table of ranges in step.
- **Proof.** The refusals as a pure function, with a host proof crate; the
  fake kernel of `userland/nonos_musl/test/fake` for the C library side; a
  booted run of `dotnet-hello` on more than one core as the guest job.

## What NativeAOT asks of NONOS

| Part | On NONOS | Answer |
|---|---|---|
| GC suspension of a thread running managed code | a signal to that thread; NONOS delivers none | none in the C library: with one managed thread and the finalizer waiting in native code no suspension signal is sent; a program with a second managed thread that never calls out could stop the GC. A full answer needs the kernel to move a computing thread, the subject of ADR 0002, widened |
| `FlushProcessWriteBuffers` | `membarrier`, ENOSYS for every command, then a page made read-write (0, the protection it has) and `PROT_NONE` (ENOSYS, a written page) with `mprotect` | on a single core it is a barrier; on more it needs the kernel call of the design above |
| the GC region range | a reservation of hundreds of GiB by default | `GCRegionRange` and `GCHeapHardLimit` set small in the program |
| `Process.Start` | `fork`, `exec` ENOSYS | tests skipped |
| delegates passed to native code as closures | thunk pages from a template in the program | no code written; kept |

## Trust path

NativeAOT itself needs no JIT ADR. Three of its gaps are kernel changes:
the signal to a computing thread, the change of protection of a live page
(without it the runtime does not start) and a process-wide memory
barrier. The last two share the design above. Each is a design first,
reviewed before any kernel code lands. CoreCLR and the Mono JIT need the
JIT ADR.

## Before 2026-12-14

No. N1 is a probe, not a port: the program it builds is predicted to stop
at its start at the first gap above, and N2 is a build of the VMR runtime that no
unit has tried.

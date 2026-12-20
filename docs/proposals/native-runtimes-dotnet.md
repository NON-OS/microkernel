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
the cases of the C library give the gaps N4 answers. The probe predicted
exit code 255 and no output before MkMprotect; with the `mprotect` of the
program image let through it predicted the expected lines and exit 0,
which is what the rule as it now stands answers. It has not been run
again with that rule.

No source of the VMR of 10.0.16 is pinned: `releases.json` names none,
and the nixpkgs of `flake.lock` pins the VMR of 10.0.12 (tag `v10.0.112`),
whose tarball cache.nixos.org serves. N2 builds one release: the VMR at
the commit of the pins, or that of 10.0.12 with N1 pinned again at it.

## N4: the gaps and their answers

Each call site is read from the line tables of the release objects
(source lines of .NET 10.0.16).

| Gap | Call site | Answer on NONOS |
|---|---|---|
| the GS cookie | `InitGSCookie`, `nativeaot/Runtime/startup.cpp:202` and 219: `mprotect` of the page of `__security_cookie` (`.rodata`, the first, read-only `PT_LOAD` of the program image) to `PROT_READ \| PROT_WRITE`, then back to `PROT_READ` | MkMprotect changes it in place ([`mprotect.rs:38`](../../src/syscall/microkernel/memory/mprotect.rs#L38 "sys_mprotect")): the page does not run and no execute is asked, so both calls are 0. The probe rule follows it (`rules_library.h`), and the run recorded with this call let through printed every line of `hello.expected` and exited 0; the probe was not run again with the rule as it now stands |
| `membarrier` | `CanFlushUsingMembarrier`, `gc/unix/gcenv.unix.cpp:161` to 166 | `ENOSYS` for every command, `QUERY` too, as a kernel built without it ([`sys.c:710`](../../userland/nonos_musl/overlay/src/nonos/sys.c#L710 "SYS_membarrier")); .NET reads it as no barrier call and takes its fallback |
| the fallback barrier | `FlushProcessWriteBuffers`, `gc/unix/gcenv.unix.cpp:462` and 469: the helper page made read-write, then `PROT_NONE` | both are 0: MkMprotect changes the page in place and ends with one TLB round over the CPUs that run the address space ([`src/memory/paging/manager/api/span_reprotect_in_asid.rs:61`](../../src/memory/paging/manager/api/span_reprotect_in_asid.rs#L61 "flush_tlb_range_smp")). Whether that round orders the writes of the interrupted threads on more than one core is the guest job of `dotnet-hello`; `membarrier` stays `ENOSYS` |
| `get_mempolicy` | `NUMASupportInitialize`, `gc/unix/numasupport.cpp:60` | `ENOSYS`, as a kernel built without NUMA ([`memlock.c:65`](../../userland/nonos_musl/overlay/src/nonos/memlock.c#L65 "SYS_get_mempolicy")); .NET reads it as a machine without NUMA |
| `clone` | `pthread_create` from `PalStartBackgroundWork`, `nativeaot/Runtime/unix/PalUnix.cpp:824` (the finalizer), and `CreateSignalHandlerThread`, `native/libs/System.Native/pal_signal.c:538` | not a gap: the stock musl makes the call with `CLONE_VM` and `CLONE_THREAD`; the C library starts the thread over MkThreadSpawn ([`clone.c:28`](../../userland/nonos_musl/overlay/src/thread/clone.c#L28 "CLONE_VM")) and never makes it. The runtime makes no raw `clone` |
| the main thread stack | `pthread_getattr_np` of musl | `mremap` is refused ([`sys.c:631`](../../userland/nonos_musl/overlay/src/nonos/sys.c#L631 "SYS_mremap")): a stack of one page, which the hello program never reaches |
| `prctl` | thread names | a thread names itself ([`thread_name.c:30`](../../userland/nonos_musl/overlay/src/nonos/thread_name.c#L30 "PR_SET_NAME")); the name of another thread goes through `/proc/self/task` and is refused, which the runtime ignores |

The reads under `/proc` and `/sys` and the 256 MiB reservation of the GC
pass through the probe; what NONOS answers is not predicted. With the
`mprotect` of the program image let through, the probe run printed every
line of the expected output and exited 0, so the GS cookie was the one gap
that stopped the hello program; MkMprotect now answers it.

## MkMprotect: a call that changes the protection of a page

Kernel ops are a trust path; this call was a design for review and is now
code. Two of the gaps above needed it: the cookie page of the program image
and the `PROT_NONE` half of the fallback barrier. MkMmap refuses a fixed
range over a mapped page
([`mmap.rs:78`](../../src/syscall/microkernel/memory/mmap.rs#L78 "any_mapped")).
MkMmap maps a `PROT_NONE` page with its frame and without the user bit
([`perms.rs:26`](../../src/syscall/microkernel/memory/perms.rs#L26 "page_permissions")),
so a touch from the program faults.

- **The call.** MkMprotect(addr, len, prot) on the pages of the calling
  process, with the Memory capability: page-aligned `addr`, `len` rounded
  up to pages and at most the bound of MkMmap, `prot` of read, write and
  execute only.
- **Refusals, before any page changes**, in the order of Linux
  ([`protect_rule.rs:54`](../../src/syscall/microkernel/memory/protect_rule.rs#L54 "call_pages")):
  an unaligned address, an unknown bit or write with execute `EINVAL`; a
  length of 0 answers 0; a range that wraps or leaves user space or a page
  not mapped `ENOMEM`. Then each page
  ([`protect_rule.rs:87`](../../src/syscall/microkernel/memory/protect_rule.rs#L87 "page_refusal")):
  execute gained by a page that is not executable now, write asked of a
  page that is executable now, write on the RELRO span the loader sealed,
  the clock page, a frame the surface registry holds, a device window or a
  huge page: `EACCES`. So no page holds code written at run time (a JIT
  stays the subject of its own ADR).
- **The change.** The frames stay; each page gets the new permissions and
  keeps the memory type of its leaf and of its record, and its record, on
  the frame it was judged on, or the walk stops there and the call answers
  `ENOMEM`
  ([`reprotect_in_asid.rs:37`](../../src/memory/paging/manager/mapping/reprotect_in_asid.rs#L37 "reprotect_in_asid")),
  with one TLB round at the end. `PROT_NONE` keeps the frame and clears the
  user bit, so a touch faults. Image pages are private copies made at load
  ([`run.rs:61`](../../src/elf/loader/core/load_segment/run.rs#L61 "populate_page")),
  so a writable cookie page changes no other process.
- **One change at a time.** The check and the change run under a lock of
  the address space, which MkMunmap takes too, and MkMmap from the check of
  its range to the end of the rollback of a failed map
  ([`space_lock.rs:69`](../../src/syscall/microkernel/memory/space_lock.rs#L69 "hold_own"),
  [`munmap.rs:65`](../../src/syscall/microkernel/memory/munmap.rs#L65 "hold_own"),
  [`mmap.rs:66`](../../src/syscall/microkernel/memory/mmap.rs#L66 "hold_own")),
  so no frame is unmapped and mapped again writable between the check of a
  page and its change. The interleaving model of the kernel proofs
  (`mprotect_rule/model.rs`) finds the race without it. The lock is the
  slot the exact ASID of the space claims, so a call of one process never
  waits behind the walk of another, and a waiter takes the interrupts of
  its CPU between tries
  ([`space_lock.rs:104`](../../src/syscall/microkernel/memory/space_lock.rs#L104 "take_pending_interrupts")).
- **The RELRO span.** The loader records the span it sealed on the
  address space
  ([`relro.rs:78`](../../src/elf/loader/core/relro.rs#L78 "note_relro_in_asid")),
  MkMunmap trims it
  ([`munmap.rs:73`](../../src/syscall/microkernel/memory/munmap.rs#L73 "trim_relro_in_asid")),
  and the record goes with the address space.
- **The barrier.** The round selects the CPUs that run the address space
  and waits for each acknowledgement
  ([`round.rs:51`](../../src/memory/paging/manager/shootdown/round.rs#L51 "select(asid)"),
  [`round.rs:61`](../../src/memory/paging/manager/shootdown/round.rs#L61 "wait_for_acks")),
  which is what the fallback of `FlushProcessWriteBuffers` asks of
  `mprotect`. On x86 each acknowledgement follows the interrupt on that CPU;
  other machines are not claimed, and `membarrier` stays `ENOSYS`.
- **The C library.** `__nonos_mprotect`
  ([`protect.c:33`](../../userland/nonos_musl/overlay/src/nonos/protect.c#L33 "__nonos_mprotect"))
  asks MkMprotect and keeps its table of ranges in step, the range marked
  kept after an `ENOMEM` that may follow a change in part; execute on a
  range it mapped `PROT_NONE` is still a fresh mapping.
- **Proof.** The refusals as a pure function with host proofs; the fake
  kernel of `userland/nonos_musl/test/fake` for the C library side; the
  attempts of `capsule_attack`; a booted run of `dotnet-hello` on more than
  one core is the guest job.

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
barrier. The change of protection is MkMprotect, above; the barrier rests
on its TLB round on x86 until the guest job shows it, with `membarrier`
still `ENOSYS`. The signal is a design first, reviewed before any kernel
code lands. CoreCLR and the Mono JIT need the JIT ADR.

## Before 2026-12-14

No. N1 is a probe, not a port: the program it builds stopped at its start
at the first gap above, which MkMprotect now answers, and no booted run
has been recorded; N2 is a build of the VMR runtime that no
unit has tried.

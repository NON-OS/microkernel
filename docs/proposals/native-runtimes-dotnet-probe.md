# .NET: the probe (N1) and the gaps (N4)

What the N1 probe found, and the gaps of N4 with the answer to each; part of [.NET: NativeAOT, with its runtime built for NONOS](native-runtimes-dotnet.md).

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
| `membarrier` | `CanFlushUsingMembarrier`, `gc/unix/gcenv.unix.cpp:161` to 166 | `ENOSYS` for every command, `QUERY` too, as a kernel built without it ([`userland/nonos_musl/overlay/src/nonos/sys.c:734`](../../userland/nonos_musl/overlay/src/nonos/sys.c#L734 "SYS_membarrier")); .NET reads it as no barrier call and takes its fallback |
| the fallback barrier | `FlushProcessWriteBuffers`, `gc/unix/gcenv.unix.cpp:462` and 469: the helper page made read-write, then `PROT_NONE` | both are 0: MkMprotect changes the page in place and ends with one TLB round over the CPUs that run the address space ([`src/memory/paging/manager/api/span_reprotect_in_asid.rs:61`](../../src/memory/paging/manager/api/span_reprotect_in_asid.rs#L61 "flush_tlb_range_smp")). Whether that round orders the writes of the interrupted threads on more than one core is the guest job of `dotnet-hello`; `membarrier` stays `ENOSYS` |
| `get_mempolicy` | `NUMASupportInitialize`, `gc/unix/numasupport.cpp:60` | `ENOSYS`, as a kernel built without NUMA ([`userland/nonos_musl/overlay/src/nonos/memlock.c:69`](../../userland/nonos_musl/overlay/src/nonos/memlock.c#L69 "SYS_get_mempolicy")); .NET reads it as a machine without NUMA |
| `clone` | `pthread_create` from `PalStartBackgroundWork`, `nativeaot/Runtime/unix/PalUnix.cpp:824` (the finalizer), and `CreateSignalHandlerThread`, `native/libs/System.Native/pal_signal.c:538` | not a gap: the stock musl makes the call with `CLONE_VM` and `CLONE_THREAD`; the C library starts the thread over MkThreadSpawn ([`clone.c:28`](../../userland/nonos_musl/overlay/src/thread/clone.c#L28 "CLONE_VM")) and never makes it. The runtime makes no raw `clone` |
| the main thread stack | `pthread_getattr_np` of musl | `mremap` is refused ([`userland/nonos_musl/overlay/src/nonos/sys.c:655`](../../userland/nonos_musl/overlay/src/nonos/sys.c#L655 "SYS_mremap")): a stack of one page, which the hello program never reaches |
| `prctl` | thread names | a thread names itself ([`thread_name.c:44`](../../userland/nonos_musl/overlay/src/nonos/thread_name.c#L44 "PR_SET_NAME")); the name of another thread goes through `/proc/self/task` and is refused, which the runtime ignores |

The reads under `/proc` and `/sys` and the 256 MiB reservation of the GC
pass through the probe; what NONOS answers is not predicted. With the
`mprotect` of the program image let through, the probe run printed every
line of the expected output and exited 0, so the GS cookie was the one gap
that stopped the hello program; MkMprotect now answers it.

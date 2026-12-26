# nonos_dotnet: the probe

What the NativeAOT probe runs, and what its output shows.

## The probe

[`test/hello.sh`](../test/hello.sh) links the same parts with the stock musl
of the pinned tarball, runs the program on Linux and holds its output to
[`hello.expected`](../hello.expected). [`test/probe.sh`](../test/probe.sh) runs
the call probe of nonos_lua over it, with the two rules of
[`rules_library.h`](../../nonos_lua/test/rules_library.h) that follow the C
library past its case table: a thread `clone` goes through, as the C
library starts that thread itself, and `mprotect` is answered as
MkMprotect answers it. Before MkMprotect the probe predicted exit code 255
and no output, with three calls refused:

```
mprotect ENOSYS 1
get_mempolicy ENOSYS 1
membarrier ENOSYS 1
```

With the `mprotect` of the program image let through it predicted every
line of `hello.expected` and exit 0, and that is what the rule as it now
stands answers; the probe has not been run again with it.

Each call, from the call site in the release objects (their line tables
name the source line of .NET 10.0.16) and the cases of the C library:

- `mprotect` stopped the program before MkMprotect. `InitGSCookie`
  ([`src/syscall/microkernel/memory/mod.rs:25`](../../../src/syscall/microkernel/memory/mod.rs#L25 "mprotect"), called from `InitDLL`
  at line 167) asks `PalVirtualProtect(&__security_cookie, 8,
  PAGE_READWRITE)`, which is `mprotect` of the page of
  `__security_cookie` with `PROT_READ | PROT_WRITE`; it writes the cookie
  and asks `PROT_READ` again at line 219. In the Linux link the cookie is at
  `0x23c000`, in `.rodata`, in the first `PT_LOAD` of the program (read
  only), and the probe sees `mprotect(0x23c000, 4096, PROT_READ |
  PROT_WRITE)`. That page is the program image, which the kernel maps from
  the flags of its segment
  ([`pte_flags.rs:23`](../../../src/elf/loader/core/load_segment/pte_flags.rs#L23 "pte_perms_from_phdr")).
  Before MkMprotect the call was `ENOSYS`, `RhInitialize` failed and the
  program exited 255 before its first line. MkMprotect changes the page in
  place ([`mprotect.rs:38`](../../../src/syscall/microkernel/memory/mprotect.rs#L38 "sys_mprotect")):
  it does not run and no execute is asked, so both calls are 0.
- `membarrier` is `ENOSYS` for every command, `MEMBARRIER_CMD_QUERY` too,
  as on a Linux kernel built without it
  ([`userland/nonos_musl/overlay/src/nonos/sys.c:734`](../../nonos_musl/overlay/src/nonos/sys.c#L734 "SYS_membarrier")):
  NONOS has no call that makes a barrier on the other cores that run a
  process. `CanFlushUsingMembarrier` (src/coreclr/gc/unix/gcenv.unix.cpp:161
  to 166) reads any failure of `QUERY` as no barrier call and maps a
  helper page instead, which `FlushProcessWriteBuffers` (lines 462 and
  469) turns read-write and then `PROT_NONE` with `mprotect` at each
  suspension of the threads, `GC.Collect` included. Both calls are 0:
  MkMprotect changes the page in place and ends with one TLB round over the
  CPUs that run the address space
  ([`src/memory/paging/manager/api/span_reprotect_in_asid.rs:61`](../../../src/memory/paging/manager/api/span_reprotect_in_asid.rs#L61 "flush_tlb_range_smp")).
  Whether that round is the barrier the GC needs on more than one core is
  the guest job of `dotnet-hello`.
- `get_mempolicy` is `ENOSYS`, as on a Linux kernel built without NUMA
  ([`userland/nonos_musl/overlay/src/nonos/memlock.c:69`](../../nonos_musl/overlay/src/nonos/memlock.c#L69 "SYS_get_mempolicy")).
  `NUMASupportInitialize` (src/coreclr/gc/unix/numasupport.cpp:60) reads
  any failure as a machine without NUMA and goes on.
- `clone` is not refused. Both threads of the program are made by
  `pthread_create`: the finalizer by `PalStartBackgroundWork`
  (src/coreclr/nativeaot/Runtime/unix/PalUnix.cpp:824) and the signal
  thread by `CreateSignalHandlerThread`
  (src/native/libs/System.Native/pal_signal.c:538). The stock musl
  makes the call with `CLONE_VM`, `CLONE_FS`, `CLONE_FILES`,
  `CLONE_SIGHAND`, `CLONE_THREAD`, `CLONE_SYSVSEM`, `CLONE_SETTLS`,
  `CLONE_PARENT_SETTID`, `CLONE_CHILD_CLEARTID` and `CLONE_DETACHED`; the
  C library starts the same thread over MkThreadSpawn
  ([`clone.c:28`](../../nonos_musl/overlay/src/thread/clone.c#L28 "CLONE_VM"))
  and never makes the call. No raw `clone` is made by the runtime.
- With the `mprotect` of the program image let through, the probe run
  printed every line of `hello.expected` and exited 0, with `mremap`
  refused as well.
  `mremap` is refused ([`userland/nonos_musl/overlay/src/nonos/sys.c:655`](../../nonos_musl/overlay/src/nonos/sys.c#L655 "SYS_mremap")),
  so `pthread_getattr_np` of musl gives the main thread a stack of one
  page, the bound the runtime takes for it; the hello program never
  reaches that bound.
- `prctl` keeps the name a thread gives itself ([`thread_name.c:44`](../../nonos_musl/overlay/src/nonos/thread_name.c#L44 "PR_SET_NAME")):
  musl names another thread through `/proc/self/task`, which is refused,
  and the runtime ignores a name it could not set.
- The probe passes through the reads of `/proc/self/mountinfo`,
  `/proc/self/cgroup` and `/sys/devices/system`, the `statfs` of
  `/sys/fs/cgroup` and the 256 MiB `PROT_NONE` reservation of the GC; what
  NONOS answers for each is not predicted here.

No booted run of `dotnet-hello` has been recorded. By the probe it is
expected to print `hello.expected` and exit 0, on one core and on more.

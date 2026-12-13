# nonos_dotnet: the .NET NativeAOT probe

A C# program compiled ahead by `ilc`, the NativeAOT compiler of .NET 10.0.16
for linux-musl-x64, and linked with the prebuilt runtime archives of that
release and `nonos-cc` into one static program of the NONOS C library. This
page is for someone building that program or answering the gaps it finds.
It is unit N1 of [the .NET route](../../docs/proposals/native-runtimes-dotnet.md):
a probe that does not count as native, as the runtime archives are built
for Linux and musl, not for NONOS.

## The sources

[`tools/nix/dotnet-sources.json`](../../tools/nix/dotnet-sources.json)
pins three packages of nuget.org and four Nix store paths:

- `runtime.linux-musl-x64.microsoft.dotnet.ilcompiler`: `tools/ilc`, a
  program of musl, and the JIT it compiles with. It holds no runtime
  archive.
- `microsoft.netcore.app.runtime.nativeaot.linux-musl-x64`: the runtime
  archives (`libRuntime.WorkstationGC.a`, `libbootstrapper.o`,
  `libSystem.Native.a` and the others the link reads),
  `System.Private.CoreLib.dll` and the class library `ilc` compiles.
- `microsoft.netcore.app.ref`: the reference assemblies the C# compiler
  reads.
- The store paths, of the nixpkgs of `flake.lock`: `dotnet-sdk_10` (10.0.401,
  for its C# compiler), and the musl loader, the C++ runtime of gcc and
  OpenSSL of `pkgsMusl` that `ilc` loads. `ilc` refuses to start without
  `libssl`.

[`tools/nonos_dotnet`](../../tools/nonos_dotnet/__init__.py) holds each
package to its size, its sha256 and the sha512 NuGet publishes before it is
unpacked ([`held.py`](../../tools/nonos_dotnet/held.py)), refuses a link or
a name that leaves the package
([`tree.py`](../../tools/nonos_dotnet/tree.py)), keeps an unpacked package
only while each of its files hashes to the sha256 recorded when it was
unpacked, holds each store path to the NAR hash of
its files ([`store.py`](../../tools/nonos_dotnet/store.py)), and holds the
unpacked packages to one release and one commit of the VMR
([`agree.py`](../../tools/nonos_dotnet/agree.py)): each nuspec, the version
`ilc` carries and `Microsoft.NETCore.App.versions.txt` of the pack.

## The build

[`build.sh`](build.sh) runs nothing of a package or a store path before
those checks. Then:

1. the C# compiler of the SDK compiles [`hello.cs`](hello.cs) to
   `hello.dll` against the reference assemblies;
2. `ilc`, run by the pinned musl loader, compiles `hello.dll` and the class
   library of the pack to `hello.o`, with the options of
   [`ilc.options`](ilc.options): invariant globalization, no event source,
   and a GC heap limit of 64 MiB within a region range of 256 MiB, so the GC
   reserves 256 MiB, not the tens of GiB it reserves by default;
3. `nonos-cc` links `hello.o` with eight parts of the pack into
   `dotnet-hello`, a static PIE; `tools/nonos-native-check` holds the parts
   as objects (no trap) and the program (every trapping function is the one
   of that name in the NONOS C library). Stripped it is about 1.4 MiB.

## The probe

[`test/hello.sh`](test/hello.sh) links the same parts with the stock musl
of the pinned tarball, runs the program on Linux and holds its output to
[`hello.expected`](hello.expected). [`test/probe.sh`](test/probe.sh) runs
the call probe of nonos_lua over it, with the two rules of
[`rules_library.h`](../nonos_lua/test/rules_library.h) that follow the C
library past its case table: a thread `clone` goes through, as the C
library starts that thread itself, and `mprotect` goes through only where
`__nonos_mprotect` serves it. The probe predicts exit code 255 and no
output, with three calls refused:

```
mprotect ENOSYS 1
get_mempolicy ENOSYS 1
membarrier ENOSYS 1
```

Each call, from the call site in the release objects (their line tables
name the source line of .NET 10.0.16) and the cases of the C library:

- `mprotect` stops the program. `InitGSCookie`
  (`src/coreclr/nativeaot/Runtime/startup.cpp:202`, called from `InitDLL`
  at line 167) asks `PalVirtualProtect(&__security_cookie, 8,
  PAGE_READWRITE)`, which is `mprotect` of the page of
  `__security_cookie` with `PROT_READ | PROT_WRITE`; it writes the cookie
  and asks `PROT_READ` again at line 219. In the Linux link the cookie is at
  `0x23c000`, in `.rodata`, in the first `PT_LOAD` of the program (read
  only), and the probe sees `mprotect(0x23c000, 4096, PROT_READ |
  PROT_WRITE)`. That page is the program image, which the kernel maps from
  the flags of its segment
  ([`pte_flags.rs:23`](../../src/elf/loader/core/load_segment/pte_flags.rs#L23 "pte_perms_from_phdr"));
  the C library keeps no range of it and NONOS has no call that changes
  the protection of a live page
  ([`map.c:118`](../nonos_musl/overlay/src/nonos/map.c#L118 "NONOS has no call that changes a live mapping")),
  so the call is `ENOSYS`, `RhInitialize` fails and the program exits 255
  before its first line. The answer is a kernel call, a trust-path design
  in [the proposal](../../docs/proposals/native-runtimes-dotnet.md); a
  runtime built in N2 can also keep the cookie in writable data.
- `membarrier` is `ENOSYS` for every command, `MEMBARRIER_CMD_QUERY` too,
  as on a Linux kernel built without it
  ([`sys.c:725`](../nonos_musl/overlay/src/nonos/sys.c#L725 "SYS_membarrier")):
  NONOS has no call that makes a barrier on the other cores that run a
  process. `CanFlushUsingMembarrier` (`src/coreclr/gc/unix/gcenv.unix.cpp:161`
  to 166) reads any failure of `QUERY` as no barrier call and maps a
  helper page instead, which `FlushProcessWriteBuffers` (lines 462 and
  469) turns read-write and then `PROT_NONE` with `mprotect` at each
  suspension of the threads, `GC.Collect` included. The first call asks the
  protection the page has and the C library answers 0, as Linux does
  ([`map.c:120`](../nonos_musl/overlay/src/nonos/map.c#L120 "old == prot")).
  The second changes a written page and is `ENOSYS`; the release build
  checks neither result, so the program goes on and the barrier is lost:
  no harm on one core, on more the GC can read stale writes of another
  thread. The same kernel call answers it.
- `get_mempolicy` is `ENOSYS`, as on a Linux kernel built without NUMA
  ([`memlock.c:65`](../nonos_musl/overlay/src/nonos/memlock.c#L65 "SYS_get_mempolicy")).
  `NUMASupportInitialize` (`src/coreclr/gc/unix/numasupport.cpp:60`) reads
  any failure as a machine without NUMA and goes on.
- `clone` is not refused. Both threads of the program are made by
  `pthread_create`: the finalizer by `PalStartBackgroundWork`
  (`src/coreclr/nativeaot/Runtime/unix/PalUnix.cpp:824`) and the signal
  thread by `CreateSignalHandlerThread`
  (`src/native/libs/System.Native/pal_signal.c:538`). The stock musl
  makes the call with `CLONE_VM`, `CLONE_FS`, `CLONE_FILES`,
  `CLONE_SIGHAND`, `CLONE_THREAD`, `CLONE_SYSVSEM`, `CLONE_SETTLS`,
  `CLONE_PARENT_SETTID`, `CLONE_CHILD_CLEARTID` and `CLONE_DETACHED`; the
  C library starts the same thread over MkThreadSpawn
  ([`clone.c:27`](../nonos_musl/overlay/src/thread/clone.c#L27 "CLONE_VM"))
  and never makes the call. No raw `clone` is made by the runtime.
- With a rule that lets the `mprotect` of the program image through (not
  committed), the probe run prints every line of `hello.expected` and exits
  0, with `mremap` and the `PROT_NONE` half of the barrier refused as well.
  `mremap` is refused ([`sys.c:647`](../nonos_musl/overlay/src/nonos/sys.c#L647 "SYS_mremap")),
  so `pthread_getattr_np` of musl gives the main thread a stack of one
  page, the bound the runtime takes for it; the hello program never
  reaches that bound.
- `prctl` answers `EINVAL` ([`sys.c:726`](../nonos_musl/overlay/src/nonos/sys.c#L726 "SYS_prctl")):
  the names of the finalizer and signal threads are not set, which the
  runtime ignores.
- The probe passes through the reads of `/proc/self/mountinfo`,
  `/proc/self/cgroup` and `/sys/devices/system`, the `statfs` of
  `/sys/fs/cgroup` and the 256 MiB `PROT_NONE` reservation of the GC; what
  NONOS answers for each is not predicted here.

No booted run of `dotnet-hello` has been recorded. By the probe it is
expected to exit 255 before its first line.

## Checks

- `python3 -m unittest discover -s tools/nonos_dotnet -t tools`: the rules
  of the pins, of `held.py`, `agree.py` and `store.py`, with
  `test_reverts.py` undoing each refusal and needing its test to fail.
- `python3 -m nonos_dotnet verify` (in `tools/`) fetches each package again
  and holds it, and evaluates each store attribute over the nixpkgs of
  `flake.lock`.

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
the call probe of nonos_lua over it. What the probe finds, and what reading
the cases of the C library adds, is the gap list of N4:

- The probe stops the program at its first thread, the finalizer: the case
  of `clone` refuses it ([`sys.c:730`](../nonos_musl/overlay/src/nonos/sys.c#L730 "SYS_clone")),
  as the C library starts a thread in
  [`clone.c:17`](../nonos_musl/overlay/src/thread/clone.c#L17 "__clone")
  and never makes the call. Exit code 255, no output. With a local rule
  that lets a `clone` with `CLONE_VM` through, the program prints
  `hello.expected` and exits 0.
- Before any output, `InitGSCookie` (`Runtime/startup.cpp:202` of the
  release) makes the page of `__security_cookie` in `.rodata` writable with
  `mprotect`. NONOS changes no live mapping but a `PROT_NONE` reservation
  ([`map.c:111`](../nonos_musl/overlay/src/nonos/map.c#L111 "__nonos_mprotect")),
  so the call fails with `ENOSYS`, `InitializeRuntime` fails and `main`
  returns -1: exit code 255, no output. The probe passes `mprotect`
  through; with a local rule that refuses it on the program image, it
  stops there.
- `membarrier` is refused ([`sys.c:725`](../nonos_musl/overlay/src/nonos/sys.c#L725 "SYS_membarrier")),
  so `FlushProcessWriteBuffers` of the GC (`gc/unix/gcenv.unix.cpp:469` of
  the release) toggles its helper page between read-write and `PROT_NONE`
  with `mprotect` at each suspension, `GC.Collect` included (lines 462 and
  469). That page is a live read-write mapping, so on NONOS both calls fail.
  The release build checks neither result (no branch follows either call in
  the disassembly), so the program goes on and the barrier is lost: no
  harm on one core, on more the GC can read stale writes of another
  thread. N4 needs a process-wide barrier, the kernel design the proposal
  names.
- `mremap` is refused ([`sys.c:647`](../nonos_musl/overlay/src/nonos/sys.c#L647 "SYS_mremap")),
  so `pthread_getattr_np` of musl gives the main thread a stack of one
  page, the bound the runtime takes for it. The hello program never reaches
  that bound.
- `get_mempolicy` has no case and answers `ENOSYS`; the probe run goes on
  past it to the last line.
- `prctl` answers `EINVAL` ([`sys.c:726`](../nonos_musl/overlay/src/nonos/sys.c#L726 "SYS_prctl")):
  the names of the finalizer and signal threads are not set, which the
  runtime ignores.
- The probe passes through the reads of `/proc/self/mountinfo`,
  `/proc/self/cgroup` and `/sys/devices/system`, the `statfs` of
  `/sys/fs/cgroup` and the 256 MiB `PROT_NONE` reservation of the GC; what
  NONOS answers for each is not predicted here.

No booted run of `dotnet-hello` has been recorded. With the first gap
alone it is expected to exit 255 before its first line.

## Checks

- `python3 -m unittest discover -s tools/nonos_dotnet -t tools`: the rules
  of the pins, of `held.py`, `agree.py` and `store.py`, with
  `test_reverts.py` undoing each refusal and needing its test to fail.
- `python3 -m nonos_dotnet verify` (in `tools/`) fetches each package again
  and holds it, and evaluates each store attribute over the nixpkgs of
  `flake.lock`.

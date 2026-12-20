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
   `dotnet-hello`, a static PIE; `tools/nonos-native-check` holds the parts as objects (no trap)
   and the program (every trapping function is the one of that name in the NONOS C library).
   Stripped it is about 1.4 MiB; `nonos-native-check pins` then adds the pin table of its traps (adr/0008).

## Parts

- [The probe](docs/probe.md)

## Checks

- `python3 -m unittest discover -s tools/nonos_dotnet -t tools`: the rules
  of the pins, of `held.py`, `agree.py` and `store.py`, with
  `test_reverts.py` undoing each refusal and needing its test to fail.
- `python3 -m nonos_dotnet verify` (in `tools/`) fetches each package again
  and holds it, and evaluates each store attribute over the nixpkgs of
  `flake.lock`.

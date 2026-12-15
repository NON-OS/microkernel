#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The .NET NativeAOT probe (README.md), unit N1 of the .NET route:
#   bash userland/nonos_dotnet/build.sh [OUT]   (default target/nonos_dotnet)
# 1. python3 -m nonos_dotnet fetch: the three packages of
#    tools/nix/dotnet-sources.json held to their sha256 and sha512, unpacked
#    to OUT/packages (a kept tree hashed again, file by file) and agreed to
#    one release and one commit; store: the SDK, the musl loader and the
#    C++ and TLS libraries ilc loads, each held to its NAR hash. Nothing of
#    a package or path runs before that.
# 2. hello.cs compiled to IL by the C# compiler of the SDK, against the
#    reference assemblies of the pinned release.
# 3. ilc of linux-musl-x64 compiles hello.dll and the class library of the
#    NativeAOT pack to one object (ilc.options), run by the musl loader.
# 4. nonos-cc links it with the prebuilt archives of the pack into
#    dotnet-hello, held to tools/nonos-native-check as a program and its
#    parts as objects, and to the 16 MiB the kernel loads.
# NONOS_MUSL names the built C library (default target/nonos_musl);
# NONOS_DOTNET_NUPKGS a directory holding the .nupkg files (else fetched).
# Output: OUT/hello (hello.o, dotnet-hello), OUT/bin/dotnet-hello, OUT/native.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
mkdir -p "${1:-$ROOT/target/nonos_dotnet}"
OUT="$(cd "${1:-$ROOT/target/nonos_dotnet}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl}" && pwd)"
fail() { echo "nonos_dotnet: $*" >&2; exit 1; }
PKG="$OUT/packages"
(cd "$ROOT/tools" && python3 -m nonos_dotnet fetch "$PKG" --work "$ROOT/target/dotnet-src" \
	${NONOS_DOTNET_NUPKGS:+--from "$NONOS_DOTNET_NUPKGS"}) || fail "the packages are not those of the pins"
STORE="$(cd "$ROOT/tools" && python3 -m nonos_dotnet store)" || fail "the store paths are not those of the pins"
at() { awk -v n="$1" '$1 == n {print $2}' <<< "$STORE"; }
SDK="$(at sdk)/share/dotnet" LOADER="$(at musl)/lib/ld-musl-x86_64.so.1"
LIBS="$(at gcc_lib)/lib:$(at openssl)/lib"
ILC="$PKG/runtime.linux-musl-x64.microsoft.dotnet.ilcompiler/tools"
AOT="$PKG/microsoft.netcore.app.runtime.nativeaot.linux-musl-x64/runtimes/linux-musl-x64"
REF="$PKG/microsoft.netcore.app.ref/ref/net10.0"
CSC=("$SDK"/sdk/*/Roslyn/bincore/csc.dll)
[ "${#CSC[@]}" = 1 ] && [ -f "${CSC[0]}" ] || fail "no one csc.dll in $SDK"
H="$OUT/hello"
rm -rf "$H"
mkdir -p "$H"
REFS=()
for f in "$REF"/*.dll; do REFS+=("-r:$f"); done
DOTNET_NOLOGO=1 DOTNET_CLI_TELEMETRY_OPTOUT=1 "$SDK/dotnet" exec "${CSC[0]}" -nologo -noconfig -nostdlib \
	-deterministic -optimize+ -target:exe -out:"$H/hello.dll" "${REFS[@]}" "$HERE/hello.cs" ||
	fail "hello.cs did not compile"
{
	echo "$H/hello.dll"
	echo "-o:$H/hello.o"
	for f in "$AOT"/native/*.dll "$AOT"/lib/net10.0/*.dll; do echo "-r:$f"; done
	grep -v '^#' "$HERE/ilc.options"
} > "$H/hello.ilc.rsp"
# ilc is a program of musl: the loader of the pinned musl runs it, and it
# finds its JIT interface beside itself or on the library path.
LD_LIBRARY_PATH="$ILC:$LIBS" "$LOADER" "$ILC/ilc" @"$H/hello.ilc.rsp" || fail "ilc did not compile hello.dll"
# The parts the NativeAOT targets of the SDK link for a static program with
# the workstation GC, no event pipe and no standalone GC.
PARTS=("$H/hello.o")
for f in libbootstrapper.o libRuntime.WorkstationGC.a libeventpipe-disabled.a libstandalonegc-disabled.a \
	libRuntime.VxsortEnabled.a libaotminipal.a libstdc++compat.a libSystem.Native.a; do
	PARTS+=("$AOT/native/$f")
done
printf '%s\n' "${PARTS[@]}" > "$H/parts"
# __modules is reached only through its start and stop symbols.
"$MUSL/nonos-cc" -o "$H/dotnet-hello" "${PARTS[@]}" -Wl,--gc-sections -Wl,-z,nostart-stop-gc ||
	fail "dotnet-hello did not link"
: > "$OUT/native"
bash "$ROOT/tools/nonos-native-check" objects x86_64 "${PARTS[@]}" >> "$OUT/native" ||
	fail "a part of dotnet-hello traps by itself"
bash "$ROOT/tools/nonos-native-check" program x86_64 "$H/dotnet-hello" "$MUSL" --pins "$H/dotnet-hello.pins" >> "$OUT/native" ||
	fail "dotnet-hello is refused: it is not a program of the NONOS C library alone"
mkdir -p "$OUT/bin"
llvm-strip -o "$OUT/bin/dotnet-hello" "$H/dotnet-hello"
bash "$ROOT/tools/nonos-native-check" pins x86_64 "$OUT/bin/dotnet-hello" "$H/dotnet-hello.pins" >> "$OUT/native"
[ "$(wc -c < "$OUT/bin/dotnet-hello")" -le $((16 << 20)) ] || fail "dotnet-hello is over the 16 MiB the kernel loads"
cat "$OUT/native"
echo "nonos_dotnet: .NET $(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["release"]["version"])' \
	"$ROOT/tools/nix/dotnet-sources.json"), dotnet-hello $(wc -c < "$OUT/bin/dotnet-hello") bytes"

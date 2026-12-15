# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The Dart runtime for x86_64-nonos-user, sourced by build.sh with SRC (the
# sdk tree of tree.sh or of the Nix build, written to), OUT, MUSL and
# LIBCXX set. The gn files of the release are used as they are: the
# prebuilt clang that DEPS names is replaced, at the path the gn files read
# (//buildtools/linux-x64/clang), by nonos-cc and nonos-c++ of the tree and
# the LLVM tools of PATH, and build/config/gclient_args.gni, which gclient
# would write, is written here. Two targets: dartaotruntime (the runtime the
# release calls dart_precompiled_runtime in its older builds) and
# dart_engine_aot_static, the same VM as one archive for a program to link,
# with the engine API of runtime/engine.
TC="$SRC/buildtools/linux-x64/clang"
mkdir -p "$TC/bin" "$TC/.versions" "$SRC/buildtools/sysroot/linux/.versions"
# The gn files add --target=x86_64-linux-gnu and -Werror; the triple of
# NONOS comes after them, the kernel header BoringSSL reads (include/) after
# the C library, and -Wsign-compare stays a warning: the CMSG_NXTHDR macro
# of musl compares a signed with an unsigned length, which the release,
# built on glibc, never meets.
for t in clang:nonos-cc:"$MUSL" clang++:nonos-c++:"$LIBCXX"; do
	IFS=: read -r name driver dir <<< "$t"
	rm -f "$TC/bin/$name"
	printf '#!%s\nexec "%s/%s" "$@" --target=x86_64-unknown-linux-musl -idirafter "%s" -Wno-error=sign-compare\n' \
		"$(command -v bash)" "$dir" "$driver" "$HERE/include" > "$TC/bin/$name"
	chmod +x "$TC/bin/$name"
done
for t in llvm-ar llvm-nm llvm-readelf llvm-objcopy llvm-strip; do
	ln -sfn "$(command -v "$t")" "$TC/bin/$t"
done
# Read by build/config/compiler/BUILD.gn into the TOOLCHAIN_VERSION and
# SYSROOT_VERSION defines, which name the toolchain and change nothing else.
echo "{\"instance_id\": \"nonos-clang-$(clang -dumpversion)\"}" > "$TC/.versions/clang.cipd_version"
echo '{"instance_id": "nonos-musl"}' > "$SRC/buildtools/sysroot/linux/.versions/sysroot.cipd_version"
# tools/make_version.py reads the time of the commit from git. A tree of a
# Nix fetch has no .git: it is given one empty commit of the time the pinned
# SDK prints for its own build (gen_snapshot --version, which build.sh holds
# to the commit of the pin by the revision file of the SDK).
if [ ! -e "$SRC/.git" ]; then
	WHEN="$(sed -n 's/^Dart SDK version: [^(]*([a-z]*) (\([^)]*\)).*/\1/p' "$OUT/gen_snapshot.version")"
	[ -n "$WHEN" ] || fail "gen_snapshot prints no time"
	git -C "$SRC" init -q
	GIT_COMMITTER_DATE="$WHEN" GIT_AUTHOR_DATE="$WHEN" git -C "$SRC" -c user.name=nonos -c user.email=nonos \
		commit -q --allow-empty -m "$VERSION"
fi
# The one variable of gclient_gn_args in DEPS, at the value DEPS gives it.
echo 'build_devtools_from_source = false' > "$SRC/build/config/gclient_args.gni"
GN_OUT="$OUT/gn"
mkdir -p "$GN_OUT"
grep -v '^#' "$HERE/args.gn" > "$GN_OUT/args.gn"
# The root target keeps gn from loading what //BUILD.gn names beyond the
# runtime (the samples, the SDK, the tests), which the tree leaves out.
(cd "$SRC" && "${NONOS_GN:-gn}" gen "$GN_OUT" --root-target=//runtime/engine:dart_engine_aot_static) > "$OUT/gn.log" ||
	fail "gn gen failed ($OUT/gn.log)"
ninja -C "$GN_OUT" ${JOBS:+-j"$JOBS"} dartaotruntime dart_engine_aot_static > "$OUT/ninja.log" 2>&1 ||
	{ tail -30 "$OUT/ninja.log" >&2; fail "the runtime did not build ($OUT/ninja.log)"; }
DART_ENGINE="$GN_OUT/obj/runtime/engine/libdart_engine_aot_static.a"
bash "$ROOT/tools/nonos-native-check" program x86_64 "$GN_OUT/dartaotruntime" "$MUSL" --pins "$OUT/dartaotruntime.pins" > "$OUT/native" ||
	fail "dartaotruntime is refused: it is not a program of the NONOS C library alone"
# The archive is held through the programs that link it (build.sh), not
# as objects: the assembly of BoringSSL keeps constant tables in .text
# (const5_inv of crypto/hrss/asm/poly_rq_mul.S), which a disassembly reads
# as int $0xcc. A linked program keeps only the code it reaches.

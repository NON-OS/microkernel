#!/usr/bin/env bash
# The Erlang/OTP of the build machine, the same pinned release over the
# stock musl the NONOS C library is made from:
#   userland/nonos_erlang/host.sh HOST
# Built once into HOST/build (prepare.sh: forker.patch and the
# applications of apps.txt), configure run there on the build machine with
# the arguments of configure.args; every program is a static program on
# that musl (userland/nonos_lua/test/host-musl.sh makes the compiler,
# HOST/musl). Its erlc and erl compile the beam files both builds carry and
# the test suites, list the cases (suite/erlang_test_list.erl, then
# tools/nonos_erlang/select.py) and run erlang-test for the Linux reference
# (suite/host.sh). build.sh takes its preloaded and generated files for
# nothing: the cross build makes its own. Prints HOST/build.
set -euo pipefail

# What autoconf tried last before it stopped: the newest config.log under DIR,
# up to the dump of its variables, which closes it and says nothing of why.
config_log() { # DIR
	local f
	f="$(find "$1" -maxdepth 3 -name config.log -printf '%T@ %p\n' 2>/dev/null | sort -n | tail -n 1 | cut -d' ' -f2-)"
	[ -n "$f" ] || return 0
	echo "--- $f" >&2
	sed -n '/^## Cache variables/q;p' "$f" | tail -n 40 >&2
}
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
mkdir -p "$1"
HOST="$(cd "$1" && pwd)"
JOBS="${JOBS:-2}"
CACHE="${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"
PRISTINE="$(cd "$ROOT/tools" && python3 -m nonos_erlang "$ROOT/target/erlang" --cache "$CACHE")"
HCC="$(bash "$ROOT/userland/nonos_lua/test/host-musl.sh" "$HOST/musl")"
B="$HOST/build"
# The build is whole once its stamp names this release, these scripts and
# these arguments; anything else is built again from the start.
STAMP="$(cat "$PRISTINE/.nonos-unpacked" "$HERE/host.sh" "$HERE/prepare.sh" "$HERE/forker.patch" \
	"$HERE/configure.args" "$HERE/apps.txt" | sha256sum)"
if [ "$(cat "$B/.nonos-built" 2>/dev/null)" != "$STAMP" ]; then
	source "$HERE/host_rt.sh"
	RT="$(host_rt "$HOST")"
	[ -f "$RT" ] || { echo "nonos_erlang: no compiler-rt builtins at $RT: set NONOS_RT" >&2; exit 1; }
	bash "$HERE/prepare.sh" "$PRISTINE" "$B"
	mapfile -t args < <(grep -v '^#' "$HERE/configure.args")
	# -lm, -lpthread and -ldl are the empty archives of that musl, never
	# the libraries of the build machine. CC_FOR_BUILD names that musl too,
	# so configure reads the machine as *-linux-musl, where build.sh finds
	# yielding_c_fun, whatever compiler the calling shell exports.
	(cd "$B" && ERL_TOP="$B" ./configure CC="$HCC" CC_FOR_BUILD="$HCC" CXX=false LD="$HCC" AR=llvm-ar RANLIB=llvm-ranlib \
		LDFLAGS="-L$HOST/musl/sysroot/lib" LIBS="$RT" \
		"${args[@]}") > "$HOST/configure.log" 2>&1 || { tail -n 30 "$HOST/configure.log" >&2; config_log "$B"; exit 1; }
	ERL_TOP="$B" make -C "$B" -j"$JOBS" > "$HOST/make.log" 2>&1 || { tail -n 30 "$HOST/make.log" >&2; exit 1; }
	echo "$STAMP" > "$B/.nonos-built"
fi
echo "$B"

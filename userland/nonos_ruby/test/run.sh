#!/usr/bin/env bash
# The NONOS ruby, checked on the build machine:
#   userland/nonos_ruby/test/run.sh [nonos_ruby-out [arch]]
# arch is x86_64 (the default, target/nonos_ruby) or aarch64
# (target/nonos_ruby-aarch64). On x86_64, the build machine, smoke.rb run by
# the ruby of the build machine (the same release) prints smoke.expected,
# and again run by the objects of the NONOS ruby over the probe C library,
# which answers only the calls the NONOS C library has a case for
# (probe.sh); the calls left unanswered and the ones refused must be the
# recorded ones (unanswered.expected, refused.expected); calls.rb, one line
# for each call of the system Ruby can ask for, prints calls.expected over
# the probe, with its own two lists (calls-*.expected). Nothing here runs
# an aarch64 program, so for aarch64 those are not run. For either machine
# what config.site configures out is not in the built config.h, ruby and
# miniruby are static PIEs with only relative relocations whose every trap
# into the kernel is in a section the linker took from the NONOS C library
# or its start files, and trap.c, which traps by itself, is refused by
# nonos-ruby-cc. Running the NONOS programs needs a booted image (README.md).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" REL=R_X86_64_ TRAP=syscall DIS=objdump NM=nm MACHINE=X86-64 ;;
	aarch64) SUFFIX="-aarch64" REL=R_AARCH64_ TRAP=svc DIS=llvm-objdump NM=llvm-nm MACHINE=AArch64 ;;
	*) echo "nonos_ruby test: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_ruby$SUFFIX}" && pwd)"
export NONOS_MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_ruby test: $*" >&2; exit 1; }
grep -q -- "--host=$ARCH-unknown-linux-musl" "$OUT/build/config.log" || fail "$OUT is built for another machine"

host="host and probe not run: nothing here runs an $ARCH program"
if [ "$ARCH" = x86_64 ]; then
	HOSTRUBY="${HOST_RUBY:-$ROOT/target/ruby/host/inst/bin/ruby}"
	"$HOSTRUBY" "$HERE/smoke.rb" > "$WORK/host.out" || fail "smoke.rb failed on the host"
	diff -u "$HERE/smoke.expected" "$WORK/host.out" || fail "host output differs"
	# The NONOS objects over the probe C library, the library read from the
	# installed tree (the program looks under /usr, where this host has none).
	LIB="$OUT/install/usr/lib/ruby/$("$HOSTRUBY" -e 'print RbConfig::CONFIG["ruby_version"]')"
	bash "$HERE/probe.sh" "$OUT" "$WORK" ruby --disable-gems -I "$LIB" -I "$LIB/x86_64-linux-musl" \
		"$HERE/smoke.rb" > "$WORK/probe.out" || { cat "$WORK/stderr" >&2; fail "probe failed"; }
	diff -u "$HERE/smoke.expected" "$WORK/probe.out" || fail "probe output differs"
	diff -u "$HERE/unanswered.expected" "$WORK/unanswered" || fail "the unanswered calls are not the recorded ones"
	diff -u "$HERE/refused.expected" "$WORK/refused" || fail "the refused calls are not the recorded ones"
	checks="$(grep -c '^PASS' "$WORK/probe.out")"
	# No fork is claimed: the method is there and says it is not implemented.
	bash "$HERE/probe.sh" "$OUT" "$WORK" ruby --disable-gems -e 'p Process.respond_to?(:fork)' > "$WORK/fork.out"
	[ "$(cat "$WORK/fork.out")" = false ] || fail "Process.fork is claimed"
	bash "$HERE/probe.sh" "$OUT" "$WORK" miniruby -e 'puts 6 * 7' > "$WORK/mini.out" || fail "miniruby probe failed"
	[ "$(cat "$WORK/mini.out")" = 42 ] || fail "miniruby printed $(cat "$WORK/mini.out")"
	# What each call CRuby can be asked for comes to over the probe.
	bash "$HERE/probe.sh" "$OUT" "$WORK" ruby --disable-gems -I "$LIB" -I "$LIB/x86_64-linux-musl" \
		"$HERE/calls.rb" > "$WORK/calls.out" || { cat "$WORK/stderr" >&2; fail "calls.rb failed over the probe"; }
	diff -u "$HERE/calls.expected" "$WORK/calls.out" || fail "calls.rb output differs"
	diff -u "$HERE/calls-unanswered.expected" "$WORK/unanswered" || fail "calls.rb: the unanswered calls are not the recorded ones"
	diff -u "$HERE/calls-refused.expected" "$WORK/refused" || fail "calls.rb: the refused calls are not the recorded ones"
	list() { [ -s "$1" ] && paste -sd' ' "$1" || echo none; }
	host="host $checks/$checks; probe $checks/$checks, unanswered: $(list "$HERE/unanswered.expected"), refused: $(list "$HERE/refused.expected")"
	host="$host; calls.rb $(wc -l < "$HERE/calls.expected") lines as recorded, unanswered: $(list "$HERE/calls-unanswered.expected"), refused: $(list "$HERE/calls-refused.expected")"
fi

# What config.site configures out is not in the built config.h.
CONFIG="$(echo "$OUT"/build/.ext/include/*/ruby/config.h)"
[ -f "$CONFIG" ] || fail "no config.h under $OUT/build/.ext/include"
for m in HAVE_SYS_EPOLL_H HAVE_FORK HAVE_WORKING_FORK HAVE_VFORK HAVE_DAEMON HAVE_DLOPEN HAVE_EVENTFD; do
	! grep -q "^#define $m " "$CONFIG" || fail "$m is in config.h: config.site was not applied"
done

# Each trap of a program lies in a section the linker took from a file of
# the C library: the map nonos-ruby-cc had the linker write names the file
# of every section, and a trap belongs to the last section that starts at
# or before it.
LIBC="$(cd "$NONOS_MUSL" && pwd)/sysroot/lib/"
traps=""
for prog in ruby miniruby; do
	bin="$OUT/build/$prog"
	readelf -h "$bin" | grep -q 'DYN (Position-Independent' || fail "$prog is not a PIE"
	readelf -h "$bin" | grep -q "Machine:.*$MACHINE" || fail "$prog is built for another machine"
	! readelf -l "$bin" | grep -q INTERP || fail "$prog names a dynamic loader"
	others="$(readelf -rW "$bin" | awk -v rel="$REL" 'index($3, rel) == 1 && $3 != rel "RELATIVE"' | head -n 5)"
	[ -z "$others" ] || fail "$prog has relocations other than relative: $others"
	[ "$bin.map" -nt "$bin.link" ] || fail "no linker map of this link beside $prog"
	"$DIS" -d "$bin" | awk -v trap="$TRAP" '/>:$/ {f = $2} $0 ~ "\t" trap {sub(/:$/, "", $1); print $1, "trap", f}' > "$WORK/trapping"
	[ -s "$WORK/trapping" ] || fail "$prog has no trap at all: the C library is not linked"
	{ awk '$5 ~ /:\(/ {print $1, $5}' "$bin.map"; cat "$WORK/trapping"; } |
		awk '{k = sprintf("%16s", $1); gsub(/ /, "0", k); print k, $2, $3}' | sort -s -k1,1 |
		awk '$2 == "trap" {print from, $3; next} {from = $2}' > "$WORK/owners"
	outside="$(awk -v libc="$LIBC" 'index($1, libc) != 1' "$WORK/owners" | head -n 5)"
	[ -z "$outside" ] || fail "$prog traps outside the NONOS C library: $outside"
	cmp -s <(llvm-strip -o - "$bin") "$OUT/bin/$prog" || fail "$OUT/bin/$prog is not the built $prog"
	traps="$traps $prog $(awk '{print $3}' "$WORK/trapping" | sort -u | wc -l)"
done

# A program that traps by itself is refused, however the trap comes to the
# link: as an object, as a source, in an archive a -l name stands for or in
# one a -Wl, option names. A line the check cannot read is refused too.
refused() { # HOW ARGUMENTS...
	local how="$1"; shift
	if "$OUT/nonos-ruby-cc" "$@" -o "$WORK/trap" 2> "$WORK/trap.log"; then fail "trap.c was linked $how"; fi
	grep -q "traps into the kernel itself" "$WORK/trap.log" || { cat "$WORK/trap.log" >&2; fail "trap.c $how was refused for another reason"; }
	[ ! -e "$WORK/trap" ] || fail "trap.c $how left a program"
}
"$OUT/nonos-ruby-cc" -c "$HERE/trap.c" -o "$WORK/trap.o"
llvm-ar rc "$WORK/libtrapx.a" "$WORK/trap.o"
refused "as an object" "$WORK/trap.o"
refused "as a source" "$HERE/trap.c"
refused "through -l" -L"$WORK" -ltrapx
refused "inside -Wl," -Wl,--whole-archive,"$WORK/libtrapx.a"
if "$OUT/nonos-ruby-cc" -x c "$HERE/trap.c" -o "$WORK/trap" 2> "$WORK/trap.log"; then fail "a link line with -x was taken"; fi
grep -q "is not checked for traps" "$WORK/trap.log" || fail "a link line with -x was refused for another reason"
echo "nonos_ruby test $ARCH: $host; ruby and miniruby NONOS static PIEs, functions that trap:$traps, each in a section of the C library; trap.c refused as an object, as a source, through -l and inside -Wl,"

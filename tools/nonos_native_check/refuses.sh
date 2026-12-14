# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# `refuses ARCH NONOS_MUSL`, sourced by tools/nonos-native-check with its
# arguments: traps.c, built by the driver of NONOS_MUSL, refused as an
# object and as a program, each of its functions by name; then the cases of
# --dev (refuses_dev.sh).
musl="$1"
cc="$musl/nonos-cc"; [ -x "$cc" ] || cc="$musl/nonos-c++"
[ -x "$cc" ] || fail "no nonos-cc or nonos-c++ in $musl"
names="own_trap getpid do_open"
[ "$arch" != x86_64 ] || names+=" own_gate own_enter"
"$cc" -O2 -Wno-unused-command-line-argument -x c -c "$PARTS/traps.c" -o "$work/traps.o"
"$cc" "$work/traps.o" -o "$work/traps.elf"
# refused WHAT ARGS... PATTERN...: the check run on ARGS (one word) fails,
# and its refusal matches each PATTERN.
refused() {
	local what="$1" taken="$2"; shift 2
	# shellcheck disable=SC2086
	if NONOS_NATIVE_PROVED=1 bash "$0" $taken > /dev/null 2> "$work/refusal"; then fail "taken: $what ($taken)"; fi
	for pattern in "$@"; do
		grep -Eq "$pattern" "$work/refusal" || { cat "$work/refusal" >&2; fail "$what: no refusal for $pattern ($taken)"; }
	done
}
each() { for name in $names; do echo "traps into the kernel itself.* $name( |\$)"; done; }
mapfile -t every < <(each)
refused "traps.c as an object" "objects $arch $work/traps.o" "${every[@]}"
refused "traps.c as a program" "program $arch $work/traps.elf $musl" "${every[@]}"
source "$PARTS/refuses_dev.sh"
echo "nonos-native-check: $(echo $names | wc -w) functions that trap by themselves are each refused for $arch," \
	"as an object and as a program, and with --dev; $dev_cases shapes of the probe refused"

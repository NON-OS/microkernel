# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# host_rt DIR, sourced by host.sh with ROOT set: prints the compiler-rt
# builtins archive the Erlang of the build machine links, for its 128-bit
# division and half floats. NONOS_RT names it; else the one of the clang
# here. The development shell carries no archive for the build machine,
# only the source of the pinned LLVM (NONOS_COMPILER_RT_BUILTINS), so the
# aarch64 make lane, which builds this Erlang to cross build its own, found
# none: the archive is then made from that source into DIR/rt, once, by the
# rule Nix makes it with (tools/nonos_builtins/build.sh).
host_rt() {
	if [ -n "${NONOS_RT:-}" ]; then
		echo "$NONOS_RT"
		return
	fi
	local rt
	rt="$(clang --rtlib=compiler-rt -print-libgcc-file-name)"
	if [ ! -f "$rt" ] && [ -d "${NONOS_COMPILER_RT_BUILTINS:-}" ]; then
		rt="$1/rt/libclang_rt.builtins.a"
		[ -f "$rt" ] || (mkdir -p "$1/rt" && cd "$1/rt" &&
			bash "$ROOT/tools/nonos_builtins/build.sh" "$NONOS_COMPILER_RT_BUILTINS" "$(uname -m)" "$rt") >&2
	fi
	echo "$rt"
}

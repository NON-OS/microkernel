# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Sourced by build.sh and suite/host.sh: the flang of the build is
# $NONOS_FLANG alone, never one found on PATH, and its version must be the
# version of the flang-rt source $NONOS_FLANG_RT_SRC, so that compiler,
# module files and runtime are one release. Sets FLANG_VERSION.
[ -n "${NONOS_FLANG:-}" ] && [ -x "$NONOS_FLANG" ] ||
	{ echo "nonos_r: NONOS_FLANG must name the flang of the development shell" >&2; exit 1; }
[ -n "${NONOS_FLANG_RT_SRC:-}" ] && [ -d "$NONOS_FLANG_RT_SRC/flang-rt" ] ||
	{ echo "nonos_r: NONOS_FLANG_RT_SRC must name the flang-rt source of the shell" >&2; exit 1; }
FLANG_VERSION="$("$NONOS_FLANG" --version | sed -n '1s/^flang version \([0-9.]*\).*/\1/p')"
rt_version="$(sed -n 's/^ *set(LLVM_VERSION_\(MAJOR\|MINOR\|PATCH\) \([0-9]*\)).*/\2/p' \
	"$NONOS_FLANG_RT_SRC/cmake/Modules/LLVMVersion.cmake" | paste -sd.)"
[ -n "$FLANG_VERSION" ] && [ "$FLANG_VERSION" = "$rt_version" ] ||
	{ echo "nonos_r: flang ${FLANG_VERSION:-of no version} and the flang-rt source $rt_version differ" >&2; exit 1; }
[ "${FLANG_VERSION%%.*}" = 21 ] ||
	{ echo "nonos_r: flang $FLANG_VERSION is not of LLVM 21" >&2; exit 1; }
echo "nonos_r: $("$NONOS_FLANG" --version | head -n 1), flang-rt source $rt_version" >&2

#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Use the same pinned toolchain and C sysroot for both builds.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
WORK="$1"
ARCH="${2:-x86_64}"
bash "$HERE/../build.sh" "$WORK/first" "$ARCH"
bash "$HERE/../build.sh" "$WORK/second" "$ARCH"
for library in libc++.a libc++abi.a libc++experimental.a libunwind.a; do
	cmp "$WORK/first/sysroot/lib/$library" "$WORK/second/sysroot/lib/$library"
done

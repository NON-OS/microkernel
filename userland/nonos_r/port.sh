#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The port of how R starts a program (proc.c) into an R tree:
#   bash userland/nonos_r/port.sh TREE
# TREE is a copy of the R-4.6.2 tree made before its configure, the R for
# NONOS (build.sh) or the host R of the Linux reference (suite/host.sh):
# proc-main.patch, proc-unix.patch and proc-pipe.patch applied once (a
# patch that does not apply stops), then proc.c and popen.c copied to
# src/unix as nonos_proc.c and nonos_popen.c, each time, so a changed port
# file is made again.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
[ "$#" -eq 1 ] && [ -d "$1/src/unix" ] || { echo "usage: port.sh R-TREE" >&2; exit 2; }
T="$(cd "$1" && pwd)"
if [ ! -f "$T/.nonos-port" ]; then
	for p in main unix pipe; do
		patch -p1 --forward --batch --no-backup-if-mismatch -s -d "$T" < "$HERE/proc-$p.patch" ||
			{ echo "nonos_r port: proc-$p.patch does not apply to $T" >&2; exit 1; }
	done
	touch "$T/.nonos-port"
fi
cmp -s "$HERE/proc.c" "$T/src/unix/nonos_proc.c" || cp "$HERE/proc.c" "$T/src/unix/nonos_proc.c"
cmp -s "$HERE/popen.c" "$T/src/unix/nonos_popen.c" || cp "$HERE/popen.c" "$T/src/unix/nonos_popen.c"

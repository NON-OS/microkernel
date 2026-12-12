#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The default options of the image (vm.options), on this Linux host with the
# pinned boot JDK, whose VM is the server VM of the same release line:
#   userland/nonos_java/test/options.sh WORK
# jlink links java.base with the options as image.sh hands them over
# (--add-options), and the VM of that image must report each boolean option
# of vm.options at its value with the origin {jimage}: read from the image,
# not from a command line. A prediction for the Zero VM, which reads the
# same resource (ClassLoader::lookup_vm_options), not a run on NONOS.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
[ $# -eq 1 ] || { echo "usage: options.sh WORK" >&2; exit 2; }
mkdir -p "$1"
WORK="$(cd "$1" && pwd)"
CACHE="${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"
BOOT="$(cd "$ROOT/tools" && python3 -m nonos_java bootjdk "$WORK/boot" --cache "$CACHE")"
# As image.sh reads them.
OPTIONS="$(sed -e '/^#/d' -e '/^$/d' "$HERE/../vm.options" | tr '\n' ' ')"
unset JAVA_TOOL_OPTIONS _JAVA_OPTIONS JDK_JAVA_OPTIONS
rm -rf "$WORK/img"
"$BOOT/bin/jlink" --add-modules java.base --add-options="${OPTIONS% }" --output "$WORK/img" \
	--no-header-files --no-man-pages
"$WORK/img/bin/java" -XX:+PrintFlagsFinal -version > "$WORK/flags.txt" 2>&1
n=0
for opt in $OPTIONS; do
	case "$opt" in
	-XX:+*) name="${opt#-XX:+}" value=true ;;
	-XX:-*) name="${opt#-XX:-}" value=false ;;
	*) echo "options.sh: $opt is not a boolean -XX option" >&2; exit 1 ;;
	esac
	awk -v n="$name" -v v="$value" '$2 == n && $4 == v && /\{jimage\}/ {f = 1} END {exit !f}' "$WORK/flags.txt" ||
		{ grep -w "$name" "$WORK/flags.txt" >&2; echo "options.sh: $opt is not taken from the image" >&2; exit 1; }
	n=$((n + 1))
done
echo "options: $n of $n options of vm.options read from the image ({jimage})"

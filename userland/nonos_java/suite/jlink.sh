#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The runtime image java-test carries, linked by the jlink of a JDK of the
# build machine from a module path:
#   bash userland/nonos_java/suite/jlink.sh JDK MODULE_PATH OUT
# MODULE_PATH is OUT/jmods of userland/nonos_java/build.sh (image.sh made
# them) for NONOS, or the jmods of the boot JDK for the Linux reference.
# MODULES are the ones the cases need: jdeps of the jtreg classes names
# java.base and java.logging; Hello and kotlin-test need java.base alone.
# The classes are compressed (zip-6), since the image goes into the store,
# where every loaded entry counts toward 96 MiB, and the VM reads
# lib/modules whole into memory on NONOS (patch 0006); their debug
# attributes are kept, so a failure names its lines. The options of
# ../vm.options are given as image.sh gives them.
set -euo pipefail
[ $# -eq 3 ] || { echo "usage: jlink.sh JDK MODULE_PATH OUT" >&2; exit 2; }
HERE="$(cd "$(dirname "$0")" && pwd)"
JDK="$1" MODS="$2" OUT="$3"
MODULES=java.base,java.logging
OPTIONS="$(sed -e '/^#/d' -e '/^$/d' "$HERE/../vm.options" | tr '\n' ' ')"
unset JAVA_TOOL_OPTIONS _JAVA_OPTIONS JDK_JAVA_OPTIONS
[ -f "$MODS/java.base.jmod" ] || { echo "jlink.sh: no java.base.jmod in $MODS" >&2; exit 1; }
rm -rf "$OUT"
"$JDK/bin/jlink" --module-path "$MODS" --add-modules "$MODULES" --output "$OUT" --compress=zip-6 \
	--add-options="${OPTIONS% }" --no-header-files --no-man-pages ||
	{ echo "jlink.sh: jlink refused $MODS" >&2; exit 1; }
[ -f "$OUT/lib/modules" ] || { echo "jlink.sh: jlink made no lib/modules" >&2; exit 1; }
echo "jlink.sh: $OUT, $MODULES, lib/modules $(wc -c < "$OUT/lib/modules") bytes"

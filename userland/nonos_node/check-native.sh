#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# node built for NONOS by build-node.sh, checked on the build machine
# without running it (tools/nonos-native-check):
#   userland/nonos_node/check-native.sh [build-out [arch]]
# 1. objects: no object of the build traps into the kernel by itself:
#    every static library of the target under src/out/Release/obj.target,
#    node and V8 among them, and the libuv.a of build-libuv.sh (NONOS_UV).
#    A call reaches the kernel only through the NONOS C library.
# 2. program: OUT/node is a static PIE with no loader and relative
#    relocations alone, and every function in it that traps is, instruction
#    for instruction, the function of that name in the NONOS C library.
# 3. jitless: the configure of the tree (src/config.gypi) built V8 with
#    v8_jitless and without Sparkplug, Maglev, Turbofan and WebAssembly, and
#    the program holds none of the parts that would make code or catch a
#    fault: no Turbofan pipeline (PipelineImpl), no Sparkplug or Maglev
#    compiler, no WebAssembly trap handler of V8 (trap_handler) or of node
#    (TrapWebAssemblyOrContinue).
# Running it needs a booted image (README.md).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_node check: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_node-build$SUFFIX}" && pwd)"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
UV="${NONOS_UV:-$ROOT/target/nonos_node$SUFFIX}"
CHECK="$ROOT/tools/nonos-native-check"
NM="${NONOS_NM:-llvm-nm}"
fail() { echo "nonos_node check: $*" >&2; exit 1; }
NODE="$OUT/node"
TARGET="$OUT/src/out/Release/obj.target"
CONFIG="$OUT/src/config.gypi"
[ -f "$NODE" ] || fail "no $NODE: run build-node.sh first"
[ -f "$CONFIG" ] || fail "no $CONFIG: the tree was not configured by build-node.sh"
[ -f "$UV/libuv.a" ] || fail "no $UV/libuv.a: run build-libuv.sh first"

mapfile -t archives < <(find "$TARGET" -type f -name '*.a' | sort)
[ "${#archives[@]}" -gt 0 ] || fail "no static library under $TARGET"
objects="$(bash "$CHECK" objects "$ARCH" "${archives[@]}" "$UV/libuv.a")" || fail "an object traps by itself"
program="$(bash "$CHECK" program "$ARCH" "$NODE" "$MUSL")" || fail "node is not native"

python3 -I - "$CONFIG" <<'EOF' || fail "V8 was not configured jitless"
import ast
import sys

with open(sys.argv[1]) as f:
    text = "".join(line for line in f if not line.lstrip().startswith("#"))
got = ast.literal_eval(text)["variables"]
want = {"v8_jitless": 1, "v8_enable_sparkplug": 0, "v8_enable_maglev": 0, "v8_enable_turbofan": 0,
        "v8_enable_webassembly": 0}
wrong = [f"{k}={got.get(k)}" for k, v in want.items() if got.get(k) != v]
if wrong:
    sys.exit(f"nonos_node check: {sys.argv[1]}: " + ", ".join(wrong))
EOF
"$NM" "$NODE" > "$OUT/node-symbols.txt" || fail "cannot read the symbols of $NODE"
found="$(grep -oE 'PipelineImpl|BaselineCompiler|MaglevCompiler|trap_handler|TrapWebAssemblyOrContinue' \
	"$OUT/node-symbols.txt" | sort -u | tr '\n' ' ')" || true
[ -z "$found" ] || fail "$NODE holds what jitless V8 leaves out: $found"
echo "nonos_node check $ARCH: ${#archives[@]} archives and libuv.a, no trap;" \
	"$(sed 's/^[^:]*: [^:]*: //' <<< "$program"); V8 jitless, no compiler or trap handler in node"
echo "$objects" > "$OUT/check-objects.log"

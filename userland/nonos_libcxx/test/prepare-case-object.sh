#!/usr/bin/env bash
# Isolate symbols and the supported initializer array of one testcase.
set -euo pipefail

id="$1"
o="$2"
reader="${READELF:-$(command -v llvm-readelf || command -v readelf || true)}"
if [ -z "$reader" ] || ! "$reader" -SW "$o.tmp" > "$o.sections"; then
	printf 'cannot read testcase ELF sections in %s\n' "$id" >&2
	exit 2
fi
if unsupported="$(awk '
	/[[:space:]]\.(init_array\.|preinit_array([.[:space:]])|fini_array([.[:space:]])|ctors([.[:space:]])|dtors([.[:space:]]))/ {
		print; found = 1
	}
	END { exit !found }' "$o.sections")"; then
	printf 'unsupported testcase initializer or finalizer in %s:\n%s\n' "$id" "$unsupported" >&2
	exit 2
fi
rm -f "$o.sections"

# Keep the allocation replacements and the shared memory counter weak.
"${NM:-nm}" --defined-only -g "$o.tmp" | awk -v id="$id" '
	$3 == "main" { print "main " id "_main"; next }
	$3 ~ /^_Z(nw|na|dl|da)/ || $3 ~ /MemCounter/ { print $3 > "/dev/stderr"; next }
	{ print $3 " " id "__" $3 }' > "$o.map" 2> "$o.weak"
weak=()
[ ! -s "$o.weak" ] || weak=(--weaken-symbols="$o.weak")
"${OBJCOPY:-objcopy}" --rename-section ".init_array=${id}_init,alloc,load,data,contents" \
	--redefine-syms="$o.map" "${weak[@]}" "$o.tmp" "$o"
rm -f "$o.map" "$o.weak"

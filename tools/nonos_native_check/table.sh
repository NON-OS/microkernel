# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# pin_table FILE OUT, sourced by tools/nonos-native-check once `program`
# holds FILE: writes the pin table of adr/0008. Each held trap (traps.awk)
# must be reached from its label (decode.sh) and be a call in the bytes
# FILE maps (code.awk): the 0f 05 pair after any prefixes on x86_64, the
# svc #0 word on aarch64. Trap bytes outside held functions are never
# pinned; the kernel ends a call made there. OUT is `loads` and the
# digest `pins` compares, then each pin once, ascending, in hex.
source "$PARTS/bytes.sh"
source "$PARTS/decode.sh"

pin_table() {
	local count
	sort -u "$work/at" > "$work/starts"
	note_read "$1"
	dynamic_ok "$1"
	awk '{ printf "%.0f %.0f %s\n", hex($1), $2, $3 }
		function hex(d,    i, v) { for (i = 1; i <= length(d); i++) v = v * 16 + index("0123456789abcdef", substr(d, i, 1)) - 1; return v }' \
		"$work/starts" > "$work/anchors"
	anchored "$1" "$work/anchors"
	cut -d' ' -f1 "$work/anchors" > "$work/addresses"
	pin_bytes "$1" start "$work/addresses"
	sort -n -u "$work/pinned" > "$work/table"
	count=$(($(wc -l < "$work/table")))
	[ "$count" -le "$PIN_MAX" ] || fail "$1 holds $count trap instructions, more than the $PIN_MAX a pin table holds"
	awk '{ printf "0x%x\n", $1 }' "$work/table" > "$work/table.hex"
	loads_digest "$1"
	cat "$work/digest" "$work/table.hex" > "$2" || fail "cannot write $2"
	pinned=", $count trap instructions pinned in $2"
}

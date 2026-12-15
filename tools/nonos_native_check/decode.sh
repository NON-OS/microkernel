# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Sourced by table.sh after bytes.sh (adr/0008, the pin table). Only the
# code from each held label to its trap is decoded: toolchains map
# headers, notes, padding and data beside their code, and none of it is a
# trap the table needs.

# anchored FILE ANCHORS: ANCHORS is `TRAP LABEL NAME` per held trap. On
# x86_64 each PF_X PT_LOAD is decoded on its own, restarting only at the
# held labels, so the walk sees what the CPU runs from each label. On
# aarch64 an aligned svc word is that instruction wherever the CPU
# enters, so code.awk alone checks it.
anchored() {
	local at length vaddr form=elf64-x86-64
	awk -v phase=bind -f "$PARTS/held.awk" "$work/runs" "$work/sections" > "$work/fields"
	fields_ok "$1 decodes bytes its segments do not map there"
	if [ "$arch" = aarch64 ]; then
		awk '{ printf "%.0f %.0f %.0f %s\n", $1, $2, $1 + 4, $3 }' "$2" > "$work/ends"
	else
		: > "$work/stream.raw"
		while read -r _ at length vaddr; do
			awk -v from="$vaddr" -v to="$((vaddr + length))" '$2 >= from && $2 < to {
				printf "--add-symbol=held%d=.data:%.0f\n", NR, $2 - from }' "$2" | sort -u > "$work/labels"
			tail -c +$((at + 1)) -- "$1" > "$work/tail" && head -c "$length" -- "$work/tail" > "$work/run.bin" ||
				fail "cannot read $1 at byte $at"
			xargs "${NONOS_OBJCOPY:-llvm-objcopy}" -I binary -O "$form" \
				--rename-section .data=.text,alloc,code,contents,readonly "$work/run.bin" "$work/run.o" < "$work/labels" ||
				fail "cannot copy the code of $1 at byte $at"
			"$OBJDUMP" -d -z --adjust-vma="$vaddr" "$work/run.o" >> "$work/stream.raw" || fail "cannot disassemble $1"
		done < "$work/runs"
		awk -v phase=insns -f "$PARTS/held.awk" "$work/stream.raw" | sort -n -k1,1 -k2,2 > "$work/stream"
		sort -n -k2,2 -k1,1 "$2" > "$work/walks"
		awk -v phase=walk -f "$PARTS/held.awk" "$work/walks" "$work/stream" > "$work/fields"
		fields_ok "$1 holds a trap the code of its function does not run to"
		mv "$work/fields" "$work/ends"
	fi
	[ "${by:-}" = list ] || return 0
	"$READELF" -sW "$1" > "$work/symbols" || fail "cannot list the symbols of $1"
	awk -v phase=sized -f "$PARTS/held.awk" "$work/symbols" "$work/ends" > "$work/fields"
	fields_ok "$1 holds a trap outside the size of its function"
}

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The bytes of a program read from the file at the offsets of its own
# records (elf.awk), never from a printed table, sourced by table.sh and
# pins.sh (adr/0008, the pin table). Every od writes a file that is read
# whole, so no pipe ends early under pipefail.

PIN_MAX=4096
case "$arch" in x86_64) machine_number=62 ;; aarch64) machine_number=183 ;; esac

# record FILE AT SIZE: SIZE bytes of FILE at AT, for elf.awk.
record() { od -An -v -tu1 -j "$2" -N "$3" -- "$1" > "$work/record" || fail "cannot read $1 at byte $2"; }
elf_awk() { awk "$@" -f "$PARTS/elf.awk" "$work/record" > "$work/fields"; }
# fields_ok WHAT: fails, naming WHAT and each reason elf.awk printed.
fields_ok() { ! grep -q '^?' "$work/fields" || fail "$1:" "$(sed -n 's/^? *//p' "$work/fields" | head -n 3)"; }

# elf_read FILE: its header fields, $work/loads (each PT_LOAD),
# $work/runs (each PF_X PT_LOAD with file bytes) and $work/dynamics (each
# PT_DYNAMIC), from the bytes of FILE.
elf_read() {
	size=$(($(wc -c < "$1")))
	[ "$size" -ge 64 ] || fail "$1 is too short for an ELF header"
	record "$1" 0 64
	elf_awk -v what=header
	fields_ok "$1 is no ELF file of 64 bits, little endian, the check can read"
	read -r phoff phsize phnum shoff shsize shnum etype emachine < "$work/fields"
	[ "$phsize" = 56 ] || fail "$1 holds program headers of $phsize bytes, not 56"
	record "$1" "$phoff" $((phnum * 56))
	elf_awk -v what=segments -v count="$phnum" -v bytes="$size"
	fields_ok "$1 holds program headers the check cannot read"
	grep '^load' "$work/fields" > "$work/loads" || true
	grep '^dynamic' "$work/fields" > "$work/dynamics" || true
	grep '^x' "$work/fields" > "$work/runs" || fail "$1 has no segment that runs"
}

# note_read FILE: elf_read, then $work/sections (elf.awk) and $work/found,
# `pins DESC DESCSZ NOTE LENGTH ALLOC` for each note of owner NONOS and
# type PINS in a section of FILE.
note_read() {
	elf_read "$1"
	: > "$work/found"
	[ "$shsize" = 64 ] || [ "$shnum" = 0 ] || fail "$1 holds section headers of $shsize bytes, not 64"
	record "$1" "$shoff" $((shnum * 64))
	elf_awk -v what=sections -v count="$shnum" -v bytes="$size"
	fields_ok "$1 holds section headers the check cannot read"
	mv "$work/fields" "$work/sections"
	grep '^note' "$work/sections" > "$work/notes" || true
	while read -r _ index at length alloc align; do
		record "$1" "$at" "$length"
		elf_awk -v what=notes -v at="$at" -v align="$align"
		fields_ok "$1 holds a note the check cannot read, in section $index"
		sed "s/\$/ $alloc/" "$work/fields" >> "$work/found"
	done < "$work/notes"
}

# dynamic_ok FILE: the loader reads PT_DYNAMIC and the DT_RELA table from
# the file (src/elf/loader/core/relocate.rs), so each must lie in PT_LOAD
# file bytes for the digest to cover them. The last DT_RELA and DT_RELASZ
# win, as in the loader.
dynamic_ok() {
	local at length
	: > "$work/tags"
	while read -r _ at length; do
		record "$1" "$at" "$length"
		elf_awk -v what=dynamic
		cat "$work/fields" >> "$work/tags"
	done < "$work/dynamics"
	awk 'function within(from, size, k) { for (k in off) if (from >= off[k] && from + size <= off[k] + len[k]) return 1 }
		function mapped(from, size, k) { for (k in off) if (from >= va[k] && from < va[k] + len[k] && from + size <= va[k] + len[k]) return 1 }
		FILENAME == ARGV[1] { off[FNR] = $2; len[FNR] = $3; va[FNR] = $4; next }
		FILENAME == ARGV[2] { if (!within($2, $3)) print "? a PT_DYNAMIC outside the file bytes of every PT_LOAD"; next }
		$1 == "rela" { rela = $2; named = 1 } $1 == "relasz" { size = $2 }
		END { if (named && (rela < 0 || size < 0 || !mapped(rela, size))) print "? a DT_RELA table outside the file bytes of every PT_LOAD" }' \
		"$work/loads" "$work/dynamics" "$work/tags" > "$work/fields"
	fields_ok "$1 holds dynamic records the loader reads outside the bytes it maps"
}

# mapped: after elf_read, the bytes of the file the kernel maps that a
# strip or the note leaves as they are, `OFFSET SIZE` a line: the ELF
# header but e_shoff, e_shnum and e_shstrndx, the program headers, and
# every PT_LOAD past the ELF header.
mapped() {
	{ echo 0 40; echo 48 12; echo "$phoff" $((phnum * 56))
	  awk '{ at = $2 < 64 ? 64 : $2; if ($2 + $3 > at) printf "%.0f %.0f\n", at, $2 + $3 - at }' "$work/loads"; }
}

# loads_digest FILE: elf_read, then $work/digest, `loads` and the SHA-256
# of the bytes `mapped` names, in hex.
loads_digest() {
	local at length sum=sha256sum
	elf_read "$1"
	mapped > "$work/mapped"
	: > "$work/mapped.bytes"
	while read -r at length; do
		od -An -v -tx1 -j "$at" -N "$length" -- "$1" >> "$work/mapped.bytes" || fail "cannot read $1 at byte $at"
	done < "$work/mapped"
	command -v sha256sum > /dev/null || sum="shasum -a 256"
	$sum < "$work/mapped.bytes" > "$work/sum" || fail "cannot take the digest of $1"
	echo "loads $(cut -d' ' -f1 < "$work/sum")" > "$work/digest"
}

# pin_bytes FILE MODE ADDRESSES: each address (one a line) read in FILE as
# code.awk reads it, into $work/pinned, ascending, one a line.
pin_bytes() {
	local from to
	awk -v phase=where -v mode="$2" -v arch="$arch" -f "$PARTS/code.awk" "$work/runs" "$3" > "$work/fields"
	fields_ok "$1 holds a pin the check refuses"
	mv "$work/fields" "$work/where"
	from="$(awk 'NR == 1 || $2 < m { m = $2 } END { printf "%.0f", m + 0 }' "$work/where")"
	to="$(awk '$2 + $3 > m { m = $2 + $3 } END { printf "%.0f", m + 0 }' "$work/where")"
	od -An -v -tu1 -j "$from" -N "$((to - from))" -- "$1" > "$work/code" || fail "cannot read the code of $1"
	awk -v phase=read -v mode="$2" -v arch="$arch" -v from="$from" -f "$PARTS/code.awk" "$work/where" "$work/code" > "$work/fields"
	fields_ok "$1 holds a pin the check refuses"
	sort -n "$work/fields" > "$work/pinned"
}

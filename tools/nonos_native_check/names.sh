# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# plain_names FILE..., sourced by tools/nonos-native-check: refuses a file
# whose names may hold a line break. llvm-objdump prints a new line of a
# name as it is, so such a name, at its label or at a call, writes lines of
# its own (labels, instructions) into what traps.awk reads. Two readings,
# as readelf and objdump do not take names from the same table: readelf
# takes the names of .dynsym from DT_STRTAB, objdump from the sh_link of
# the table. First every name readelf prints, from its JSON, which escapes
# a new line; then the bytes of every string table objdump may read, each
# SHT_STRTAB section, the sh_link of each symbol table and the section
# names of e_shstrndx (tables.awk), none of which may hold 0x0a or 0x0d,
# read from the file at the offset and size of the table, not from a
# printed dump, whose columns move with the address. An archive is
# read by its JSON alone: in `objects` every trap is refused whatever its
# label, so no name decides there.

# magic FILE: the first 8 bytes of FILE in hex. elf FILE: FILE is an ELF
# file. archive FILE: FILE is a common ar archive (a thin or a big one is
# neither, and is refused).
magic() { od -An -tx1 -N 8 -- "$1" | tr -d ' \n'; }
elf() { case "$(magic "$1")" in 7f454c46*) ;; *) return 1 ;; esac; }
archive() { [ "$(magic "$1")" = 213c617263683e0a ]; }

plain_names() {
	local f at size status=0
	"$READELF" --elf-output-style=JSON -S -s --dyn-syms "$@" > "$work/names" || fail "cannot read the names of $*"
	grep -Eq '(^|[^\\])(\\\\)*\\[nr]' "$work/names" || status=$?
	[ "$status" = 1 ] || fail "$* names a symbol or section with a line break in it, or cannot be read"
	for f in "$@"; do
		! archive "$f" || continue
		elf "$f" || fail "$f is neither an ELF file nor an ar archive"
		"$READELF" --elf-output-style=JSON -S "$f" > "$work/sections" || fail "cannot read the sections of $f"
		# readelf names no SHT_AARCH64_ATTRIBUTES (0x70000003), which clang
		# 21 writes on aarch64; that one Unknown type is a record there, and
		# on no other arch, where the same number means something else.
		local type='"SHT_[A-Za-z0-9_]+","Value":[0-9]+'
		[ "$arch" != aarch64 ] || type='("SHT_[A-Za-z0-9_]+","Value":[0-9]+|"Unknown","Value":1879048195)'
		grep -oE '"(Index|Offset|Size|Link)":[0-9]+|"Type":\{"Name":'"$type"'\}' "$work/sections" |
			paste - - - - - > "$work/tables"
		"$READELF" -h "$f" > "$work/table.header" || fail "cannot read $f"
		awk -v bytes="$(wc -c < "$f")" -v arch="$arch" -f "$PARTS/tables.awk" "$work/table.header" "$work/tables" > "$work/table.list" ||
			fail "cannot list the string tables of $f"
		while read -r at size; do
			[ "$at" != "?" ] || fail "$f holds section records the check cannot read"
			[ "$size" -gt 0 ] || continue
			od -An -v -tx1 -j "$at" -N "$size" "$f" > "$work/table.bytes" || fail "cannot read the table at $at of $f"
			# Every byte read to the end, no early exit for a pipe to lose.
			[ "$(tr -s ' ' '\n' < "$work/table.bytes" | grep -cxE '0a|0d' || true)" = 0 ] ||
				fail "$f holds a string table with a line break in it, at $at"
		done < "$work/table.list"
	done
}

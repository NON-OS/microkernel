# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# `pins ARCH FILE [PINS]`, sourced by tools/nonos-native-check with its
# arguments (adr/0008, the trust page). With PINS, the table `program
# --pins` wrote, FILE is the program after its last strip, and must map
# the bytes the table was made from: the first line of PINS, `loads` and
# a digest, is that of FILE (loads_digest). The note of the rest of PINS
# (note.awk) goes into a section .note.nonos.pins, SHT_NOTE and not
# loaded, added by llvm-objcopy (NONOS_OBJCOPY) to a copy, whose header
# fields but the section ones, program headers and the bytes of every
# PT_LOAD must be those of FILE. A note already in FILE, or the one
# added, must be the note of PINS byte for byte. Then, with PINS or
# without, the note is read back as the kernel will: FILE position
# independent and for ARCH, one note of owner NONOS and type PINS, not
# loaded and outside every PT_LOAD, version 1 for the machine of the
# header, 1 to PIN_MAX addresses strictly ascending, each a whole trap in
# the file bytes of a PF_X PT_LOAD (code.awk). Nothing is decoded again:
# the digest covers every byte and field the kernel runs FILE by. Any
# refusal leaves FILE as it was.
[ $# -ge 1 ] && [ $# -le 2 ] || usage
file="$1" table="${2:-}"
[ -f "$file" ] || fail "no $file"
[ -z "$table" ] || [ -f "$table" ] || fail "no $table"
source "$PARTS/bytes.sh"
OBJCOPY="${NONOS_OBJCOPY:-llvm-objcopy}"

# held FILE: note_read, and FILE a position independent program for ARCH.
held() {
	note_read "$1"
	[ "$etype" = 3 ] || fail "$1 is not position independent: a pin note is refused there"
	[ "$emachine" = "$machine_number" ] || fail "$1 is not built for $arch"
}

# same BYTES: the bytes of $file and $work/noted at the offsets and sizes
# of BYTES, `OFFSET SIZE` a line, are the same.
same() {
	while read -r at length; do
		od -An -v -tx1 -j "$at" -N "$length" -- "$file" > "$work/old" || fail "cannot read $file at byte $at"
		od -An -v -tx1 -j "$at" -N "$length" -- "$work/noted" > "$work/new" || fail "cannot read the copy at byte $at"
		cmp -s "$work/old" "$work/new" || fail "adding the note to $file changed $length bytes at byte $at"
	done < "$1"
}

# read_back FILE: the one pin note of FILE, each pin read in its bytes,
# into $work/listed.
read_back() {
	held "$1"
	[ "$(wc -l < "$work/found")" -eq 1 ] || fail "$1 holds $(($(wc -l < "$work/found"))) pin notes, not one"
	read -r _ desc descsz note length alloc < "$work/found"
	[ "$alloc" = 0 ] || fail "$1 holds its pin note in a section that is loaded"
	! awk -v from="$note" -v to="$((note + length))" '$2 < to && from < $2 + $3 { found = 1 } END { exit !found }' "$work/loads" ||
		fail "$1 holds its pin note inside a segment that is loaded"
	record "$1" "$desc" "$descsz"
	elf_awk -v what=desc -v machine="$machine_number" -v max="$PIN_MAX"
	fields_ok "$1 holds a pin note the check refuses"
	mv "$work/fields" "$work/listed"
	pin_bytes "$1" pin "$work/listed"
}

if [ -n "$table" ]; then
	loads_digest "$file"
	head -n 1 -- "$table" > "$work/kept.digest"
	cmp -s "$work/kept.digest" "$work/digest" || fail "$file maps other bytes than the program $table was made from"
	tail -n +2 -- "$table" > "$work/table"
	held "$file"
	awk -v machine="$machine_number" -f "$PARTS/note.awk" "$work/table" > "$work/fields"
	fields_ok "$table is no pin table"
	printf "$(awk '{ printf "\\%03o", $1 }' "$work/fields")" > "$work/note.bin"
	od -An -v -tu1 -- "$work/note.bin" > "$work/made"
	case "$(($(wc -l < "$work/found")))" in
	0)
		cp -- "$file" "$work/noted"
		"$OBJCOPY" --add-section .note.nonos.pins="$work/note.bin" "$work/noted" ||
			fail "$OBJCOPY cannot add the pin note to $file"
		"$OBJCOPY" --set-section-alignment .note.nonos.pins=4 "$work/noted" || fail "$OBJCOPY cannot align the pin note"
		mapped > "$work/kept"
		same "$work/kept"
		;;
	1) cp -- "$file" "$work/noted" ;;
	*) fail "$file holds $(($(wc -l < "$work/found"))) pin notes" ;;
	esac
	read_back "$work/noted"
	read -r _ _ _ note length _ < "$work/found"
	record "$work/noted" "$note" "$length"
	cmp -s "$work/record" "$work/made" || fail "$file holds a pin note, or was given one, not the one of $table"
	cp -- "$work/noted" "$file" || fail "cannot write $file"
else
	read_back "$file"
fi
echo "nonos-native-check: $file: one pin note for $arch, $(($(wc -l < "$work/listed"))) pins, each a trap in code it runs"

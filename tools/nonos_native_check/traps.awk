# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The functions of a disassembly that trap into the kernel, for
# tools/nonos-native-check:
#
#   awk -v trap=WORDS -f traps.awk [side=library LIBRARY.dis] side=program FILE.dis
#
# Both files are `llvm-objdump -d --no-show-raw-insn` output, the library one
# with -r as well. WORDS is a regular expression a whole word of an
# instruction matches when it traps (int, the x86_64 software interrupt, is
# passed over for vector 3 alone). For every function of FILE that traps it
# prints `same NAME` when the function is, instruction for instruction and at
# the same offsets, a function of that name in LIBRARY that traps, and
# `own NAME` when it is not (always, without a library). An instruction the
# library leaves to the linker (one with a relocation) may differ, as the
# linker fills or relaxes it, and so can never be the trap that is matched:
# every trap of a `same` function sits where the library has that very trap.
# A name is not enough: the library has file-local functions such as do_open,
# and a program may define a function under any name of the library.

function hex(digits,    i, value, digit) {
	value = 0
	for (i = 1; i <= length(digits); i++) {
		digit = index("0123456789abcdef", substr(digits, i, 1))
		if (!digit) return -1
		value = value * 16 + digit - 1
	}
	return value
}

# Whether the function just read is variant v of its name in the library.
function matches(v,    i, at) {
	for (i = 1; i <= count; i++) {
		if (traps[i] && kept[v, offset[i]] != text[i]) return 0
		at[offset[i]] = text[i]
	}
	for (i = 1; i <= length_of[v]; i++)
		if (kept[v, offset_of[v, i]] != "*" && at[offset_of[v, i]] != kept[v, offset_of[v, i]]) return 0
	return 1
}

function finish(    i, v, verdict) {
	if (name == "" || !trapped) { name = ""; return }
	if (owner == "library") {
		variants[name]++
		v = name SUBSEP variants[name]
		length_of[v] = count
		for (i = 1; i <= count; i++) {
			offset_of[v, i] = offset[i]
			kept[v, offset[i]] = text[i]
		}
	} else {
		verdict = "own"
		for (i = 1; i <= variants[name] && verdict == "own"; i++)
			if (matches(name SUBSEP i)) verdict = "same"
		print verdict, name
	}
	name = ""
}

/^[0-9a-f]+ <.*>:$/ {
	finish()
	# The whole label: a name may hold a space, as " f" does. Each byte of
	# it outside ! to ~ is written ?, so that every name is one word that
	# cut reads; code under an empty label is a function ?, below.
	name = $0
	sub(/^[0-9a-f]+ </, "", name); sub(/>:$/, "", name)
	gsub(/[^!-~]/, "?", name)
	# The side of the function, not of the line that ends it: the last
	# function of the library ends on the first line of the program.
	owner = side
	base = hex($1); count = 0; trapped = 0
	next
}
/file format|^Disassembly of section/ { finish(); next }
$1 !~ /^[0-9a-f]+:$/ { next }
# An instruction under no label read, as after a label with a new line in
# it: a function named ?, so that no code goes unread.
name == "" {
	name = "?"; owner = side
	base = hex(substr($1, 1, length($1) - 1)); count = 0; trapped = 0
}
# A relocation belongs to the instruction printed before it.
$2 ~ /^R_/ { if (count) text[count] = "*"; next }
{
	count++
	offset[count] = hex(substr($1, 1, length($1) - 1)) - base
	traps[count] = 0
	line = ""
	# The mnemonic is read up to the comment or symbol of the operands: a
	# symbol name may hold words (a Go generic: "struct { Line int }").
	operands = 0
	for (i = 2; i <= NF; i++) {
		if ($i ~ /^[#<]/) operands = 1
		# int $0x3 is the breakpoint in two bytes, an exception as int3 is.
		if (!operands && $i ~ "^(" trap ")$" && !($i == "int" && $(i + 1) == "$0x3")) {
			traps[count] = trapped = 1
			word = $i (i < NF ? " " $(i + 1) : "")
		}
		line = line " " $i
	}
	# With -v at=FILE, each trap of the program, its address, the address
	# of its label in decimal, the label and its words, for the pin table
	# of adr/0008 (table.sh).
	if (traps[count] && side == "program" && at != "") printf "%s %.0f %s %s\n", substr($1, 1, length($1) - 1), base, name, word > at
	# A branch target prints as an address and <symbol+offset>: the address
	# moves with the link, the symbol and offset do not.
	gsub(/0x[0-9a-f]+ </, "<", line)
	text[count] = line
}
END { finish() }

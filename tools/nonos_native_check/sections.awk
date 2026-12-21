# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The sections of an object and their flags, for dev.sh:
#
#   awk -v headers=N -f sections.awk RECORDS
#
# RECORDS is `llvm-readelf --elf-output-style=LLVM -S` output, N the count
# of section headers of the object. One line a section after the one of
# index 0: its flags, then its name, which may hold a space. Each flag is
# read from the line that names it, not added up from the hex value, which
# an awk number holds to 53 bits: W A X M S E as readelf -S prints them,
# + for any other flag, a bit of the value no line names among them, and -
# for none. readelf prints a new line of a name as it is, so a name may
# hold lines shaped as records: a record must hold one name, the type
# right after it and one list of flags, the records must be the N of the
# header, and a line out of that order is a section named ? with the
# flags +, which dev.sh refuses.

function bad() { print "+ ?"; broken = 1 }

# The 16 hex digits of a value as readelf prints it, (0x...).
function digits(v) {
	v = tolower(v); gsub(/[()]|0x/, "", v)
	while (length(v) < 16) v = "0" v
	return v
}

# a | b, for hex digit strings of one length, a digit at a time.
function either(a, b,    out, i, x, y, bit, d) {
	out = ""
	for (i = 1; i <= length(a); i++) {
		x = index("0123456789abcdef", substr(a, i, 1)) - 1
		y = index("0123456789abcdef", substr(b, i, 1)) - 1
		d = 0
		for (bit = 8; bit >= 1; bit /= 2) {
			if (x >= bit || y >= bit) d += bit
			if (x >= bit) x -= bit
			if (y >= bit) y -= bit
		}
		out = out substr("0123456789abcdef", d + 1, 1)
	}
	return out
}

function letters(    out) {
	out = (f["W"] ? "W" : "") (f["A"] ? "A" : "") (f["X"] ? "X" : "") (f["M"] ? "M" : "")
	out = out (f["S"] ? "S" : "") (f["E"] ? "E" : "") (f["+"] ? "+" : "")
	return out == "" ? "-" : out
}

/^  Section \{$/ {
	if (open) bad()
	open = 1; records++; names = 0; lists = 0; typed = 0; split("", f)
	next
}
# llvm-readelf 21 has no name for the build attributes type of aarch64,
# SHT_AARCH64_ATTRIBUTES; that one number is taken as Unknown, no other.
typed && !/^    Type: SHT_[A-Z0-9_]+ \(0x[0-9a-fA-F]+\)$/ && !/^    Type: Unknown \(0x70000003\)$/ { bad() }
{ typed = 0 }
/^    Name: / {
	if (!open) bad()
	names++; typed = 1
	name = substr($0, 11)
	if (sub(/ \([0-9]+\)$/, "", name) != 1) bad()
	next
}
/^    Flags \[ \(0x[0-9a-fA-F]+\)$/ {
	if (!open) bad()
	lists++; listing = 1; value = digits($3); named = digits("0")
	next
}
# readelf names only the flags it knows: a bit of the value no line names
# is a flag of no use.
listing && /^    \]$/ { listing = 0; if (named != value) f["+"] = 1; next }
listing {
	if ($0 !~ /^      SHF_[A-Z0-9_]+ \(0x[0-9a-fA-F]+\)$/) { bad(); next }
	map["SHF_WRITE"] = "W"; map["SHF_ALLOC"] = "A"; map["SHF_EXECINSTR"] = "X"
	map["SHF_MERGE"] = "M"; map["SHF_STRINGS"] = "S"; map["SHF_EXCLUDE"] = "E"
	f[($1 in map) ? map[$1] : "+"] = 1
	named = either(named, digits($2))
	next
}
/^  \}$/ {
	if (!open || names != 1 || lists != 1) bad()
	else if (records > 1) print letters(), name
	else if (name != "" || letters() != "-") bad()
	open = 0
	next
}
END {
	if (open || listing || records != headers + 0 || headers + 0 < 1) bad()
}

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The string tables of one ELF file that llvm-objdump may read names from,
# for names.sh:
#
#   awk -v bytes=SIZE -f tables.awk HEADER TABLES
#
# HEADER is `llvm-readelf -h`, SIZE the bytes of the file; TABLES holds a
# line a section, its Index, Type, Offset, Size and Link tokens from the
# JSON of `llvm-readelf -S`, which a name cannot forge as it escapes a
# quote. For each table, once: its offset and size in the file, so that
# names.sh reads the bytes themselves and no printed column. The tables
# are every SHT_STRTAB section, the link of every SHT_SYMTAB and
# SHT_DYNSYM, and the one of e_shstrndx. A line not of that shape, a
# header index not a plain number, a table that is no section, one of no
# bytes in the file (SHT_NOBITS) or one past its end prints ?.

FNR == NR {
	if ($0 ~ /^ *Section header string table index:/) {
		if ($NF ~ /^[0-9]+$/ && NF == 6) want[$NF + 0] = 1
		# Past 0xff00 sections the index is SHN_XINDEX, printed 65535 (N).
		else if (NF == 7 && $6 == "65535" && $7 ~ /^\([0-9]+\)$/) want[substr($7, 2, length($7) - 2) + 0] = 1
		else print "?"
		seen = 1
	}
	next
}
{
	if ($0 !~ /^"Index":[0-9]+\t"Type":\{"Name":"SHT_[A-Za-z0-9_]+"\t"Offset":[0-9]+\t"Size":[0-9]+\t"Link":[0-9]+$/) {
		print "?"
		next
	}
	split($1, a, ":"); split($3, o, ":"); split($4, s, ":"); split($5, l, ":")
	i = a[2] + 0
	type = $2; sub(/^"Type":\{"Name":"/, "", type); sub(/"$/, "", type)
	types[i] = type; offset[i] = o[2] + 0; size[i] = s[2] + 0
	if (type == "SHT_STRTAB") want[i] = 1
	if (type == "SHT_SYMTAB" || type == "SHT_DYNSYM") want[l[2] + 0] = 1
}
END {
	if (!seen) print "?"
	for (i in want) {
		if (!(i in types) || types[i] == "SHT_NOBITS" || offset[i] + size[i] > bytes + 0) print "?"
		else print offset[i], size[i]
	}
}

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The pin note of adr/0008 (the trust page) made from a pin table, for
# pins.sh:
#
#   awk -v machine=M -f note.awk TABLE
#
# TABLE holds one address a line, `0x` and 1 to 13 lowercase hex digits;
# their order and count are held when the note is read back (pins.sh).
# Prints each byte of the note, in decimal, one a line, little endian:
# n_namesz 6, n_descsz, n_type the bytes P I N S (0x534e4950), the owner
# NONOS and its 0 padded to 8, then the descriptor: version 1, a zero
# byte, e_machine M (2 bytes), the count (4 bytes), each address (8
# bytes). The descriptor is 8 + 8 * count bytes, so the note needs no
# padding after it. A line of another shape prints `?` and why.

function out(v, len,    i) { for (i = 0; i < len; i++) { bytes[n++] = v % 256; v = int(v / 256) } }
function hex(digits,    i, v) {
	for (i = 1; i <= length(digits); i++) v = v * 16 + index("0123456789abcdef", substr(digits, i, 1)) - 1
	return v
}

$0 !~ /^0x[0-9a-f]+$/ || length($0) > 15 { print "? line " NR " is no address of 0x and 1 to 13 hex digits"; bad = 1; exit }
{ address[NR] = hex(substr($0, 3)); count = NR }
END {
	if (bad) exit
	out(6, 4); out(8 + 8 * count, 4); out(1397639504, 4)
	out(78, 1); out(79, 1); out(78, 1); out(79, 1); out(83, 1); out(0, 3)
	out(1, 1); out(0, 1); out(machine, 2); out(count, 4)
	for (i = 1; i <= count; i++) out(address[i], 8)
	for (i = 0; i < n; i++) print bytes[i]
}

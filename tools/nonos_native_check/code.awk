# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The bytes at each pin of adr/0008, read from the file at the offsets of
# its program headers, for bytes.sh:
#
#   awk -v phase=where -v mode=MODE -v arch=A -f code.awk RUNS ADDRESSES
#   awk -v phase=read -v mode=MODE -v arch=A -v from=F -f code.awk WHERE CODE
#
# RUNS holds `x OFFSET FILESZ VADDR` for each PF_X PT_LOAD (elf.awk),
# ADDRESSES one address a line. where prints `ADDRESS OFFSET LENGTH`, the
# bytes of the file to read for it, or `?` for an address whose bytes are
# not all in the file bytes of one such segment: two on x86_64, from the
# address; four on aarch64, at an address that is a multiple of 4. read
# takes CODE, `od -An -v -tu1` of the file from byte F, and prints each
# pin. MODE start reads the start of a trap instruction llvm-objdump
# printed: on x86_64 its prefixes, then the 0f 05 pair, whose address is
# the pin; on aarch64 the svc #0 word. MODE pin reads a pin: 0f 05 or the
# svc #0 word must be there. Any other byte prints `?`.

function bad(a, why) { printf "? 0x%x %s\n", a, why }
# The prefixes a syscall may carry: segment, size, lock, rep, REX.
function prefix(b) { return b == 38 || b == 46 || b == 54 || b == 62 || (b >= 100 && b <= 103) || b == 240 || b == 242 || b == 243 || (b >= 64 && b <= 79) }

phase == "where" && FILENAME == ARGV[1] { if ($1 == "x") { runs++; off[runs] = $2; size[runs] = $3; vaddr[runs] = $4 }; next }
phase == "where" {
	a = $1 + 0; need = arch == "aarch64" ? 4 : 2
	if (arch == "aarch64" && a % 4) { bad(a, "is not a multiple of 4"); next }
	for (r = 1; r <= runs; r++)
		if (a >= vaddr[r] && a + need <= vaddr[r] + size[r]) break
	if (r > runs) { bad(a, "is not in the file bytes of a segment that runs"); next }
	length_of = need
	if (mode == "start" && arch != "aarch64") length_of = vaddr[r] + size[r] - a < 15 ? vaddr[r] + size[r] - a : 15
	printf "%.0f %.0f %d\n", a, off[r] + a - vaddr[r], length_of
	next
}
phase == "read" && FILENAME == ARGV[1] {
	addr[++count] = $1 + 0; at[count] = $2 + 0; len[count] = $3 + 0
	for (i = 0; i < $3; i++) want[$2 + i] = 1
	pos = from + 0
	next
}
phase == "read" { for (i = 1; i <= NF; i++) { if (pos in want) b[pos] = $i + 0; pos++ } }
END {
	if (phase != "read") exit
	for (k = 1; k <= count; k++) {
		a = addr[k]; o = at[k]
		if (arch == "aarch64") {
			if (b[o] == 1 && b[o + 1] == 0 && b[o + 2] == 0 && b[o + 3] == 212) printf "%.0f\n", a
			else bad(a, "does not hold svc #0 (d4000001)")
			continue
		}
		i = 0
		if (mode == "start") while (i < len[k] - 2 && prefix(b[o + i])) i++
		if (b[o + i] == 15 && b[o + i + 1] == 5) printf "%.0f\n", a + i
		else bad(a, mode == "start" ? "is no syscall: no 0f 05 after its prefixes" : "does not hold syscall (0f 05)")
	}
}

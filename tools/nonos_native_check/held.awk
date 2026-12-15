# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Ties each held trap to the bytes the kernel maps (adr/0008, the pin
# table), for decode.sh:
#
#   awk -v phase=bind -f held.awk RUNS SECTIONS
#   awk -v phase=insns -f held.awk RAW | sort -n
#   awk -v phase=walk -f held.awk ANCHORS STREAM
#   awk -v phase=sized -f held.awk SYMBOLS ENDS
#
# bind: llvm-objdump reads a section at sh_offset but prints it at
# sh_addr, so every code section must sit in one PF_X PT_LOAD at the
# offset that segment maps its address from. insns: `START END WORD` per
# instruction of `llvm-objdump -d -z`; a line of prefixes alone is
# `<prefix>`, since the CPU reads it with the next one. walk: from each
# label (ANCHORS `TRAP LABEL NAME`, sorted by label then trap) the decode
# must reach TRAP as an instruction start with no `<unknown>` on the way,
# as the CPU does when it enters there; prints `TRAP LABEL END NAME`.
# sized: with --traps there is no library body to match, so each label
# must be a STT_FUNC of its own name whose size covers the trap. Each
# fault prints `?`.

function hex(digits,    i, v) {
	for (i = 1; i <= length(digits); i++) v = v * 16 + index("0123456789abcdef", substr(digits, i, 1)) - 1
	return v
}

phase == "bind" && FILENAME == ARGV[1] {
	if ($1 == "x") { runs++; off[runs] = $2 + 0; size[runs] = $3 + 0; vaddr[runs] = $4 + 0 }
	next
}
phase == "bind" && $1 == "code" {
	o = $3 + 0; s = $4 + 0; a = $5 + 0
	for (r = 1; r <= runs; r++)
		if (o - a == off[r] - vaddr[r] && o >= off[r] && o + s <= off[r] + size[r]) break
	if (r > runs) printf "? section %d is not the bytes a segment that runs maps at its address\n", $2
}
phase == "insns" && /^ *[0-9a-f]+:/ {
	at = index($0, ":"); rest = substr($0, at + 1)
	if (!index(rest, "\t")) next
	raw = substr(rest, 1, index(rest, "\t") - 1); text = substr(rest, index(rest, "\t") + 1)
	gsub(/[^0-9a-f]/, "", raw); split(text, word, /[ \t]+/)
	a = hex(substr($1, 1, length($1) - 1))
	w = "<prefix>"
	for (i = 1; i in word && w == "<prefix>"; i++)
		if (word[i] != "" && word[i] !~ /^(data16|data32|addr16|addr32|[cdefgs]s|lock|rep|rep[nz]|repn[ez]|notrack|xacquire|xrelease|bnd|rex[0-9a-zA-Z.]*)$/) w = word[i]
	printf "%.0f %.0f %s\n", a, a + length(raw) / 2, w
}
phase == "walk" && FILENAME == ARGV[1] { traps++; trap[traps] = $1 + 0; label[traps] = $2 + 0; name[traps] = $3; next }
phase == "walk" { end[$1 + 0] = $2 + 0; word[$1 + 0] = $3; next }
phase == "sized" && FILENAME == ARGV[1] {
	if ($4 != "FUNC" || $2 !~ /^[0-9a-f]+$/ || NF < 8) next
	s = $0; for (i = 1; i <= 6; i++) sub(/^ *[^ ]+ +/, "", s); sub(/^ *[^ ]+ /, "", s)
	gsub(/[^!-~]/, "?", s)
	sized[hex($2), s] = sized[hex($2), s] " " ($3 ~ /^0x/ ? hex(substr($3, 3)) : $3 + 0)
	next
}
phase == "sized" {
	n = split(sized[$2 + 0, $4], sz, " ")
	for (i = 1; i <= n; i++) if ($3 <= $2 + sz[i]) next
	printf "? the trap at 0x%x is not inside a function symbol %s at its label 0x%x and its size\n", $1, $4, $2
}
END {
	if (phase != "walk") exit
	for (k = 1; k <= traps; k++) {
		t = trap[k]
		if (k == 1 || label[k] != label[k - 1]) at = label[k]
		while (at in end && word[at] != "<unknown>" && end[at] <= t) at = end[at]
		if (at != t) printf "? the trap at 0x%x is no instruction of the code run from 0x%x\n", t, label[k]
		else printf "%.0f %.0f %.0f %s\n", t, label[k], end[at], name[k]
	}
}

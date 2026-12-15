# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The records of an ELF file read from its bytes, never from a printed
# table, for bytes.sh (adr/0008, the pin table):
#
#   awk -v what=WHAT [-v count=N -v bytes=B -v at=A -v align=G -v machine=M -v max=X] -f elf.awk BYTES
#
# BYTES is `od -An -v -tu1` of the record or table. WHAT is
#   header: the ELF header, `PHOFF PHENTSIZE PHNUM SHOFF SHENTSIZE SHNUM
#     TYPE MACHINE`, for ELFCLASS64 little endian alone, with no extended
#     numbering (PN_XNUM, SHN_XINDEX, or no count and a table);
#   segments: N program headers of 56 bytes, `dynamic OFFSET FILESZ` for
#     each PT_DYNAMIC, `load OFFSET FILESZ VADDR` for each PT_LOAD and
#     `x OFFSET FILESZ VADDR` for each one PF_X marks to run,
#     none with more file bytes than memory (as the loader of the kernel);
#     two PT_LOADs on one page are refused, as the loader of the kernel
#     refuses them (src/elf/loader/core/map_image.rs), and so are two PF_X
#     ones within a page of each other;
#   sections: N section headers of 64 bytes, `note INDEX OFFSET SIZE ALLOC
#     ALIGN` for each SHT_NOTE (ALLOC 1 when SHF_ALLOC is set) and `code
#     INDEX OFFSET SIZE ADDR` for each SHF_EXECINSTR one with bytes;
#     section 0 must be empty, as extended numbering is refused;
#   notes: the notes of one SHT_NOTE section at byte A of the file, laid
#     out to its alignment G (4 or 8), `pins DESC DESCSZ NOTE LENGTH` for
#     each of owner NONOS and type PINS, each a byte offset in the file. A
#     note whose owner is NONOS in any other form (another namesz, type or
#     alignment) is refused;
#   dynamic: the entries of a PT_DYNAMIC up to DT_NULL, `rela V` for each
#     DT_RELA and `relasz V` for each DT_RELASZ, as the loader reads them;
#   desc: the descriptor of a PINS note for e_machine M, at most X entries:
#     each address, ascending, one a line.
# Each record must end within the B bytes of the file. A record of the
# wrong size or shape, or a value past 2^53, prints `?` and why.

{ for (i = 1; i <= NF; i++) byte[n++] = $i + 0 }

# The little-endian value of len bytes at at, -1 past 2^53 or the record.
function le(at, len,    v, i) {
	if (at + len > n || (len == 8 && (byte[at + 7] || byte[at + 6] >= 32))) return -1
	for (i = len - 1; i >= 0; i--) v = v * 256 + byte[at + i]
	return v
}
function up(v, a) { return v + (a - v % a) % a }
function page(a) { return int(a / 4096) }
function no(why) { print "?", why; bad = 1 }

END {
	if (what == "header") {
		if (n != 64 || byte[0] != 127 || byte[1] != 69 || byte[2] != 76 || byte[3] != 70 || byte[4] != 2 || byte[5] != 1 ||
		    le(32, 8) < 0 || le(40, 8) < 0) print "?"
		# Extended numbering: the counts or the string index kept in section 0.
		else if (le(56, 2) == 65535 || le(62, 2) == 65535 || (!le(60, 2) && le(40, 8))) print "? extended numbering"
		else print le(32, 8), le(54, 2), le(56, 2), le(40, 8), le(58, 2), le(60, 2), le(16, 2), le(18, 2)
	} else if (what == "segments") {
		if (n != count * 56) { no("program headers of another size"); exit }
		for (k = 0; k < count; k++) {
			at = k * 56
			if (le(at, 4) == 2) printf "dynamic %.0f %.0f\n", le(at + 8, 8), le(at + 32, 8)
			if (le(at, 4) != 1) continue
			flags = le(at + 4, 4); off = le(at + 8, 8); vaddr = le(at + 16, 8)
			filesz = le(at + 32, 8); memsz = le(at + 40, 8)
			if (off < 0 || vaddr < 0 || filesz < 0 || memsz < 0 || off + filesz > bytes || vaddr + memsz >= 2^53) {
				no("program header " k " past the file"); continue
			}
			if (filesz > memsz) { no("program header " k " holds more file bytes than memory"); continue }
			printf "load %.0f %.0f %.0f\n", off, filesz, vaddr
			if (flags % 2 && filesz) printf "x %.0f %.0f %.0f\n", off, filesz, vaddr
			if (!memsz) continue
			for (j = 1; j <= spans; j++) {
				if (page(vaddr) <= top[j] && first[j] <= page(vaddr + memsz - 1)) no("program header " k " shares a page with another PT_LOAD")
				else if (flags % 2 && run[j] && page(vaddr) <= top[j] + 1 && first[j] <= page(vaddr + memsz - 1) + 1)
					no("program header " k " runs within a page of another segment that runs")
			}
			spans++; first[spans] = page(vaddr); top[spans] = page(vaddr + memsz - 1); run[spans] = flags % 2
		}
	} else if (what == "sections") {
		if (n != count * 64) { no("section headers of another size"); exit }
		for (k = 0; k < count; k++) {
			at = k * 64
			type = le(at + 4, 4); off = le(at + 24, 8); size = le(at + 32, 8); alloc = int(byte[at + 8] / 2) % 2
			if (!k && (size || le(at + 40, 4))) { no("section 0 holds a count or an index: extended numbering"); exit }
			if (int(byte[at + 8] / 4) % 2 && size)
				printf "code %d %.0f %.0f %.0f\n", k, off, size, le(at + 16, 8)
			if (type != 7) continue
			if (off < 0 || size < 0 || off + size > bytes) { no("note section " k " past the file"); continue }
			printf "note %d %.0f %.0f %d %.0f\n", k, off, size, alloc, le(at + 48, 8)
		}
	} else if (what == "notes") {
		# A section aligned to 8 lays out its descriptors and notes on 8.
		g = align + 0 <= 4 ? 4 : align + 0
		if (g != 8 && g != 4) { no("a note section aligned to " align); exit }
		for (p = 0; p < n; p = next_at) {
			namesz = le(p, 4); descsz = le(p + 4, 4); type = le(p + 8, 4)
			if (p + 12 > n) { no("a note past its section at byte " at + p); exit }
			desc = p + up(12 + namesz, g); next_at = up(desc + descsz, g)
			if (next_at > n) { no("a note past its section at byte " at + p); exit }
			name = ""
			for (i = 0; i < namesz; i++) name = name (byte[p + 12 + i] ? sprintf("%c", byte[p + 12 + i]) : "@")
			if (name !~ /^NONOS@*$/) continue
			# Owner NONOS with its 0, type the bytes P I N S, aligned to 4.
			if (name != "NONOS@" || type != 1397639504 || g != 4) { no("a NONOS note of another form at byte " at + p); exit }
			printf "pins %.0f %.0f %.0f %.0f\n", at + desc, descsz, at + p, next_at - p
		}
	} else if (what == "desc") {
		count = le(4, 4)
		if (n < 8 || byte[0] != 1 || byte[1] != 0) { no("a pin note of another version"); exit }
		if (le(2, 2) != machine + 0) { no("a pin note for machine " le(2, 2) ", not " machine); exit }
		if (count < 1 || count > max + 0) { no("a pin note of " count " entries, not 1 to " max); exit }
		if (n != 8 + 8 * count) { no("a pin note of " n " bytes for " count " entries"); exit }
		for (i = 0; i < count; i++) {
			v = le(8 + 8 * i, 8)
			if (v < 0) { no("a pin past 2^53"); exit }
			if (i && v <= last) { no(sprintf("a pin out of order or repeated, 0x%x after 0x%x", v, last)); exit }
			printf "%.0f\n", v
			last = v
		}
	} else if (what == "dynamic") {
		for (at = 0; at + 16 <= n && le(at, 8); at += 16)
			if (le(at, 8) == 7 || le(at, 8) == 8) printf "%s %.0f\n", le(at, 8) == 7 ? "rela" : "relasz", le(at + 8, 8)
	} else print "?"
}

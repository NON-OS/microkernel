# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The probe of `program ARCH FILE NONOS_MUSL --dev`, sourced by
# tools/nonos-native-check (adr/0006, the probe page). FILE, which must be
# a bin/cc-test, may trap in the two functions of the development probe of
# the C library more, each held instruction for instruction to
# NONOS_MUSL/dev/nonos_dev_probe.o, and in nothing else. The object is taken
# only when llvm-nm shows it defines exactly the two names, every defined
# symbol counted, a local one too, each in a section of its own
# (-ffunction-sections); when llvm-readelf -r shows no relocation in any
# section, as traps.awk reads a relocated instruction as one that may be
# anything (a guard of the stack protector among them) and a relocation
# outside the code (.init_array) runs a probe at every start; when it holds
# no section but those of SECTIONS, each read from a record of its own
# (sections.awk), a .text one with the flags AX and any other neither W, X
# nor a flag of no use, so that the link of cc-test maps no page both
# written and run; and when the trap scan of the object names exactly the
# two. Then its disassembly, $work/probe.dis, is added to the library the
# program is held to.
# The check holds the code of the probe, not what reaches the kernel: the
# request and the 64 bytes to sign sit below the stack pointer and go by
# pointer, so another thread of cc-test can rewrite them before the trap.
# Only the kernel, refusing both calls to a tool without the bits, holds that.

PROBE_NAMES="nonos_dev_probe_local_sign nonos_dev_probe_tool_form"
SECTIONS=" .text .text.nonos_dev_probe_local_sign .text.nonos_dev_probe_tool_form .comment .note.GNU-stack"
SECTIONS+=" .llvm_addrsig .strtab .symtab "
# On aarch64 the C library is built with branch protection, which marks each
# object in a note the loader reads, and clang 21 writes its build attributes;
# neither holds code, and misflagged holds each to the one set of flags it has.
[ "$arch" != aarch64 ] || SECTIONS+=".note.gnu.property .ARM.attributes "

# listed NAME: NAME is a whole word of SECTIONS.
listed() {
	local word
	for word in $SECTIONS; do [ "$word" = "$1" ] && return 0; done
	return 1
}

# unlisted FLAGS: each section of the sections.awk lines FLAGS that is not a
# word of SECTIONS, in quotes.
unlisted() {
	local line
	while IFS= read -r line; do listed "${line#* }" || echo "'${line#* }'"; done < "$1"
}

# misflagged FLAGS: each section of FLAGS with flags its name does not have:
# code AX, the note A, the attributes none, the rest neither W, X nor another.
misflagged() {
	local line flags name
	while IFS= read -r line; do flags="${line%% *}" name="${line#* }"; case "$name" in
		.text | .text.*) [ "$flags" = AX ] || echo "$name($flags)" ;;
		.note.gnu.property) [ "$flags" = A ] || echo "$name($flags)" ;;
		.ARM.attributes) [ "$flags" = - ] || echo "$name($flags)" ;;
		*) case "$flags" in *[WX+]*) echo "$name($flags)" ;; esac ;; esac; done < "$1"
}

# dev_probe NONOS_MUSL, before $work/library is made: refuses, or leaves
# the disassembly of the object in $work/probe.dis.
dev_probe() {
	local obj="$1/dev/nonos_dev_probe.o" found -
	set -f # a section named * is named, not expanded, in a refusal
	case "$file" in */bin/cc-test) ;; *) fail "--dev is for cc-test alone, a FILE named bin/cc-test, not $file" ;; esac
	[ -f "$obj" ] || fail "no $obj: build userland/nonos_musl first"
	"$READELF" -h "$obj" > "$work/probe.header" || fail "cannot read $obj"
	grep -q "Machine:.*$machine" "$work/probe.header" || fail "$obj is not built for $arch"
	"$NM" --defined-only "$obj" > "$work/probe.nm" || fail "cannot list the symbols of $obj"
	found="$(awk 'NF {print $NF}' "$work/probe.nm" | sort | tr '\n' ' ')"
	[ "$found" = "$PROBE_NAMES " ] || fail "$obj must define exactly $PROBE_NAMES; it defines:" $found
	"$READELF" -SW "$obj" > "$work/probe.sections" || fail "cannot list the sections of $obj"
	for found in $PROBE_NAMES; do
		grep -q " \.text\.$found " "$work/probe.sections" ||
			fail "$obj holds $found in no section of its own: build it with -ffunction-sections"
	done
	"$READELF" -rW "$obj" > "$work/probe.relocations" || fail "cannot list the relocations of $obj"
	found="$(awk '/^Relocation section/ {print $3}' "$work/probe.relocations")"
	[ -z "$found" ] && grep -qx "There are no relocations in this file." "$work/probe.relocations" ||
		fail "$obj holds relocations, each one an instruction or a word the check cannot hold:" $found
	# Each section, its flags and then its whole name, which may hold a
	# space; a name is taken when it is a word of SECTIONS, all of it, and
	# named in quotes when it is not.
	"$READELF" --elf-output-style=LLVM -S "$obj" > "$work/probe.records" || fail "cannot read the sections of $obj"
	found="$(sed -n 's/^ *Number of section headers: *\([0-9][0-9]*\)$/\1/p' "$work/probe.header")"
	awk -v headers="$found" -f "$PARTS/sections.awk" "$work/probe.records" > "$work/probe.flags"
	found="$(unlisted "$work/probe.flags")"
	[ -z "$found" ] || fail "$obj holds sections a probe has no use for:" $found
	found="$(misflagged "$work/probe.flags")"
	[ -z "$found" ] || fail "$obj holds sections of the wrong flags, code AX, the note A, the attributes none and the rest neither W, X nor another:" $found
	"$OBJDUMP" -d -r --no-show-raw-insn "$obj" > "$work/probe.dis" || fail "cannot disassemble $obj"
	found="$(trapping "$obj" | tr '\n' ' ')"
	[ "$found" = "own nonos_dev_probe_local_sign own nonos_dev_probe_tool_form " ] ||
		fail "$obj must trap in exactly $PROBE_NAMES; it traps in:" $found
}

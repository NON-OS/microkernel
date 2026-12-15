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
# no section but those of SECTIONS, a .text one with the flags AX and any
# other neither W nor X, so that the link of cc-test maps no page both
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

# dev_probe NONOS_MUSL, before $work/library is made: refuses, or leaves
# the disassembly of the object in $work/probe.dis.
dev_probe() {
	local obj="$1/dev/nonos_dev_probe.o" found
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
	# Each section and its flags, - for none: the Flg column may be empty.
	sed -n 's/^ *\[ *[1-9][0-9]*\] //p' "$work/probe.sections" | awk '{print $1, (NF == 10 ? $7 : "-")}' \
		> "$work/probe.flags"
	found="$(while read -r name flags; do
		case "$SECTIONS" in *" $name "*) ;; *) echo "$name" ;; esac; done < "$work/probe.flags")"
	[ -z "$found" ] || fail "$obj holds sections a probe has no use for:" $found
	found="$(while read -r name flags; do case "$name" in
		.text | .text.*) [ "$flags" = AX ] || echo "$name($flags)" ;;
		*) case "$flags" in *[WX]*) echo "$name($flags)" ;; esac ;; esac; done < "$work/probe.flags")"
	[ -z "$found" ] || fail "$obj holds sections of the wrong flags, code AX and the rest neither W nor X:" $found
	"$OBJDUMP" -d -r --no-show-raw-insn "$obj" > "$work/probe.dis" || fail "cannot disassemble $obj"
	found="$(trapping "$obj" | tr '\n' ' ')"
	[ "$found" = "own nonos_dev_probe_local_sign own nonos_dev_probe_tool_form " ] ||
		fail "$obj must trap in exactly $PROBE_NAMES; it traps in:" $found
}

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The cases of --dev (dev.sh), sourced by refuses.sh: each shape of
# probe_cases.c is made the probe of a NONOS_MUSL of its own, beside the
# library of $musl, and a program that calls both probe names is checked
# against it. The probe itself is taken with --dev and refused without it;
# a copy built with another argument is refused as its own; a probe that
# reads data, one that traps through a static helper and one with a local
# symbol are refused; traps.c is refused with --dev, every function.
probe() {
	"$cc" -O2 -fno-stack-protector -ffunction-sections -Wno-unused-command-line-argument \
		-DCASE="$2" "${@:3}" -x c -c "$PARTS/probe_cases.c" -o "$work/$1.o"
}
# shaped NAME CASE: $work/NAME, a NONOS_MUSL with that probe, and
# $work/NAME.elf, a program that calls it.
shaped() {
	probe "$1" "$2"
	mkdir -p "$work/$1/dev"
	ln -s "$(cd "$musl" && pwd)/sysroot" "$work/$1/sysroot"
	cp "$work/$1.o" "$work/$1/dev/nonos_dev_probe.o"
	"$cc" "$work/main.o" "$work/$1.o" -o "$work/$1.elf"
}
probe main MAIN
shaped good PROBE
NONOS_NATIVE_PROVED=1 bash "$0" program "$arch" "$work/good.elf" "$work/good" --dev > /dev/null 2> "$work/refusal" ||
	{ cat "$work/refusal" >&2; fail "the probe was refused with --dev"; }
own="traps into the kernel itself.* nonos_dev_probe_tool_form( |\$)"
refused "the probe without --dev" "program $arch $work/good.elf $work/good" "$own"
probe other PROBE -DARG=1
"$cc" "$work/main.o" "$work/other.o" -o "$work/other.elf"
refused "a copy with another argument" "program $arch $work/other.elf $work/good --dev" "$own"
shaped rodata RODATA
refused "a probe that reads data" "program $arch $work/rodata.elf $work/rodata --dev" "holds relocations.*nonos_dev_probe_tool_form"
shaped helper HELPER
refused "a static trapping helper" "program $arch $work/helper.elf $work/helper --dev" "nonos_dev_probe.o (must|holds)"
shaped local LOCAL
refused "a local symbol" "program $arch $work/local.elf $work/local --dev" "must define exactly.*probe_mark"
refused "traps.c with --dev" "program $arch $work/traps.elf $work/good --dev" "${every[@]}"
dev_cases=5

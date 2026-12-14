# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The cases of --dev (dev.sh), sourced by refuses.sh: each shape of
# probe_cases.c is made the probe of a NONOS_MUSL of its own, beside the
# library of $musl, and a program that calls both probe names is checked
# against it. The probe itself is taken with --dev and refused without it;
# any third word but --dev is usage; a copy built with another argument is
# refused as its own; a probe that reads data, one that traps through a
# static helper, one with a local symbol, one that does not trap in both,
# one built without -ffunction-sections, one with the stack protector and
# one built for the other machine are refused; traps.c is refused with
# --dev, every function.
probe() {
	"$cc" -O2 -fno-stack-protector -ffunction-sections -Wno-unused-command-line-argument \
		-DCASE="$2" "${@:3}" -x c -c "$PARTS/probe_cases.c" -o "$work/$1.o"
}
# shaped NAME CASE [FLAGS...]: $work/NAME, a NONOS_MUSL with that probe,
# and $work/NAME.elf, a program that calls it.
shaped() {
	probe "$@"
	mkdir -p "$work/$1/dev"
	ln -s "$(cd "$musl" && pwd)/sysroot" "$work/$1/sysroot"
	cp "$work/$1.o" "$work/$1/dev/nonos_dev_probe.o"
	"$cc" "$work/main.o" "$work/$1.o" -o "$work/$1.elf"
}
probe main MAIN
shaped good PROBE
NONOS_NATIVE_PROVED=1 bash "$0" program "$arch" "$work/good.elf" "$work/good" --dev > /dev/null 2> "$work/refusal" ||
	{ cat "$work/refusal" >&2; fail "the probe was refused with --dev"; }
# Only the word --dev widens the check: any other third word is usage.
for word in --devx --release dev; do
	status=0
	NONOS_NATIVE_PROVED=1 bash "$0" program "$arch" "$work/good.elf" "$work/good" "$word" > "$work/word" 2>&1 || status=$?
	[ "$status" = 2 ] && ! grep -q "development probe" "$work/word" ||
		{ cat "$work/word" >&2; fail "a third word $word was taken (exit $status), not refused as usage"; }
done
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
shaped notrap NOTRAP
refused "a probe that does not trap" "program $arch $work/notrap.elf $work/notrap --dev" "must trap in exactly"
shaped sections PROBE -fno-function-sections
refused "a probe in one section" "program $arch $work/sections.elf $work/sections --dev" "no section of its own"
shaped guard PROBE -fstack-protector-all
refused "a probe with the stack protector" "program $arch $work/guard.elf $work/guard --dev" "holds relocations"
# The probe for the other machine, beside the program of this one.
other=aarch64; [ "$arch" = x86_64 ] || other=x86_64
mkdir -p "$work/machine/dev"
ln -s "$(cd "$musl" && pwd)/sysroot" "$work/machine/sysroot"
clang --target="$other-unknown-linux-musl" -O2 -fno-stack-protector -ffunction-sections -DCASE=PROBE \
	-x c -c "$PARTS/probe_cases.c" -o "$work/machine/dev/nonos_dev_probe.o"
refused "a probe of the other machine" "program $arch $work/good.elf $work/machine --dev" "nonos_dev_probe.o is not built for $arch"
refused "traps.c with --dev" "program $arch $work/traps.elf $work/good --dev" "${every[@]}"
dev_cases=9

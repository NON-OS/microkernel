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
# static helper, one with a local symbol, one run by .init_array, one
# with a section of no use, one with a section written and run, one whose
# section names hold a space, one named with a space at its end, one named
# by two words of the list, one that does not trap in both,
# one built without -ffunction-sections, one with the stack protector and
# one built for the other machine are refused; traps.c is refused with
# --dev, every function.
probe() {
	"$cc" -O2 -fno-stack-protector -ffunction-sections -ffreestanding -Wno-unused-command-line-argument \
		-DCASE="$2" "${@:3}" -x c -c "$PARTS/probe_cases.c" -o "$work/$1.o"
}
# shaped NAME CASE [FLAGS...]: $work/NAME, a NONOS_MUSL with that probe,
# and $work/NAME/bin/cc-test, a program that calls it.
shaped() {
	probe "$@"
	mkdir -p "$work/$1/dev" "$work/$1/bin"
	ln -s "$(cd "$musl" && pwd)/sysroot" "$work/$1/sysroot"
	cp "$work/$1.o" "$work/$1/dev/nonos_dev_probe.o"
	"$cc" "$work/main.o" "$work/$1.o" -o "$work/$1/bin/cc-test"
}
probe main MAIN
shaped good PROBE
NONOS_NATIVE_PROVED=1 bash "$0" program "$arch" "$work/good/bin/cc-test" "$work/good" --dev > /dev/null 2> "$work/refusal" ||
	{ cat "$work/refusal" >&2; fail "the probe was refused with --dev"; }
# --dev holds cc-test alone: the same program under another name is refused.
cp "$work/good/bin/cc-test" "$work/good/bin/clang"
refused "--dev on another program" "program $arch $work/good/bin/clang $work/good --dev" "is for cc-test alone"
# Only the word --dev widens the check: any other third word is usage.
for word in --devx --release dev; do
	status=0
	NONOS_NATIVE_PROVED=1 bash "$0" program "$arch" "$work/good/bin/cc-test" "$work/good" "$word" > "$work/word" 2>&1 || status=$?
	[ "$status" = 2 ] && ! grep -q "development probe" "$work/word" ||
		{ cat "$work/word" >&2; fail "a third word $word was taken (exit $status), not refused as usage"; }
done
own="traps into the kernel itself.* nonos_dev_probe_tool_form( |\$)"
refused "the probe without --dev" "program $arch $work/good/bin/cc-test $work/good" "$own"
probe other PROBE -DARG=1
mkdir -p "$work/other/bin"
"$cc" "$work/main.o" "$work/other.o" -o "$work/other/bin/cc-test"
refused "a copy with another argument" "program $arch $work/other/bin/cc-test $work/good --dev" "$own"
shaped rodata RODATA
refused "a probe that reads data" "program $arch $work/rodata/bin/cc-test $work/rodata --dev" "holds relocations.*nonos_dev_probe_tool_form"
shaped helper HELPER
refused "a static trapping helper" "program $arch $work/helper/bin/cc-test $work/helper --dev" "nonos_dev_probe.o (must|holds)"
shaped local LOCAL
refused "a local symbol" "program $arch $work/local/bin/cc-test $work/local --dev" "must define exactly.*probe_mark"
shaped ctor CTOR
refused "a probe run by .init_array" "program $arch $work/ctor/bin/cc-test $work/ctor --dev" "holds relocations.*init_array"
shaped extra EXTRA
refused "a section of no use" "program $arch $work/extra/bin/cc-test $work/extra --dev" "no use for: '\.probe_extra'\$"
shaped wx WX
refused "a section written and run" "program $arch $work/wx/bin/cc-test $work/wx --dev" \
	"wrong flags.* \.text\.nonos_dev_probe_tool_form\(WAX\) " "wrong flags.* \.comment\(WAX\)\$"
shaped spaced SPACED
refused "a section name with a space" "program $arch $work/spaced/bin/cc-test $work/spaced --dev" \
	"no use for: .*'\.comment x'"
shaped trimmed TRIMMED
refused "a section name that ends in a space" "program $arch $work/trimmed/bin/cc-test $work/trimmed --dev" \
	"no use for: '\.comment '\$"
shaped joined JOINED
refused "a section name of two listed words" "program $arch $work/joined/bin/cc-test $work/joined --dev" \
	"no use for: '\.comment \.note\.GNU-stack'\$"
shaped notrap NOTRAP
refused "a probe that does not trap" "program $arch $work/notrap/bin/cc-test $work/notrap --dev" "must trap in exactly"
shaped sections PROBE -fno-function-sections
refused "a probe in one section" "program $arch $work/sections/bin/cc-test $work/sections --dev" "no section of its own"
shaped guard PROBE -fstack-protector-all
refused "a probe with the stack protector" "program $arch $work/guard/bin/cc-test $work/guard --dev" "holds relocations"
# The probe for the other machine, beside the program of this one.
other=aarch64; [ "$arch" = x86_64 ] || other=x86_64
mkdir -p "$work/machine/dev"
ln -s "$(cd "$musl" && pwd)/sysroot" "$work/machine/sysroot"
clang --target="$other-unknown-linux-musl" -O2 -fno-stack-protector -ffunction-sections -DCASE=PROBE \
	-x c -c "$PARTS/probe_cases.c" -o "$work/machine/dev/nonos_dev_probe.o"
refused "a probe of the other machine" "program $arch $work/good/bin/cc-test $work/machine --dev" "nonos_dev_probe.o is not built for $arch"
mkdir -p "$work/traps/bin" && cp "$work/traps.elf" "$work/traps/bin/cc-test"
refused "traps.c with --dev" "program $arch $work/traps/bin/cc-test $work/good --dev" "${every[@]}"
dev_cases=16

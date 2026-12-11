#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Cold boot to the desktop, measured: N fresh boots of the sealed image under
# QEMU for each memory size, each timed two ways.
#
#   kernel  the splash "[SPLASH] stepped aside at <ms>: the desktop is
#           up", read off the uptime clock of the kernel: kernel start to desktop.
#   wall    launch of `nix run .#qemu` to that line: adds firmware, the
#           loader and the start of QEMU, so it is the figure a person waits.
#
# A run whose splash says "the dwell ran out", or that shows no such line
# within --timeout seconds, counts as failed and is left out of the figures.
#
#   tools/boot-time.sh [--runs N] [--mem "2G 4G"] [--smp N] [--image IMG]
#                      [--timeout S] [--out DIR]
#
# Prints one line per run and, per memory size, the median, least and most of
# each figure; writes every run to DIR/boot-time.csv. Needs the image sealed
# (make, then the seal) and KVM for figures worth recording; under TCG the
# script runs and says so in each line.
set -euo pipefail

runs=5 mems="2G 4G" smp=4 image="" timeout=900 out="target/boot-time"
while [ $# -gt 0 ]; do
	case "$1" in
	--runs) runs="$2"; shift 2 ;;
	--mem) mems="$2"; shift 2 ;;
	--smp) smp="$2"; shift 2 ;;
	--image) image="$2"; shift 2 ;;
	--timeout) timeout="$2"; shift 2 ;;
	--out) out="$2"; shift 2 ;;
	*) echo "boot-time: unknown argument $1" >&2; exit 2 ;;
	esac
done
cd "$(git rev-parse --show-toplevel)"
mkdir -p "$out"
csv="$out/boot-time.csv"
accel=$([ -w /dev/kvm ] && echo kvm || echo tcg)
echo "mem,run,accel,result,kernel_ms,wall_ms" > "$csv"

one() { # MEM RUN: one fresh boot, its row appended to the CSV
	local mem="$1" run="$2" log="$out/boot-$1-$2.serial.log"
	rm -f "$log"
	local args=(--fresh --headless --smp "$smp" --mem "$mem" --net off --serial "$log")
	[ -n "$image" ] && args+=(--image "$image")
	local start; start=$(date +%s%3N)
	setsid nix run .#qemu -- "${args[@]}" > "$out/boot-$mem-$run.qemu.log" 2>&1 &
	local pid=$! line="" waited=0
	while [ "$waited" -lt "$timeout" ]; do
		line=$(grep -a -m1 '\[SPLASH\] stepped aside at' "$log" 2>/dev/null || true)
		[ -n "$line" ] && break
		sleep 1
		waited=$((waited + 1))
	done
	local wall=$(( $(date +%s%3N) - start ))
	kill -KILL -- "-$pid" 2>/dev/null || true
	wait "$pid" 2>/dev/null || true
	local ms result
	ms=$(sed -n 's/.*stepped aside at \([0-9]*\) ms.*/\1/p' <<< "$line")
	if [ -z "$line" ]; then result="no-desktop" ms="" wall=""
	elif grep -q "the desktop is up" <<< "$line"; then result="ok"
	else result="dwell-ran-out" ms="" wall=""
	fi
	echo "$mem,$run,$accel,$result,$ms,$wall" >> "$csv"
	echo "boot-time: $mem run $run ($accel): $result kernel=${ms:-?} ms wall=${wall:-?} ms"
}

for mem in $mems; do
	for run in $(seq 1 "$runs"); do
		one "$mem" "$run"
	done
done

summary() { # MEM COLUMN NAME: median, least and most of one figure
	sort -n | awk -v mem="$1" -v name="$3" '
		{ v[NR] = $1 }
		END {
			if (NR == 0) { printf "boot-time: %s %s: no run reached the desktop\n", mem, name; exit }
			med = (NR % 2) ? v[(NR + 1) / 2] : (v[NR / 2] + v[NR / 2 + 1]) / 2
			printf "boot-time: %s %s: median %d ms, least %d, most %d, over %d runs\n", mem, name, med, v[1], v[NR], NR
		}'
}
for mem in $mems; do
	awk -F, -v m="$mem" '$1 == m && $4 == "ok" { print $5 }' "$csv" | summary "$mem" 5 kernel
	awk -F, -v m="$mem" '$1 == m && $4 == "ok" { print $6 }' "$csv" | summary "$mem" 6 wall
done
echo "boot-time: every run in $csv"

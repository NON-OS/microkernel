#!/bin/sh
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License

# Runs the Linux side of the latency rows on the machine it is started on and
# writes one result directory: the host description, the build line and one
# probe line per repetition. The NONOS side comes from the terminal `bench`
# builtin on the same machine; reduce.py reads both.
set -eu

out=${1:?usage: run_linux.sh <out-dir> [repetitions] [cpu] [peer-cpu]}
reps=${2:-10}
cpu=${3:-2}
peer=${4:-3}
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out"

{
    echo "kernel $(uname -r)"
    echo "machine $(uname -m)"
    grep -m1 'model name' /proc/cpuinfo
    grep -m1 'microcode' /proc/cpuinfo || true
    echo "governor $(cat /sys/devices/system/cpu/cpu"$cpu"/cpufreq/scaling_governor 2>/dev/null || echo none)"
    echo "cc $(cc --version | head -1)"
    echo "cpu $cpu peer $peer reps $reps"
} > "$out/host.txt"

cc -O2 -Wall -Wextra -Werror -pthread -o "$out/linux_lat" "$here/linux_lat.c"
sha256sum "$here/linux_lat.c" "$out/linux_lat" > "$out/build.sha256"

: > "$out/linux.txt"
i=0
while [ "$i" -lt "$reps" ]; do
    "$out/linux_lat" syscall 1000000 "$cpu" "$peer" >> "$out/linux.txt"
    "$out/linux_lat" pipe 100000 "$cpu" "$cpu" >> "$out/linux.txt"
    "$out/linux_lat" switch 100000 "$cpu" "$peer" >> "$out/linux.txt"
    i=$((i + 1))
done
cat "$out/linux.txt"

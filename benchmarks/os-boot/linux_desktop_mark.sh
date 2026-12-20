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

# Runs inside the Linux guest of O-K6, started by its desktop session, so the
# comparison reads both kernels the same way: one serial line marks the
# session up (city_time.py --mark city-session-up), and 60 s later one line
# gives memory in use, MemTotal less MemFree, in KiB, the figure the NONOS
# Terminal panel shows as total less free.
set -eu
port=${1:-/dev/ttyS0}
settle=${2:-60}
[ -w "$port" ] || { echo "linux_desktop_mark: cannot write $port" >&2; exit 2; }
echo "city-session-up kernel=$(uname -r)" >> "$port"
sleep "$settle"
awk '/^MemTotal:/ { t = $2 } /^MemFree:/ { f = $2 }
     END { if (t == "" || f == "") exit 1; printf "city-mem-in-use-kib %d total-kib %d\n", t - f, t }' \
    /proc/meminfo >> "$port"

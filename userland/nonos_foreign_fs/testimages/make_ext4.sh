#!/bin/sh
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# Remakes the ext4 test images with e2fsprogs 1.47 (mke2fs, debugfs,
# e2fsck): one with 1 KiB blocks and one with 4 KiB blocks, each holding
# the tree of tree.py and, besides it, a directory of 120 names that
# e2fsck -D indexes as an htree, and extents.bin, written by debugfs into the
# holes 40 removed files left, so its extent tree needs a second level.
# Needs no root. Run from this directory.
set -eu
export LC_ALL=C.UTF-8
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
python3 tree.py "$work/tree"
mkdir "$work/tree/big"
for i in $(seq -w 0 119); do : > "$work/tree/big/entry_with_a_long_name_$i"; done
python3 -c 'import sys, tree; open(sys.argv[1], "wb").write(tree.stream(5, 40_000))' "$work/extents.bin"
printf 's%.0s' $(seq 1000) > "$work/small.bin"
for bs in 1024 4096; do
    img="$work/ext4.img"
    rm -f "$img"
    truncate -s 16M "$img"
    mke2fs -q -t ext4 -b "$bs" -L NONOSE4 -U 4e4f4e4f-0000-4000-8000-000000000001 \
        -E root_owner=0:0 -d "$work/tree" "$img"
    for i in $(seq -w 0 79); do echo "write $work/small.bin /s$i"; done | debugfs -w "$img" >/dev/null 2>&1
    for i in $(seq -w 0 2 79); do echo "rm /s$i"; done | debugfs -w "$img" >/dev/null 2>&1
    echo "write $work/extents.bin /extents.bin" | debugfs -w "$img" >/dev/null 2>&1
    e2fsck -fyD "$img" >/dev/null 2>&1 || [ $? -le 1 ]
    e2fsck -fn "$img" >/dev/null 2>&1
    debugfs -R "stat /extents.bin" "$img" 2>/dev/null | grep -q ETB0 || { echo "ext4 $bs: extents.bin has one level" >&2; exit 1; }
    debugfs -R "htree /big" "$img" 2>/dev/null | grep -q 'Root node dump' || { echo "ext4 $bs: /big has no index" >&2; exit 1; }
    python3 sparse.py "$img" "ext4_$((bs / 1024))k.sparse"
done

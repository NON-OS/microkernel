#!/bin/sh
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# Remakes the FAT test images with the Linux tools (dosfstools 4, mtools 4):
# one image per FAT width, the same tree on each, then keeps only their
# non-zero sectors (sparse.py). Run from this directory.
set -eu
# mtools turns names into UTF-16 by the locale; without UTF-8 it stores
# each byte of a name as a character of its own.
export LC_ALL=C.UTF-8
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
python3 tree.py "$work/tree"
for kind in 12:4 16:20 32:40; do
    bits=${kind%%:*}
    mib=${kind##*:}
    img="$work/fat$bits.img"
    truncate -s "${mib}M" "$img"
    mkfs.vfat -F "$bits" -i 4e4f4e4f -n "NONOS$bits" "$img" >/dev/null
    export MTOOLS_SKIP_CHECK=1
    mcopy -i "$img" "$work/tree/hello.txt" "$work/tree/empty.txt" "$work/tree/lower.txt" ::/
    mcopy -i "$img" "$work/tree/Long File Name With Spaces.txt" ::/
    mcopy -i "$img" "$work/tree/Ünïcödé €.txt" ::/
    mmd -i "$img" ::/Dir ::/Dir/Sub ::/many
    mcopy -i "$img" "$work/tree/Dir/Sub/deep.bin" ::/Dir/Sub/
    mcopy -i "$img" "$work/tree/many/"* ::/many/
    # A file written after a hole was made, so its chain is not one run.
    mcopy -i "$img" "$work/tree/gap_a.bin" "$work/tree/gap_b.bin" ::/
    mdel -i "$img" ::/gap_a.bin
    # FAT32 keeps a hint of the next free cluster (FSInfo, sector 1, byte
    # 492) that would put the new file past the hole; 0xFFFFFFFF means none.
    if [ "$bits" = 32 ]; then
        printf '\377\377\377\377' | dd of="$img" bs=1 seek=1004 conv=notrunc status=none
    fi
    mcopy -i "$img" "$work/tree/frag.bin" ::/
    fsck.fat -n "$img" >/dev/null
    mshowfat -i "$img" ::/frag.bin | grep -q '> <' || { echo "fat$bits: frag.bin in one run" >&2; exit 1; }
    python3 sparse.py "$img" "fat$bits.sparse"
    file -b "$img" | sed "s/^/fat$bits: /" >&2
done

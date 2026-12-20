#!/bin/sh
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# Remakes the partitioned test drives with the Linux tools (util-linux
# sfdisk, gdisk sgdisk, dosfstools, mtools): an MBR drive with one FAT32
# partition, and a GPT drive with a FAT16 and a FAT12 partition. Each holds
# hello.txt and Dir/Sub/deep.bin of tree.py. Run from this directory.
set -eu
export LC_ALL=C.UTF-8 MTOOLS_SKIP_CHECK=1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
python3 tree.py "$work/tree"

fill() {
    mcopy -i "$1" "$work/tree/hello.txt" ::/
    mmd -i "$1" ::/Dir ::/Dir/Sub
    mcopy -i "$1" "$work/tree/Dir/Sub/deep.bin" ::/Dir/Sub/
}

# MBR: one FAT32 partition, type 0x0C, from sector 2048 for 80000 sectors.
img="$work/mbr.img"
truncate -s 48M "$img"
echo 'start=2048, size=80000, type=c' | sfdisk -q "$img"
mkfs.vfat -F 32 --offset 2048 -i 4e4f4e01 "$img" 40000 >/dev/null 2>&1
fill "$img@@1048576"
python3 sparse.py "$img" mbr_fat32.sparse

# GPT: FAT16 in entry 0 (sectors 2048..43007), FAT12 in entry 1 after it.
img="$work/gpt.img"
truncate -s 32M "$img"
sgdisk -o -n 1:2048:43007 -t 1:0700 -n 2:43008:51199 -t 2:0700 "$img" >/dev/null
mkfs.vfat -F 16 --offset 2048 -i 4e4f4e02 "$img" 20480 >/dev/null 2>&1
mkfs.vfat -F 12 --offset 43008 -i 4e4f4e03 "$img" 4096 >/dev/null 2>&1
fill "$img@@$((2048 * 512))"
fill "$img@@$((43008 * 512))"
sfdisk -l "$img" | grep -q "Disklabel type: gpt" || { echo "gpt.img: no GPT" >&2; exit 1; }
python3 sparse.py "$img" gpt_fat16_fat12.sparse

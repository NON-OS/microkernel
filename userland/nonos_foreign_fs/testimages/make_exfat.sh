#!/bin/sh
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# Remakes the exFAT test image with the Linux tools: mkfs.exfat (exfatprogs
# 1.2) formats it, and the tree of tree.py is copied in through exfat-fuse
# 1.4 on a loop device, so it needs root, a free loop device and /dev/fuse.
# gap_a.bin is removed after gap_b.bin is written, so frag.bin reuses the
# hole. Run from this directory.
set -eu
export LC_ALL=C.UTF-8
work=$(mktemp -d)
mnt="$work/mnt"
img="$work/exfat.img"
dev=
cleanup() {
    if mountpoint -q "$mnt"; then fusermount3 -u "$mnt" || umount "$mnt"; fi
    if [ -n "$dev" ]; then losetup -d "$dev"; fi
    rm -rf "$work"
}
trap cleanup EXIT
python3 tree.py "$work/tree"
mkdir "$mnt"
truncate -s 24M "$img"
mkfs.exfat -c 4K -L NONOSX "$img" >/dev/null
dev=$(losetup -f --show "$img")
mount.exfat-fuse "$dev" "$mnt" >/dev/null
cd "$work/tree"
cp hello.txt empty.txt lower.txt "Long File Name With Spaces.txt" "Ünïcödé €.txt" "$mnt/"
mkdir -p "$mnt/Dir/Sub" "$mnt/many"
cp Dir/Sub/deep.bin "$mnt/Dir/Sub/"
cp many/* "$mnt/many/"
cp gap_a.bin gap_b.bin "$mnt/"
sync
rm "$mnt/gap_a.bin"
cp frag.bin "$mnt/"
cd - >/dev/null
sync
fusermount3 -u "$mnt"
losetup -d "$dev"
dev=
fsck.exfat -n "$img" >/dev/null
python3 sparse.py "$img" exfat.sparse

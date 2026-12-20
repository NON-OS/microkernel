#!/bin/sh
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# Remakes the NTFS test image with the Linux tools: mkntfs (ntfs-3g 2022)
# formats it, and the tree of tree.py is copied in through ntfs-3g on a
# loop device, so it needs root, a free loop device and /dev/fuse.
# gap_a.bin is removed after gap_b.bin is written, so frag.bin reuses the
# hole, and the 40 names of many/ need index records beside the index root.
# Run from this directory.
set -eu
export LC_ALL=C.UTF-8
work=$(mktemp -d)
mnt="$work/mnt"
img="$work/ntfs.img"
dev=
cleanup() {
    if mountpoint -q "$mnt"; then fusermount3 -u "$mnt" || umount "$mnt"; fi
    if [ -n "$dev" ]; then losetup -d "$dev"; fi
    rm -rf "$work"
}
trap cleanup EXIT
python3 tree.py "$work/tree"
mkdir "$mnt"
truncate -s 16M "$img"
mkntfs -q -F -f -c 4096 -L NONOSNT "$img" >/dev/null 2>&1
dev=$(losetup -f --show "$img")
ntfs-3g "$dev" "$mnt"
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
ntfsfix -n "$img" >/dev/null
python3 sparse.py "$img" ntfs.sparse

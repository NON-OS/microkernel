# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# An image as its non-zero 512-byte sectors: a header (magic, sector count),
# then each such sector as its number and its bytes. The tests rebuild the
# image from it (tests/common/sparse.rs); a mostly empty volume of 40 MiB is
# kept in a few hundred KiB, and no compression crate is needed.
import struct
import sys

MAGIC = b"NSPARSE1"


def main(src, dst):
    with open(src, "rb") as f:
        data = f.read()
    sectors = len(data) // 512
    out = bytearray(MAGIC + struct.pack("<Q", sectors))
    for i in range(sectors):
        s = data[i * 512:(i + 1) * 512]
        if any(s):
            out += struct.pack("<Q", i) + s
    with open(dst, "wb") as f:
        f.write(out)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])

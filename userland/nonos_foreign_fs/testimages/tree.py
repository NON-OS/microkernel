# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# The tree every test image holds, the same bytes on every run: names the
# tests ask for and contents they can recompute (tests/common/tree.rs).
import os
import sys


def stream(seed, n):
    """xorshift64 bytes, as tests/common/tree.rs makes them."""
    x = seed
    out = bytearray()
    while len(out) < n:
        x ^= (x << 13) & 0xFFFFFFFFFFFFFFFF
        x ^= x >> 7
        x ^= (x << 17) & 0xFFFFFFFFFFFFFFFF
        out.append(x & 0xFF)
    return bytes(out)


def main(root):
    files = {
        "hello.txt": b"hello from a FAT volume\n",
        "empty.txt": b"",
        "lower.txt": b"a short name in lower case\n",
        "Long File Name With Spaces.txt": b"long names come in pieces\n",
        "Ünïcödé €.txt": "names past ASCII: Ünïcödé €\n".encode(),
        "Dir/Sub/deep.bin": stream(1, 30_000),
        "gap_a.bin": stream(2, 9_000),
        "gap_b.bin": stream(3, 3_000),
        "frag.bin": stream(4, 20_000),
    }
    for i in range(40):
        files[f"many/file{i:02}.txt"] = f"file {i} of many\n".encode()
    for name, data in files.items():
        path = os.path.join(root, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as f:
            f.write(data)


if __name__ == "__main__":
    main(sys.argv[1])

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
# along with this program. If not, see <https://www.gnu.org/licenses/>.

"""Seed crypto_calls with streams of the generator tests/drawn.rs draws from
(xorshift64*), of lengths from 3 KiB to 11 KiB: the target draws its calls
from the first 2 KiB of an input and its window of user pages from the rest,
which a fuzzer reaches slowly from nothing. Any other target is left as it
is."""

import argparse
import pathlib

MASK = (1 << 64) - 1


def stream(seed, length):
    x = seed | 1
    out = bytearray()
    for _ in range(length):
        x ^= x >> 12
        x ^= (x << 25) & MASK
        x ^= x >> 27
        out.append(((x * 0x2545_F491_4F6C_DD1D) & MASK) >> 56)
    return bytes(out)


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--out", required=True, help="corpus/<target>")
    out = pathlib.Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    if out.name != "crypto_calls":
        print(f"no seeds for {out.name}")
        return
    for seed in range(64):
        (out / f"stream-{seed:02}").write_bytes(stream(seed, 3072 + 128 * seed))
    print(f"wrote 64 seeds for crypto_calls to {out}")


if __name__ == "__main__":
    main()

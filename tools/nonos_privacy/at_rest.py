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
"""PV4: everything at rest encrypted; a powered-off disk image reads as noise.

Measures Shannon entropy per 4096-byte block of a raw image (LBAs inclusive,
512-byte sectors), skipping unwritten all-zero blocks and the --plain-range
LBAs, and searches the whole image for each --canary in UTF-8 and UTF-16LE.
Exit 0 pass, 1 fail, 2 the image unreadable or the ranges outside it."""

import argparse
import os
import sys

from .at_rest_scan import SECTOR, Unreadable, scan

TAG = "[pv4]"


def lba_range(text):
    try:
        a, b = (int(x, 0) for x in text.split(":"))
    except ValueError:
        raise argparse.ArgumentTypeError(f"expected A:B (inclusive LBAs), got {text!r}") from None
    if a < 0 or b < a:
        raise argparse.ArgumentTypeError(f"range {text!r} is empty or negative")
    return a, b


def lba(text):
    try:
        value = int(text, 0)
    except ValueError:
        raise argparse.ArgumentTypeError(f"expected an LBA, got {text!r}") from None
    if value < 0:
        raise argparse.ArgumentTypeError(f"LBA {text} is negative")
    return value


def canary(text):
    if not text:
        raise argparse.ArgumentTypeError("a canary cannot be empty")
    return text


def fraction(text):
    value = float(text)
    if not 0.0 <= value <= 1.0:
        raise argparse.ArgumentTypeError(f"{text} is not between 0 and 1")
    return value


def bits(text):
    value = float(text)
    if not 0.0 <= value <= 8.0:
        raise argparse.ArgumentTypeError(f"{text} is not between 0 and 8 bits/byte")
    return value


def add(subparsers):
    p = subparsers.add_parser("pv4", help=__doc__.split("\n", 1)[0], description=__doc__)
    p.add_argument("image", help="raw disk image of the powered-off machine")
    p.add_argument("--from-lba", type=lba, default=0, help="first LBA measured (default 0)")
    p.add_argument("--to-lba", type=lba, help="last LBA measured, inclusive (default: the last)")
    p.add_argument("--plain-range", type=lba_range, action="append", default=[], metavar="A:B",
                   help="inclusive LBAs plaintext by design (GPT, ESP); repeatable")
    p.add_argument("--canary", type=canary, action="append", default=[], help="text the test session wrote")
    p.add_argument("--min-bits", type=bits, default=7.5, help="a block below this is low entropy (default 7.5)")
    p.add_argument("--max-low", type=fraction, default=0.0, help="largest passing low fraction (default 0)")
    p.set_defaults(func=run)
    return p


def run(args):
    try:
        size = os.stat(args.image).st_size
        last = size // SECTOR - 1
        to_lba = last if args.to_lba is None else args.to_lba
        if last < 0 or not 0 <= args.from_lba <= to_lba <= last:
            raise Unreadable(f"LBAs {args.from_lba}..{to_lba} are not inside the image's 0..{last}")
        r = scan(args.image, args.from_lba, to_lba, args.plain_range, args.canary, args.min_bits)
    except (OSError, Unreadable) as e:
        why = f"{e.filename}: {e.strerror}" if isinstance(e, OSError) and e.filename else str(e)
        print(f"{TAG} cannot read input: {why}", file=sys.stderr)
        return 2
    for text, encoding, offset in r.canaries[:50]:
        print(f"{TAG} canary {text!r} in {encoding} at byte {offset} (LBA {offset // SECTOR})")
    if len(r.canaries) > 50:
        print(f"{TAG} ... and {len(r.canaries) - 50} more canary occurrences")
    for entropy, offset, low in r.lowest:
        mark = "LOW" if low else "ok"
        print(f"{TAG} {mark} {entropy:.3f} bits/byte at byte {offset} (LBA {offset // SECTOR})")
    share = r.low / r.measured if r.measured else 0.0
    counts = (f"LBA {args.from_lba}..{to_lba}: {r.blocks} blocks, {r.zero} zero (skipped), "
              f"{r.plain} plain by design, {r.measured} measured, {r.low} below {args.min_bits} "
              f"bits/byte ({100 * share:.2f}%), {len(r.canaries)} canary hits")
    if r.canaries or share > args.max_low or not r.measured:
        why = "nothing written in the region to measure; " if not r.measured else ""
        print(f"{TAG} FAIL {why}{counts}")
        return 1
    print(f"{TAG} PASS {counts}")
    return 0

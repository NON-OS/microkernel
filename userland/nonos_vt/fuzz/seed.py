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

"""Seed vt_escapes with the corpus the host tests read, tests/corpus/escapes.txt:
each seed whole, each cut in half, all of them in turn, and the pieces of
tests/support/huge.rs repeated. A step of vt_escapes is an op byte and the
bytes it feeds: op & 7 below 4 feeds (op >> 3) + 1 bytes; op & 7 equal to 4
reads a count and feeds the next (op >> 3) + 1 bytes count * 64 times."""

import argparse
import pathlib
import re

HERE = pathlib.Path(__file__).resolve().parent
CORPUS = HERE.parent / "tests/corpus/escapes.txt"
HUGE = HERE.parent / "tests/support/huge.rs"
SIMPLE = {"e": 0x1B, "a": 0x07, "n": 0x0A, "r": 0x0D, "t": 0x09, "s": 0x20}


def decode(line):
    """The same reading as tests/support/corpus.rs."""
    out, i = bytearray(), 0
    while i < len(line):
        c = line[i]
        if c != "\\" or i + 1 == len(line):
            out += c.encode()
            i += 1
        elif line[i + 1] == "x":
            out.append(int(line[i + 2:i + 4], 16))
            i += 4
        else:
            nxt = line[i + 1]
            out += bytes([SIMPLE[nxt]]) if nxt in SIMPLE else nxt.encode()
            i += 2
    return bytes(out)


def seeds():
    lines = CORPUS.read_text(encoding="utf-8").splitlines()
    return [decode(l) for l in lines if l and not l.startswith("#")]


def feeds(data):
    """Steps that feed `data`, at most 32 bytes a step."""
    out = bytearray()
    for i in range(0, len(data), 32):
        piece = data[i:i + 32]
        out.append((len(piece) - 1) << 3)
        out += piece
    return bytes(out)


def repeated(body, times):
    """A step that feeds `body`, at most 32 bytes, times * 64 times."""
    return bytes([((len(body) - 1) << 3) | 4, times]) + body


RUST_BYTES = re.compile(r'\(\s*"[^"]*",\s*b"((?:[^"\\]|\\.)*)",\s*b"((?:[^"\\]|\\.)*)",\s*b"((?:[^"\\]|\\.)*)"\s*\)')


def rust_bytes(text):
    return text.encode().decode("unicode_escape").encode("latin-1")


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--out", required=True, help="corpus/vt_escapes")
    out = pathlib.Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    every = seeds()
    for n, s in enumerate(every):
        (out / f"seed-{n:03}").write_bytes(feeds(s))
        (out / f"half-{n:03}").write_bytes(feeds(s[: len(s) // 2]) + feeds(b"after"))
    (out / "all").write_bytes(b"".join(feeds(s) for s in every))
    pieces = RUST_BYTES.findall(HUGE.read_text(encoding="utf-8"))
    for n, (head, body, tail) in enumerate(pieces):
        body = rust_bytes(body)[:32]
        step = feeds(rust_bytes(head)) if head else b""
        step += repeated(body, 64)
        step += feeds(rust_bytes(tail)) if tail else b""
        (out / f"huge-{n:03}").write_bytes(step)
    print(f"wrote {2 * len(every) + 1 + len(pieces)} seeds to {out}")


if __name__ == "__main__":
    main()

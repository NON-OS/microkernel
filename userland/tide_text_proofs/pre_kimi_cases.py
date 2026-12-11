#!/usr/bin/env python3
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
"""Writes src/tests/pre_kimi_cases.rs: how the `kimi-k2` pre-tokenizer
splits each case, computed apart from tide_text by a line for line
Python rendering of the handler llama.cpp runs for it
(unicode_regex_split_custom_kimi_k2 in unicode.cpp): Han runs, letter
words (letters other than Han, after at most one char that is no line
break, letter or number, then an optional contraction), numbers three at
a time, other chars after an optional space then line breaks, and the
spaces rules. Categories are those of Python Unicode 15.1, the version of
the llama.cpp tables; spaces are the White_Space set llama.cpp holds.

    python3 pre_kimi_cases.py          rewrite the cases
    python3 pre_kimi_cases.py --check  fail if they differ from what is written
"""

import sys
import unicodedata
from pathlib import Path

HERE = Path(__file__).resolve().parent
HEADER = "".join(l for l in Path(__file__).read_text().splitlines(True)[1:16]).replace("# ", "// ").replace("#\n", "//\n")
sys.path.insert(0, str(HERE))
from pre_ds3_cases import TEXTS, WHITE, rust  # noqa: E402

HAN = [(0x4E00, 0x9FFF), (0x3400, 0x4DBF), (0x20000, 0x2A6DF), (0x2A700, 0x2B73F), (0x2B740, 0x2B81F),
       (0x2B820, 0x2CEAF), (0x2CEB0, 0x2EBEF), (0xF900, 0xFAFF), (0x2F800, 0x2FA1F)]
OUT = None


def han(c):
    return c is not None and any(a <= c <= b for a, b in HAN)


class Flags:
    def __init__(self, c):
        self.any = c is not None
        cat = unicodedata.category(chr(c))[0] if c is not None else ""
        self.ws = c is not None and (c in WHITE or 0x09 <= c <= 0x0D or c == 0x20)
        self.letter, self.number = cat == "L", cat == "N"


def split(text):
    cpts = [ord(c) for c in text]
    out, n = [], len(cpts)
    get = lambda p: cpts[p] if 0 <= p < n else OUT
    flags = lambda p: Flags(get(p))
    prev = [0]

    def add(end):
        if end - prev[0] > 0:
            out.append(end - prev[0])
        prev[0] = end

    pos = 0
    while pos < n:
        cpt, f = get(pos), flags(pos)
        if han(cpt):
            while han(get(pos)):
                pos += 1
            add(pos)
            continue
        nl = cpt in (13, 10)
        lead_ok = not (nl or f.letter or f.number)
        if (f.letter and not han(cpt)) or (lead_ok and flags(pos + 1).letter and not han(get(pos + 1))):
            has_lead = False
            if lead_ok:
                has_lead, pos = True, pos + 1
            has_letters = False
            while flags(pos).letter and not han(get(pos)):
                has_letters, pos = True, pos + 1
            if has_letters or (not has_lead and flags(pos).letter and not han(get(pos))):
                if not has_letters:
                    pos += 1
                while flags(pos).letter and not han(get(pos)):
                    pos += 1
                if get(pos) == ord("'") and pos + 1 < n:
                    nxt = chr(get(pos + 1)).lower()
                    if nxt in ("s", "t", "m", "d"):
                        pos += 2
                    elif pos + 2 < n:
                        nn = chr(get(pos + 2)).lower()
                        if (nxt, nn) in (("r", "e"), ("v", "e"), ("l", "l")):
                            pos += 3
                add(pos)
                continue
            elif has_lead:
                pos -= 1
        if f.number:
            ini = pos
            while flags(pos).number:
                pos += 1
                if pos - ini >= 3:
                    add(pos)
                    ini = pos
            add(pos)
            continue
        f2 = flags(pos + 1) if cpt == 32 else f
        cond = lambda g: not (g.ws or g.letter or g.number) and g.any
        if cond(f2):
            pos += cpt == 32
            while cond(f2):
                pos += 1
                f2 = flags(pos)
            while get(pos) in (13, 10):
                pos += 1
            add(pos)
            continue
        k, last = 0, 0
        while flags(pos + k).ws:
            if get(pos + k) in (13, 10):
                last = pos + k + 1
            k += 1
        if last > 0:
            pos = last
            add(pos)
            continue
        if k > 1 and get(pos + k) is not OUT:
            pos += k - 1
            add(pos)
            continue
        if k > 0:
            pos += k
            add(pos)
            continue
        pos += 1
        add(pos)
    pieces, at = [], 0
    for m in out:
        pieces.append(text[at : at + m])
        at += m
    return pieces


KIMI = TEXTS + ["中文English混合", "I'm SHE'LL we've don'T", "é́́x ́abc", "\U00020000\U00020001 豈"]


def main():
    if unicodedata.unidata_version != "15.1.0":
        sys.exit(f"pre_kimi_cases.py: Python has Unicode {unicodedata.unidata_version}, not 15.1.0")
    rows = [f"    ({rust(t)}, &[{', '.join(rust(p) for p in split(t))}])," for t in KIMI]
    text = (
        f"{HEADER}//! How llama.cpp splits each text with its `kimi-k2` handler, as\n"
        f"//! userland/tide_text_proofs/pre_kimi_cases.py renders it: (text,\n"
        f"//! pieces). Written by that script; do not edit.\n\n"
        f"#[rustfmt::skip]\npub const CASES: &[(&str, &[&str])] = &[\n" + "\n".join(rows) + "\n];\n"
    )
    path = HERE / "src/tests/pre_kimi_cases.rs"
    if "--check" in sys.argv:
        if not path.exists() or path.read_text() != text:
            sys.exit(f"pre_kimi_cases.py: stale: {path}")
        return
    path.write_text(text)


if __name__ == "__main__":
    main()

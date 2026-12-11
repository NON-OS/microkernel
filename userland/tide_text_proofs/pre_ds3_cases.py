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
"""Writes src/tests/pre_ds3_cases.rs: how the `deepseek-v3` pre-tokenizer
splits each case, computed apart from tide_text by rendering the method of
llama.cpp in Python. llama.cpp (unicode.cpp, unicode_regex_split) collapses
the text to one char per code point (ASCII kept, a non-ASCII White_Space
char to 0x0B, else 0xD1 to 0xD5 by category N, L, P, M, S, or 0xD0), turns
each \\p{..} of a pattern into that byte beside its ASCII members, and runs
the patterns in turn with std::regex (ECMAScript), each cutting every piece
the ones before left into its matches and the text between them. The CJK
pattern names no category and runs on the code points. Python `re` has the
same leftmost, first-alternative, backtracking semantics for these
patterns; \\s is spelled as the six ASCII spaces of the C locale.

    python3 pre_ds3_cases.py          rewrite the cases
    python3 pre_ds3_cases.py --check  fail if they differ from what is written
"""

import re
import sys
import unicodedata
from pathlib import Path

HERE = Path(__file__).resolve().parent
HEADER = "".join(l for l in Path(__file__).read_text().splitlines(True)[1:16]).replace("# ", "// ").replace("#\n", "//\n")

WHITE = {0x85, 0xA0, 0x1680, 0x2028, 0x2029, 0x202F, 0x205F, 0x3000, *range(0x2000, 0x200B)}
BYTE = {"N": "\xd1", "L": "\xd2", "P": "\xd3", "M": "\xd4", "S": "\xd5"}
SP = r"[ \t\n\x0b\x0c\r]"
NUM, LET, MARK = "\xd10-9", "\xd2A-Za-z", "\xd4"
PUN = "\xd3!-#%-*,-/:-;?-@\\[-\\]_{}"
SYM = "\xd5$+<->^`|~"
PATTERNS = [
    (True, f"[{NUM}]{{1,3}}"),
    (False, "[一-龥぀-ゟ゠-ヿ]+"),
    (
        True,
        r"""[!"#$%&'()*+,\-./:;<=>?@\[\\\]^_`{|}~][A-Za-z]+"""
        + f"|[^\\r\\n{LET}{PUN}{SYM}]?[{LET}{MARK}]+"
        + f"| ?[{PUN}{SYM}]+[\\r\\n]*"
        + f"|{SP}*[\\r\\n]+|{SP}+(?![^ \\t\\n\\x0b\\x0c\\r])|{SP}+",
    ),
]


def collapse(text):
    out = []
    for c in text:
        if ord(c) < 128:
            out.append(c)
        elif ord(c) in WHITE:
            out.append("\x0b")
        else:
            out.append(BYTE.get(unicodedata.category(c)[0], "\xd0"))
    return "".join(out)


def wide(text):
    return "".join("\x0b" if ord(c) in WHITE else c for c in text)


def split(text):
    offsets = [len(text)]
    for collapsed, pattern in PATTERNS:
        subject, expr, out, start = collapse(text) if collapsed else wide(text), re.compile(pattern), [], 0
        for offset in offsets:
            at = 0
            for m in expr.finditer(subject[start : start + offset]):
                if m.start() > at:
                    out.append(m.start() - at)
                out.append(m.end() - m.start())
                at = m.end()
            if at < offset:
                out.append(offset - at)
            start += offset
        offsets = out
    pieces, at = [], 0
    for n in offsets:
        pieces.append(text[at : at + n])
        at += n
    return pieces


TEXTS = [
    "Hello, world!",
    "User: Write a C function.\n\nAssistant:",
    "x = 12345678 + 67;",
    "  trailing   ",
    "a\r\nb\rc",
    "line one\n\n  indented\n",
    "Ωμέγα Жук café café",
    "日本語のテキスト、中文。",
    "한국어 문장",
    "full　width！ＡＺ",
    "‘quoted’ “yes”",
    "g  h",
    "nbsp $x",
    "next\u0085line",
    "١٢٣٤ ½Ⅷ",
    "emoji \U0001f44d ok",
    "Kelvin K and Ω",
    "it's 'quoted' .NET #include <stdio.h>",
    "fn main() { println!(\"{}\", a_b); }",
    "$100 + 5% = €105\n",
    "हिन्दी العربية",
    "tab\tand\x0bvertical\x0cfeed",
    "a​b‍c­x",
    "①② ²³ x²",
    "...!!!\n\n???",
    " \n \n",
]


def rust(s):
    return '"' + "".join(c if 32 <= ord(c) < 127 and c not in '"\\' else f"\\u{{{ord(c):x}}}" for c in s) + '"'


def main():
    if unicodedata.unidata_version != "15.1.0":
        sys.exit(f"pre_ds3_cases.py: Python has Unicode {unicodedata.unidata_version}, not 15.1.0")
    rows = [f"    ({rust(t)}, &[{', '.join(rust(p) for p in split(t))}])," for t in TEXTS]
    text = (
        f"{HEADER}//! How llama.cpp splits each text with the `deepseek-v3` patterns, as\n"
        f"//! userland/tide_text_proofs/pre_ds3_cases.py renders its method: (text,\n"
        f"//! pieces). Written by that script; do not edit.\n\n"
        f"#[rustfmt::skip]\npub const CASES: &[(&str, &[&str])] = &[\n" + "\n".join(rows) + "\n];\n"
    )
    path = HERE / "src/tests/pre_ds3_cases.rs"
    if "--check" in sys.argv:
        if not path.exists() or path.read_text() != text:
            sys.exit(f"pre_ds3_cases.py: stale: {path}")
        return
    path.write_text(text)


if __name__ == "__main__":
    main()

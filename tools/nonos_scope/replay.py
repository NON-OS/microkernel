# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""llvm-objdump for the programs the tests make, where the pinned one is not
installed: recorded.txt holds what it printed for each of their instructions.
Bytes with no recording are refused, never guessed."""

import os
import re
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
LINE = re.compile(r"^\s*([0-9a-f]+): ((?:[0-9a-f]{2} )*[0-9a-f]{2})\s")
FILL = 0xCC                     # what lies between the functions of a made program


def recorded():
    """{address: [(bytes, line)]}"""
    out = {}
    for line in (HERE / "recorded.txt").read_text(encoding="utf-8").splitlines():
        m = LINE.match(line)
        out.setdefault(int(m.group(1), 16), []).append((bytes.fromhex(m.group(2)), line))
    return out


def lines(code, base):
    """The lines llvm-objdump prints for `code` at `base`; ValueError where none was recorded."""
    table, at, out = recorded(), 0, []
    while at < len(code):
        if code[at] == FILL:
            out.append(f"{base + at:8x}: cc                           \tint3")
            at += 1
            continue
        for raw, line in table.get(base + at, ()):
            if code.startswith(raw, at):
                out.append(line)
                at += len(raw)
                break
        else:
            raise ValueError(f"no recording of the bytes at {base + at:#x}")
    return out


def main(path):
    from nonos_scope.test_listing import TEXT, text
    code = Path(path).read_bytes()[0x1000:0x1000 + len(text())]
    try:
        print("\n".join(lines(code, TEXT)))
    except ValueError as e:
        print(f"replay: {e}", file=sys.stderr)
        return 1
    return 0


def tool():
    """A file that runs as llvm-objdump does and prints the recording."""
    path = Path(tempfile.mkdtemp()) / "llvm-objdump"
    path.write_text(f"#!{sys.executable}\nimport sys\nsys.path.insert(0, {str(HERE.parent)!r})\n"
                    "from nonos_scope.replay import main\nsys.exit(main(sys.argv[-1]))\n", encoding="utf-8")
    os.chmod(path, 0o755)
    return str(path)

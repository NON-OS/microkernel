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
"""The ring 0 budget of a change: per module, the code lines of the kernel
sources it touches, at the base and at HEAD.

It reads git alone, so the gate runs it on every change without building a
kernel. That makes it a count of `src/` source, every architecture and
feature included, not of what a profile compiles: `measure` and `report`
are the exact numbers. A change that grows ring 0 is reported; with
`block` it also fails, which the gate turns on once the report has held
on main."""

import subprocess
import sys
from pathlib import Path

from .report import module_of

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "ratchets"))
from ring0 import code_line_numbers  # noqa: E402


class Text:
    """A file read from git, in the shape `code_line_numbers` reads."""

    def __init__(self, text):
        self.text = text

    def read_text(self, errors=None):
        return self.text


def lines_at(root, rev, path):
    """Code lines of `path` at `rev`, 0 where it does not exist."""
    done = subprocess.run(["git", "show", f"{rev}:{path}"], cwd=root, capture_output=True)
    if done.returncode:
        return 0
    return len(code_line_numbers(Text(done.stdout.decode(errors="replace"))))


def changed(root, base):
    # --no-renames: a moved file is a deletion at its old path and an
    # addition at its new one, so both sides of the move are counted.
    out = subprocess.run(["git", "diff", "--no-renames", "--name-only", f"{base}...HEAD", "--", "src"],
                         cwd=root, capture_output=True, text=True, check=True).stdout
    return [p for p in out.split() if p.endswith(".rs")]


def deltas(root, base, head="HEAD"):
    """{module: (lines at base, lines at head)} over the files changed."""
    merge = subprocess.run(["git", "merge-base", base, head], cwd=root, capture_output=True,
                           text=True, check=True).stdout.strip()
    out = {}
    for path in changed(root, base):
        mod = module_of(Path(path).relative_to("src"))
        was, now = out.get(mod, (0, 0))
        out[mod] = (was + lines_at(root, merge, path), now + lines_at(root, head, path))
    return out


def run(root, base, block):
    rows = deltas(root, base)
    grown = 0
    for mod, (was, now) in sorted(rows.items(), key=lambda kv: kv[1][0] - kv[1][1]):
        if now != was:
            print(f"ring 0 {mod}: {was} -> {now} ({now - was:+d} code lines)")
        grown += now - was
    print(f"ring 0 source, the files this change touches: {grown:+d} code lines")
    if grown > 0:
        print("ring 0 grew; say why in the commit body or take the lines out")
        return 1 if block else 0
    return 0

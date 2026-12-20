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
"""The rows of the release table and their status, read from its pages.

A table is any Markdown table whose header has a Row column and a Status
column; the columns are found by name, since the pages differ in layout. A
row named on two pages counts once, and counts as passed only when every
page says passed, so a summary page can never pass a row its own page holds
open. A row is passed only by the word passed at the start of its status:
"passed in part" and the like are not passed."""

import glob
import os
import re

PAGES = ("docs/release/0.9.4-gates*.md", "docs/release/0.9.4/*.md")


def cells(line):
    return [c.strip() for c in line.strip().strip("|").split("|")]


def rows_of(text):
    """(row id, status) for every row of every table in text."""
    out, cols = [], None
    for line in text.splitlines():
        if not line.lstrip().startswith("|"):
            cols = None
            continue
        c = cells(line)
        low = [x.lower() for x in c]
        if "row" in low and "status" in low:
            cols = (low.index("row"), low.index("status"))
        elif cols and not set(line.replace("|", "").strip()) <= set("-: "):
            if len(c) > max(cols) and c[cols[0]]:
                out.append((c[cols[0]], c[cols[1]]))
    return out


def passed(status):
    return re.match(r"passed\b(?! in part)", status.strip().lower()) is not None


def read(root, pages=PAGES):
    """{row id: passed?} over the pages, and the pages read."""
    rows, read_pages = {}, []
    for pattern in pages:
        for path in sorted(glob.glob(os.path.join(root, pattern))):
            read_pages.append(os.path.relpath(path, root))
            with open(path, encoding="utf-8") as f:
                for row, status in rows_of(f.read()):
                    rows[row] = rows.get(row, True) and passed(status)
    return rows, read_pages

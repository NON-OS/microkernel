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
"""The open findings of high severity in the holes ledger (row SEC-6).

Only the ids are read out, never the text of a finding: the ledger is the
place that says what a finding is. A finding counts as high when the first
word of its severity is high or critical, so "medium-high" is not high. It
counts as open until its status starts with "fixed" and not "fixed in
part", or with "closed": a fix pending is not in the tree, so it is open."""

import re

from .table import cells

LEDGER = "docs/security/holes.md"


def high(severity):
    return re.match(r"(high|critical)\b", severity.strip().lower()) is not None


def closed(status):
    s = status.strip().lower()
    return (s.startswith("fixed") and not s.startswith("fixed in part")) or s.startswith("closed")


def open_high(text):
    """The ids of the open findings of high severity, in ledger order."""
    out, cols = [], None
    for line in text.splitlines():
        if not line.lstrip().startswith("|"):
            cols = None
            continue
        c = cells(line)
        low = [x.lower() for x in c]
        if {"id", "severity", "status"} <= set(low):
            cols = (low.index("id"), low.index("severity"), low.index("status"))
        elif cols and len(c) > max(cols) and re.match(r"[A-Z]+-\d+$", c[cols[0]]):
            if high(c[cols[1]]) and not closed(c[cols[2]]):
                out.append(c[cols[0]])
    return out

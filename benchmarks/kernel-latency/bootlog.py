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
"""Where a Linux guest boot went: the kernel log its init prints (see
src/dmesg.rs) read back into times, and the longest gaps between two
messages, the place a boot that took longer than another spent it. A
figure that moves between runs with the same kernel and settings is read
against these gaps before it is cited."""

import re

LINE = re.compile(r"^LINUX dmesg <\d+>\[\s*(\d+\.\d+)\] (.*)$", re.M)


def gaps(text, n=3):
    """The `n` longest gaps of the kernel log in `text`, longest first, as
    (ms, the message before, the message after)."""
    pts = [(float(t), msg.strip()) for t, msg in LINE.findall(text)]
    found = [((b[0] - a[0]) * 1000, a[1], b[1]) for a, b in zip(pts, pts[1:])]
    return sorted(found, key=lambda g: -g[0])[:n]


def section(logs):
    """The summary section for `logs`, (label, path, text), of the runs that
    printed a kernel log; empty when none did."""
    out = []
    for label, path, text in logs:
        for ms, before, after in gaps(text):
            out.append(f"| {path.rsplit('/', 1)[-1]} | {ms:.0f} | {before[:60]} | {after[:60]} |")
    if not out:
        return ""
    head = ["Where each Linux guest boot went, the longest gaps of its kernel log:", "",
            "| Log | Gap ms | Last message before it | First message after it |", "|---|---|---|---|"]
    return "\n".join(head + out) + "\n"

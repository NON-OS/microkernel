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
"""The input lines of the compositor: each frame that showed input says how long
after the input was posted it was handed out (frame_pacer/trace/line.rs)."""

import re

LINE = re.compile(r"\[FTRACE\] # input frame=\d+ posted_to_flip_ms=(\d+)")
# Router to flip: from the counter stamp of the router as it took the input, where
# the line has it; it starts at the receipt of the router, never the post of the kernel.
NS = re.compile(r"\[FTRACE\] # input frame=\d+ posted_to_flip_ms=\d+ router_to_flip_ns=(\d+)")


def spread(log):
    """The posted-to-flip times in `log`, as count, p50, p99 and max in ms,
    and in ns from the frames that carry the counter stamp."""
    ms = sorted(int(m) for m in LINE.findall(log))
    if not ms:
        return None
    at = lambda xs, q: xs[min(len(xs) - 1, len(xs) * q // 100)]
    out = {"frames": len(ms), "p50_ms": at(ms, 50), "p99_ms": at(ms, 99), "max_ms": ms[-1]}
    ns = sorted(int(n) for n in NS.findall(log))
    if ns:
        out.update({"ns_frames": len(ns), "p50_ns": at(ns, 50), "p99_ns": at(ns, 99), "max_ns": ns[-1]})
    return out

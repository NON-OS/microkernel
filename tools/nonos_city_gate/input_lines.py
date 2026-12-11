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
# The post of the kernel to the flip, end to end, and the wait of the router between
# the post and its taking the input: both on the uptime clock in ns, where
# the line has them (the third version of CURSOR_UPDATE).
KERNEL = re.compile(r"\[FTRACE\] # input frame=\d+ .*\bkernel_to_flip_ns=(\d+)")
WAIT = re.compile(r"\[FTRACE\] # input frame=\d+ .*\brouter_wait_ns=(\d+)")


def spread(log):
    """The posted-to-flip times in `log`, as count, p50, p99 and max in ms;
    router to flip in ns from the frames that carry the counter stamp; and
    the post of the kernel to the flip and the wait of the router, in ns, from those
    that carry the date of the kernel."""
    ms = sorted(int(m) for m in LINE.findall(log))
    if not ms:
        return None
    at = lambda xs, q: xs[min(len(xs) - 1, len(xs) * q // 100)]
    out = {"frames": len(ms), "p50_ms": at(ms, 50), "p99_ms": at(ms, 99), "max_ms": ms[-1]}
    ns = sorted(int(n) for n in NS.findall(log))
    if ns:
        out.update({"ns_frames": len(ns), "p50_ns": at(ns, 50), "p99_ns": at(ns, 99), "max_ns": ns[-1]})
    for name, pat in (("kernel", KERNEL), ("wait", WAIT)):
        xs = sorted(int(n) for n in pat.findall(log))
        if xs:
            out.update({f"{name}_frames": len(xs), f"{name}_p50_ns": at(xs, 50),
                        f"{name}_p99_ns": at(xs, 99), f"{name}_max_ns": xs[-1]})
    return out

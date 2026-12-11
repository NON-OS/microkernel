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
"""Input to flip, booted: the desktop up, the compositor frame trace
turned on with its chord (Ctrl+Alt+Shift+F), then the pointer moved in small
steps through QMP. Each frame that shows a move prints how long after the
input was posted it was handed out ([FTRACE] # input ... posted_to_flip_ms,
compositor frame_pacer/trace); the gate keeps their spread. This is the
software share of input to photon; the display scan-out and the panel
response are a camera to measure."""

import time

from .input_lines import spread
from .showcase_desk import Desktop

MOVES = 240


def run_latency(args):
    with Desktop(args) as desk:
        desk.qmp.key("ctrl+alt+shift+f", 3)
        for i in range(MOVES):
            step = 6 if (i // 40) % 2 == 0 else -6
            desk.qmp.move(step, step // 2)
            time.sleep(0.05)
        time.sleep(2)
        got = spread(desk.serial.text())
        if got is None:
            raise RuntimeError("no [FTRACE] input line: the trace did not turn on, or no frame showed a move")
        print(f"[LATENCY] posted to flip over {got['frames']} frames: p50 {got['p50_ms']} ms, "
              f"p99 {got['p99_ms']} ms, max {got['max_ms']} ms", flush=True)
        for name, what in (("kernel", "kernel post to flip"), ("wait", "kernel post to router")):
            if f"{name}_p50_ns" in got:
                print(f"[LATENCY] {what} over {got[name + '_frames']} frames: p50 {got[name + '_p50_ns']} ns, "
                      f"p99 {got[name + '_p99_ns']} ns, max {got[name + '_max_ns']} ns", flush=True)
        if "p50_ns" in got:
            print(f"[LATENCY] router to flip over {got['ns_frames']} frames: p50 {got['p50_ns']} ns, "
                  f"p99 {got['p99_ns']} ns, max {got['max_ns']} ns", flush=True)
        return desk.keep(got, "[FTRACE]")

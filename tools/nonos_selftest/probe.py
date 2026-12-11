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

"""The screen of a boot, looked at once the desktop should be up.

The kernel marks the first frame a display driver flushed
(src/syscall/microkernel/ipc/call/marks.rs): "display_flush_first", or
"virtio_gpu_flush_first" on virtio-gpu. SETTLE seconds after either, the
desktop has drawn, and the probe captures the screen once over QMP. A dark
capture fails the boot. A boot that never flushes is not judged here: the patterns of the lane and bound decide it, and a lane with no display at all
shows no mark."""

import os
import re
import time

from . import frame, qmp

FLUSHED = re.compile(r"\b(display_flush_first|virtio_gpu_flush_first)\b")
SETTLE = 20.0


class Probe:
    """A `fail` hook for watch.run. It returns why the screen is dark, once;
    None before the capture, after a capture that showed something, and when
    the capture could not be taken (no QMP: the QEMU of that lane has none)."""

    def __init__(self, sock, out, clock=None, capture=None):
        self.sock = sock
        self.out = out
        self.clock = clock or time.monotonic
        self.capture = capture or qmp.screendump
        self.flushed_at = None
        self.done = False
        self.note = None

    def __call__(self, body):
        if self.done:
            return None
        if self.flushed_at is None:
            if FLUSHED.search(body):
                self.flushed_at = self.clock()
            return None
        if self.clock() - self.flushed_at < SETTLE:
            return None
        self.done = True
        try:
            self.capture(self.sock, self.out)
            with open(self.out, "rb") as f:
                data = f.read()
        except (OSError, RuntimeError) as e:
            self.note = f"no capture: {e}"
            return None
        try:
            why = frame.dark(data)
        except ValueError as e:
            self.note = f"capture unreadable: {e}"
            return None
        if why:
            return f"{why}, {SETTLE:.0f} s after the first flush; capture: {self.out}"
        return None


def for_lane(root, out, name):
    """The probe of a lane run in `root`, its capture beside its log."""
    return Probe(os.path.join(root, qmp.QMP_SOCK), os.path.join(out, f"{name}.ppm"))

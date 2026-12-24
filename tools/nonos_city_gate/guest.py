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
"""The guest under the gate: QEMU started in its own process group and
stopped with it, and its serial log read as it grows."""

import os
import signal
import subprocess
import time

from .lines import readings
from .stages import stopped, trail


class Serial:
    def __init__(self, path):
        self.path = path

    def text(self):
        try:
            with open(self.path, "rb") as f:
                return f.read().decode("latin1")
        except FileNotFoundError:
            return ""

    def wait(self, ready, every, tries, what):
        for _ in range(tries):
            if ready(self.text()):
                return
            time.sleep(every)
        # A boot that never paints names the stage it stopped at, and why.
        text = self.text()
        print("\n".join(trail(text)), flush=True)
        raise stopped(text, every * tries, what) from TimeoutError(f"{what} did not come")

    def until(self, mark, seconds):
        """Wait up to `seconds` for `mark`; whether it came."""
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            if mark in self.text():
                return True
            time.sleep(2)
        return mark in self.text()

    def next_reading(self):
        n = len(readings(self.text()))
        while len(readings(self.text())) == n:
            time.sleep(0.2)
        return readings(self.text())[-1], time.monotonic()


def command(args, serial):
    """The wrapper's command line for the image: --mem passed on only when
    given, so a gate that sets none keeps the memory the wrapper picks."""
    cmd = ["nix", "run", ".#qemu", "--", "--image", os.path.abspath(args.image), "--fresh",
           "--headless", "--smp", str(args.smp), "--net", args.net, "--size", args.size,
           "--serial", serial]
    if getattr(args, "mem", None):
        cmd += ["--mem", args.mem]
    return cmd


def boot(args, serial, out, at):
    """QEMU on the image, run from the checkout `at`: the wrapper keeps its
    disks and QMP socket under that checkout target/qemu, so two guests run
    side by side from two worktrees."""
    cmd = command(args, serial)
    log = open(out + ".boot.log", "w")
    proc = subprocess.Popen(cmd, cwd=at, stdout=log, stderr=subprocess.STDOUT,
                            start_new_session=True)
    return proc, cmd


def stop(proc):
    """End the wrapper and every process it started: killing the wrapper
    alone left qemu-system running, holding the write lock of the disk."""
    try:
        os.killpg(proc.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    proc.wait()

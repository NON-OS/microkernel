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
"""One gate run: boot the image, open the City, measure, quit."""

import json
import os
import subprocess
import time

from .lines import readings, result
from .qmp import Qmp
from .stages import stopped, trail

QMP = "target/qemu/qmp.sock"
DESKTOP = "live session: offering the installer"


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
        raise stopped(text, every * tries) from TimeoutError(f"{what} did not come")

    def next_reading(self):
        n = len(readings(self.text()))
        while len(readings(self.text())) == n:
            time.sleep(0.2)
        return readings(self.text())[-1], time.monotonic()


def boot(args, serial, out, at):
    """QEMU on the image, run from the checkout `at`: the wrapper keeps its
    disks and QMP socket under that checkout target/qemu, so two guests run
    side by side from two worktrees."""
    cmd = ["nix", "run", ".#qemu", "--", "--image", os.path.abspath(args.image), "--fresh",
           "--headless", "--smp", str(args.smp), "--net", args.net, "--size", args.size,
           "--serial", serial]
    log = open(out + ".boot.log", "w")
    return subprocess.Popen(cmd, cwd=at, stdout=log, stderr=subprocess.STDOUT), cmd


class City:
    """A booted image with the City open from the Terminal, on Watch."""

    def __init__(self, args, out=None, at="."):
        out = os.path.abspath(out or args.out)
        os.makedirs(os.path.dirname(out), exist_ok=True)
        if not os.path.exists(os.path.join(at, ".git")):
            raise RuntimeError(f"{at} is not a checkout of the repository (git worktree add)")
        path = out + ".serial.log"
        if os.path.exists(path):
            os.remove(path)
        self.args, self.out, self.serial = args, out, Serial(path)
        self.qmp_path = os.path.join(at, QMP)
        self.clip = None
        self.qemu, self.cmd = boot(args, path, out, at)

    def __enter__(self):
        try:
            return self.open()
        except BaseException:
            self.qemu.kill()
            raise

    def open(self):
        serial = self.serial
        ready = lambda t: os.path.exists(self.qmp_path) and "[NONOS]" in t
        serial.wait(ready, 2, 600, "the first serial line")
        time.sleep(8)
        self.qmp = Qmp(self.qmp_path)
        serial.wait(lambda t: DESKTOP in t, 6, 200, "the desktop")
        time.sleep(self.args.settle)
        self.qmp.key("esc", 5)
        self.qmp.key("esc", 8)
        self.qmp.key("ctrl+grave_accent", 4)
        if self.clip:
            # The Terminal copies its line (Ctrl+Shift+C); the City pastes it.
            self.qmp.type(self.clip)
            self.qmp.key("ctrl+shift+c", 2)
            self.qmp.key("ctrl+u", 2)
        self.qmp.type("city")
        self.qmp.key("ret", 5)
        serial.wait(lambda t: readings(t), 10, 120, "the City's first [CITY-FT] line")
        print("\n".join(trail(serial.text())), flush=True)
        return self

    def keep(self, out, tag):
        """Writes `out` with the QEMU command, and the serial lines tagged `tag`."""
        out["qemu"] = self.cmd
        with open(self.out, "w") as f:
            json.dump(out, f, indent=1)
        with open(self.out + ".lines.txt", "w") as f:
            f.write("".join(l + "\n" for l in self.serial.text().splitlines() if tag in l))
        self.qmp.cmd("quit")
        return out

    def __exit__(self, failed, *_):
        if failed:
            self.qemu.kill()
        try:
            self.qemu.wait(timeout=120)
        except subprocess.TimeoutExpired:
            self.qemu.kill()


def run(args):
    with City(args) as city:
        time.sleep(args.warm)
        first, t0 = city.serial.next_reading()
        time.sleep(args.window)
        last, t1 = city.serial.next_reading()
        return city.keep(result(args.size, first, last, t1 - t0), "[CITY-FT]")

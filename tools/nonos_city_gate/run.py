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
        raise TimeoutError(f"{what} did not come in {every * tries} s")

    def next_reading(self):
        n = len(readings(self.text()))
        while len(readings(self.text())) == n:
            time.sleep(0.2)
        return readings(self.text())[-1], time.monotonic()


def boot(args, serial):
    cmd = ["nix", "run", ".#qemu", "--", "--image", args.image, "--fresh", "--headless",
           "--smp", str(args.smp), "--net", args.net, "--size", args.size, "--serial", serial]
    log = open(args.out + ".boot.log", "w")
    return subprocess.Popen(cmd, stdout=log, stderr=subprocess.STDOUT), cmd


def run(args):
    os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
    serial_path = args.out + ".serial.log"
    if os.path.exists(serial_path):
        os.remove(serial_path)
    serial = Serial(serial_path)
    qemu, cmd = boot(args, serial_path)
    try:
        serial.wait(lambda t: os.path.exists(QMP) and "[NONOS]" in t, 2, 600, "the first serial line")
        time.sleep(8)
        qmp = Qmp(QMP)
        serial.wait(lambda t: DESKTOP in t, 6, 200, "the desktop")
        time.sleep(args.settle)
        qmp.key("esc", 5)
        qmp.key("esc", 8)
        qmp.key("ctrl+grave_accent", 4)
        qmp.type("city")
        qmp.key("ret", 5)
        serial.wait(lambda t: readings(t), 10, 120, "the City's first [CITY-FT] line")
        time.sleep(args.warm)
        first, t0 = serial.next_reading()
        time.sleep(args.window)
        last, t1 = serial.next_reading()
        out = result(args.size, first, last, t1 - t0)
        out["qemu"] = cmd
        with open(args.out, "w") as f:
            json.dump(out, f, indent=1)
        with open(args.out + ".lines.txt", "w") as f:
            f.write("".join(l + "\n" for l in serial.text().splitlines() if "[CITY-FT]" in l))
        qmp.cmd("quit")
        return out
    finally:
        try:
            qemu.wait(timeout=120)
        except subprocess.TimeoutExpired:
            qemu.kill()

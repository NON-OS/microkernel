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
"""Run a NONOS program for x86_64 on this Linux host, with the probe as
its kernel and a directory as its store.

The output of the program is printed; the report names every call made and
every one left unanswered. A run here is a prediction of a booted run, no
more: the probe is not the kernel.
"""

import argparse
import os
import sys
import tempfile

from . import image, loop, report
from .machine import Machine

# CoreExec, IPC, Memory, FileSystem and ProcessSpawn (abi/caps.toml).
CAPS = 0x1 | 0x8 | 0x10 | 0x40 | 1 << 44


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_go_probe", description=__doc__.split("\n\n")[0])
    ap.add_argument("--root", required=True, help="the directory that stands for the store")
    ap.add_argument("--cwd", default="/", help="the working directory of the program, in the store")
    ap.add_argument("--env", action="append", default=[], metavar="K=V")
    ap.add_argument("--caps", type=lambda s: int(s, 0), default=CAPS)
    ap.add_argument("--cpus", type=int, default=2)
    ap.add_argument("--lift-image-bound", action="store_true",
                    help="start a child whose image is over the kernel bound, and note it")
    ap.add_argument("--file-root", help="the file root of the program, a run of a tool tree")
    ap.add_argument("--pack", help="a directory of NAME.elf images a tool starts by name")
    ap.add_argument("--report", help="write the report here; standard error without it")
    ap.add_argument("program", help="store path of the image, with or without .elf")
    ap.add_argument("args", nargs=argparse.REMAINDER)
    a = ap.parse_args(argv)
    if sys.platform != "linux" or os.uname().machine != "x86_64":
        print("nonos_go_probe: runs on x86_64 Linux only", file=sys.stderr)
        return 2
    base = a.program[:-4] if a.program.endswith(".elf") else a.program
    path = os.path.realpath(a.root) + base + ".elf"
    with tempfile.TemporaryDirectory(prefix="nonos-go-probe-") as work:
        m = Machine(a.root, work, a.caps, a.cpus, a.lift_image_bound, sys.stdout.buffer)
        m.file_root = a.file_root
        if a.pack:
            m.pack = {f[:-4]: os.path.join(a.pack, f) for f in os.listdir(a.pack) if f.endswith(".elf")}
        try:
            code = loop.run(m, path, a.program, a.cwd, a.env, a.args)
        except (image.Refused, OSError) as why:
            print(f"nonos_go_probe: {why}", file=sys.stderr)
            return 2
    text = "\n".join(report.lines(m, code)) + "\n"
    if a.report:
        with open(a.report, "w") as f:
            f.write(text)
    else:
        sys.stderr.write(text)
    return 0 if code == 0 and not m.unanswered else 1


if __name__ == "__main__":
    sys.exit(main())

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
"""Look at the GNOME OS install image as it boots, before any timing exists:
the image under KVM with UEFI, the QEMU settings of the other guests, a
screenshot every few seconds, and keys and clicks sent at the times a
steps list names, counted from boot or from the first screen that shows
a given pixel colour. Its pictures are what the installer and session
steps of the CMP-APP harness are written from; it measures nothing.

    bash benchmarks/app-start/fetch_pins.sh PINS
    python3 benchmarks/app-start/explore.py --pins PINS [--minutes 20] [--every 5] \\
        [--key 300:ret --key 330:tab+ret ...] [--click 360:1097,55 ...] \\
        [--start 640,100=fafafb]"""

import argparse
import os
import shutil
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools"))

sys.path.insert(0, HERE)
import guest  # noqa: E402
import steps  # noqa: E402
from guest import firmware  # noqa: E402,F401
from screen import png, qmp, size  # noqa: E402

def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--pins", required=True)
    ap.add_argument("--minutes", type=float, default=20)
    ap.add_argument("--every", type=float, default=5)
    ap.add_argument("--key", action="append", default=[], type=steps.parse_key)
    ap.add_argument("--click", action="append", default=[], type=steps.parse_click)
    ap.add_argument("--start", type=steps.parse_start, help="X,Y=RRGGBB: step times count from that pixel")
    ap.add_argument("--out", default=os.path.join(ROOT, "target", "app-start-explore"))
    ap.add_argument("--qemu", default="qemu-system-x86_64")
    a = ap.parse_args(argv)
    out = os.path.abspath(a.out)
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(out)
    p, sock = guest.boot(a.qemu, a.pins, out)
    pending, start, n, begun = sorted(a.key + a.click, key=lambda s: s[0]), time.monotonic(), 0, None
    try:
        while time.monotonic() - start < a.minutes * 60 and p.poll() is None:
            time.sleep(a.every)
            t = time.monotonic() - start
            qmp(sock, "screendump", filename=os.path.join(out, "frame.ppm"))
            with open(os.path.join(out, "frame.ppm"), "rb") as f:
                frame = f.read()
            with open(os.path.join(out, f"t{int(t):05d}.png"), "wb") as f:
                f.write(png(frame))
            n += 1
            if begun is None and (a.start is None or steps.matches(frame, a.start)):
                begun = t
                print(f"explore: steps count from {t:.0f} s", flush=True)
            while begun is not None and pending and pending[0][0] <= t - begun:
                steps.send(sock, pending.pop(0)[1], size(frame))
    finally:
        guest.stop(p, sock)
    print(f"explore: {n} screenshots in {out}")


if __name__ == "__main__":
    main()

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
"""The vttest walk shown to xterm, the terminal vttest was written against,
as the reference the NONOS screens are compared with. Started by run.py
as the program xterm runs: its own terminal is xterm, vttest runs in a pty
behind it, and the walk of drive.py is made with xterm answering vttest.
At each screen the walk saves, xterm is asked to print its screen to the
file its printerCommand appends to, and the walk waits for the print
before the next key; each screen notes whether its print came.

    python3 xterm_walk.py VTTEST VT_SESSION OUT"""

import json
import os
import sys
import time
import tty

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import drive  # noqa: E402
import relay  # noqa: E402

# Print screen as ANSI mode takes it (media copy, CSI i), and as VT52 mode
# does (ESC ]), tried in that order: vttest leaves xterm in VT52 mode for
# the screens of its VT52 test.
PRINTS = (b"\x1b[i", b"\x1b]")


def main():
    vttest, term_bin, out = sys.argv[1:4]
    printed = os.path.join(out, "xterm-print.txt")
    tty.setraw(0)
    relay.TEE = relay.Tee(to_term=1, from_term=0)
    order = []

    def size():
        return os.path.getsize(printed) if os.path.exists(printed) else 0

    def save(test, n, _screen):
        before, came = size(), False
        for seq in PRINTS:
            os.write(1, seq)
            end = time.monotonic() + 5
            while time.monotonic() < end and size() == before:
                time.sleep(0.05)
            came = size() > before
            if came:
                break
        # Whether the print came: one that never did takes no place in the
        # file, and the prints after it must not move up into its slot.
        order.append([test, n, came])

    counts = drive.walk(vttest, term_bin, save)
    with open(os.path.join(out, "xterm-walk.json"), "w") as f:
        json.dump({"order": order, "counts": {str(k): v for k, v in counts.items()}}, f)


if __name__ == "__main__":
    main()

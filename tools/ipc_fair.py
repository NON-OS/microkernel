#!/usr/bin/env python3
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
"""python3 tools/ipc_fair.py

IPC on one core under one flooding sender, measured on the host: runs the
kernel_proofs ipc_fair tests and prints, for each inbox capacity and service
rate, a client's round trip and the age of an event an input forwarder
sends, in scheduler rounds, idle before the flood, under it, and once it
has drained, as median/most. The tests fail when a sender beside the flooder is refused,
waits past the bound, or is slower after the flood than before it.
"""

import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LINE = re.compile(
    r"ipc_fair: capacity (\d+) rate (\d+) bound (\d+) \| idle (.*?) \| flood (.*?) "
    r"\| after (.*?) \| refused (\d+) flood taken (\d+)"
)


def main():
    run = subprocess.run(
        ["cargo", "test", "--lib", "ipc_fair", "--", "--nocapture", "--test-threads=1"],
        cwd=os.path.join(ROOT, "userland", "kernel_proofs"),
        capture_output=True,
        text=True,
    )
    rows = sorted({m.groups() for m in LINE.finditer(run.stdout)}, key=lambda g: (int(g[0]), int(g[1])))
    head = ("capacity", "rate", "bound", "idle", "flood", "after", "refused", "flood taken")
    print(" | ".join(head))
    for row in rows:
        print(" | ".join(row))
    passed = re.search(r"test result: ok\. (\d+) passed", run.stdout)
    if run.returncode != 0 or not passed or not rows:
        sys.stdout.write(run.stdout[-4000:])
        sys.stderr.write(run.stderr[-4000:])
        print("ipc_fair: FAILED")
        return 1
    print(f"ipc_fair: {passed.group(1)} tests passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())

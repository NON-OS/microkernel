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
"""python3 tools/ipc_many.py [SECONDS]

IPC on one core under many senders, measured on the host: runs the
kernel_proofs ipc_many tests, each for SECONDS of the host's time (60 if
none is given), and prints, for fifty processes calling one service through
its inbox and through an endpoint, the rounds run, the median and the
longest wait of a call in scheduler rounds, the fewest and most calls a
sender finished, and the most queued and held over the run. The tests fail
when a sender waits past ten times the median, a call is refused, or what
is queued or held grows over the run.
"""

import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LINE = re.compile(
    r"ipc_many: (\w+) senders (\d+) rounds (\d+) \| wait median (\d+) most (\d+) "
    r"\| calls least (\d+) most (\d+) \| queued most (\d+) held most (\d+) \| refused (\d+)"
)


def main():
    secs = sys.argv[1] if len(sys.argv) > 1 else "60"
    if not secs.isdigit():
        print(__doc__.strip())
        return 2
    run = subprocess.run(
        ["cargo", "test", "--lib", "ipc_many", "--", "--nocapture", "--test-threads=1"],
        cwd=os.path.join(ROOT, "userland", "kernel_proofs"),
        env=dict(os.environ, NONOS_IPC_MANY_SECONDS=secs),
        capture_output=True,
        text=True,
    )
    rows = [m.groups() for m in LINE.finditer(run.stdout)]
    head = ("path", "senders", "rounds", "wait median", "wait most", "calls least", "calls most", "queued most", "held most", "refused")
    print(" | ".join(head))
    for row in rows:
        print(" | ".join(row))
    passed = re.search(r"test result: ok\. (\d+) passed", run.stdout)
    if run.returncode != 0 or not passed or len(rows) < 2:
        sys.stdout.write(run.stdout[-4000:])
        sys.stderr.write(run.stderr[-4000:])
        print("ipc_many: FAILED")
        return 1
    print(f"ipc_many: {passed.group(1)} tests passed, {secs} s a run")
    return 0


if __name__ == "__main__":
    sys.exit(main())

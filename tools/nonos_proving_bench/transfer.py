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
"""The T1 transfer: stark8 proving one transfer statement, at the shape the
STARKs repository measures (t1lab, t1_row), at each thread count."""

import os
import subprocess
from pathlib import Path

SHAPE = ["6", "27", "20", "20", "20", "6", "k25", "compact", "transfer"]


def run(starks: Path, threads):
    """Build t1_row in a STARKs checkout, then one line per thread count."""
    subprocess.run(["cargo", "build", "--release", "--quiet", "-p", "t1lab", "--bin", "t1_row"],
                   cwd=starks, check=True)
    tool = starks / "target" / "release" / "t1_row"
    ok = True
    for t in threads:
        env = dict(os.environ, NONOS_PROVER_THREADS=str(t))
        r = subprocess.run([str(tool), *SHAPE], cwd=starks, env=env, capture_output=True, text=True)
        last = (r.stdout.strip().splitlines() or ["no output"])[-1]
        print(f"transfer, {t} threads: {last}")
        ok = ok and r.returncode == 0 and "prove_s=" in last
    return ok

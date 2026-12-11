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
"""The anonymous device proof (nonos-device-attest): one honest proof and its
check, at each thread count, through the ignored timing test."""

import os
import subprocess

from .host import ROOT


def run(threads):
    """One line per thread count, from the test that times the proof."""
    ok = True
    for t in threads:
        env = dict(os.environ, RAYON_NUM_THREADS=str(t))
        r = subprocess.run(["cargo", "test", "--release", "--quiet", "device_proof_time", "--",
                            "--ignored", "--nocapture"], cwd=ROOT / "nonos-device-attest",
                           env=env, capture_output=True, text=True)
        lines = [ln for ln in r.stdout.splitlines() if ln.startswith("[DEVICE-PROOF]")]
        print(f"device, {t} threads: {lines[0] if lines else 'no [DEVICE-PROOF] line'}")
        ok = ok and r.returncode == 0 and bool(lines)
    return ok

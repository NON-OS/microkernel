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
"""Capsule slots, as a comparison: N distinct 4 KiB inputs under a throwaway
enroll key cost what N capsules of an image cost, since a slot depends only on
the hash of its binary and its capabilities."""

import os
import secrets
import subprocess
import sys
import tempfile
from pathlib import Path

from .host import ROOT

TOOL_DIR = ROOT / "nonos-stark-enroll"


def built_tool():
    """The release enroll tool, built for this host when it is not there."""
    subprocess.run(["cargo", "build", "--release", "--quiet"], cwd=TOOL_DIR, check=True)
    # The default target first: per-CPU builds (isa) sit beside it under target/.
    default = TOOL_DIR / "target" / "release" / "nonos-stark-enroll"
    for p in [default, *sorted((TOOL_DIR / "target").glob("**/release/nonos-stark-enroll"))]:
        if p.is_file() and os.access(p, os.X_OK):
            return p
    sys.exit("nonos-proving-bench: no release nonos-stark-enroll after the build")


def run(slots, tool=None):
    """Prove `slots` slots cold, print the totals of the tool, verify the root."""
    tool = tool or built_tool()
    with tempfile.TemporaryDirectory(prefix="nonos-proving-bench-") as d:
        d = Path(d)
        key = d / "enroll_key.bin"
        key.write_bytes(secrets.token_bytes(32))
        key.chmod(0o600)
        specs = []
        for i in range(slots):
            (d / f"c{i}").write_bytes(secrets.token_bytes(4096))
            specs.append(f"0x1:{d / f'c{i}'}:{d / f'c{i}.att'}")
        env = {k: v for k, v in os.environ.items() if k != "NONOS_PROOF_CACHE"}
        env["NONOS_ENROLL_KEY"] = str(key)
        root = str(d / "root.bin")
        r = subprocess.run([str(tool), "capsules", root, *specs], cwd=d, env=env,
                           capture_output=True, text=True)
        for ln in (r.stderr + r.stdout).splitlines():
            if ln.startswith("proofs:"):
                print(f"capsules: {ln}")
        if r.returncode != 0:
            return False
        v = subprocess.run([str(tool), "verify", root, *specs], cwd=d, env=env, capture_output=True)
        print("capsules: root verifies" if v.returncode == 0 else "capsules: root does not verify")
        return v.returncode == 0

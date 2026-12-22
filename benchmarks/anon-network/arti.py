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
"""Arti built from its pinned release crate with the lockfile the crate
carries. Its state store is SQLite, linked from the system by default; the
`static-sqlite` feature, Arti's own, builds SQLite into the binary, so the
run needs no SQLite library on the machine. A build that fails stops the
run at once with the libraries the linker could not find, or the last
error cargo printed, never a bare exit status."""

import os
import re
import subprocess

FEATURES = "static-sqlite"
MISSING = re.compile(r"(?:unable to find library|cannot find) -l(\S+)")


def cause(log):
    """The reason in a cargo log: the libraries the linker lacked, else the
    last `error` line, else None."""
    libs = sorted(set(MISSING.findall(log)))
    if libs:
        return "the linker found no library " + ", ".join(libs)
    errors = [l.strip() for l in log.splitlines() if l.lstrip().startswith("error")]
    return errors[-1] if errors else None


def build(pins, out):
    """The arti binary, built into OUT/arti-target; cargo's output goes to
    OUT/arti-build.log. A failed build raises SystemExit with its cause."""
    env = dict(os.environ, CARGO_TARGET_DIR=os.path.join(out, "arti-target"))
    log_path = os.path.join(out, "arti-build.log")
    with open(log_path, "w") as log:
        r = subprocess.run(["cargo", "build", "--release", "--locked", "--features", FEATURES,
                            "--manifest-path", os.path.join(pins, "arti-2.9.0", "Cargo.toml")],
                           env=env, stdout=log, stderr=subprocess.STDOUT)
    if r.returncode != 0:
        with open(log_path, errors="replace") as f:
            why = cause(f.read()) or f"cargo exited {r.returncode}"
        raise SystemExit(f"anon-network: the Arti build failed: {why}; see {log_path}")
    return os.path.join(out, "arti-target", "release", "arti")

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

"""The boot check an aarch64 or riscv64 row runs, and what its log says."""

import re

CHECKS = {
    "aarch64": "scripts/check_aarch64_boot.py",
    "riscv64": "scripts/check_riscv64_boot.py",
}
GIC = re.compile(r"gic-version=(\d)")


def argv(row, kernel, serial, timeout, python="python3"):
    if row.arch == "aarch64":
        gic = GIC.search(row.machine)
        return [python, CHECKS["aarch64"], "--cell", "core", "--elf", kernel, "--log", serial,
                "--deadline", str(timeout), "--gic", gic.group(1) if gic else "3"]
    return [python, CHECKS["riscv64"], "--kernel", kernel, "--timeout", str(timeout), "--log", serial,
            "--cpu", row.cpu]


def checker(row):
    return f"{CHECKS[row.arch]}" + (" --cell core" if row.arch == "aarch64" else "")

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
"""The run of NONOS held against those of Linux, and the lines that say so."""


def compare(linux, nonos):
    (lin_fail, lin_tot), (non_fail, non_tot) = linux, nonos
    passed = lambda tot: tot["tests"] - tot["failed"]
    return {
        "tests": {"nonos": non_tot["tests"], "linux": lin_tot["tests"]},
        "passed": {"nonos": passed(non_tot), "linux": passed(lin_tot)},
        "lost": sorted(non_fail - lin_fail),
        "gained": sorted(lin_fail - non_fail),
    }


def lines(r):
    out = [f"test262: NONOS {r['passed']['nonos']} pass of {r['tests']['nonos']}, Linux "
           f"{r['passed']['linux']} of {r['tests']['linux']}; failing on NONOS and not on Linux "
           f"{len(r['lost'])}; the reverse {len(r['gained'])}"]
    out += [f"  lost {n}" for n in r["lost"]]
    return out

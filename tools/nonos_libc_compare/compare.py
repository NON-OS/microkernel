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
"""NONOS verdicts held against those of Linux, and the lines that say so."""

from collections import Counter


def compare(linux, nonos):
    """The counts and the named differences of two verdict maps."""
    names = sorted(set(linux) | set(nonos))
    lost = [n for n in names if linux.get(n) == "pass" and nonos.get(n) != "pass"]
    gained = [n for n in names if nonos.get(n) == "pass" and linux.get(n) not in (None, "pass")]
    return {
        "tests": len(names),
        "linux": dict(Counter(linux.values())),
        "nonos": dict(Counter(nonos.values())),
        "both_pass": sum(1 for n in names if linux.get(n) == nonos.get(n) == "pass"),
        "not_reached": [n for n in names if n not in nonos],
        "lost": [(n, nonos.get(n, "not reached")) for n in lost],
        "gained": gained,
    }


def lines(r, suite="libc-test"):
    """The report a person reads, its first line the pass counts of the row."""
    lp, np_ = r["linux"].get("pass", 0), r["nonos"].get("pass", 0)
    out = [f"{suite}: NONOS {np_} pass of {r['tests']}, Linux {lp}; both pass {r['both_pass']}; "
           f"pass on Linux and not on NONOS {len(r['lost'])}; the reverse {len(r['gained'])}; "
           f"not reached on NONOS {len(r['not_reached'])}"]
    out.append("  NONOS " + ", ".join(f"{k} {v}" for k, v in sorted(r["nonos"].items())))
    out.append("  Linux " + ", ".join(f"{k} {v}" for k, v in sorted(r["linux"].items())))
    out += [f"  lost {n}: {why}" for n, why in r["lost"] if why != "not reached"]
    return out

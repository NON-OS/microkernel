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
"""Both sides as {package: {"status", "pass", "fail", "skip"}}, test names
in sets. The report of NONOS counts its passing tests and names the failing and
skipped ones; Linux events name every test."""

import json


def linux(text):
    """Read terminal verdicts for packages and top-level tests.

    A package start opens an unfinished run and clears any prior verdict.
    Subtests are left to their parent.
    """
    pkgs = {}
    for line in text.splitlines():
        line = line.strip()
        if not line.startswith("{"):
            continue
        try:
            e = json.loads(line)
        except ValueError:
            continue
        pkg, act, test = e.get("Package"), e.get("Action"), e.get("Test")
        if not pkg:
            continue
        if act == "start" and test is None:
            pkgs[pkg] = {"status": "unfinished", "pass": set(), "fail": set(), "skip": set()}
            continue
        if act not in ("pass", "fail", "skip"):
            continue
        p = pkgs.setdefault(pkg, {"status": "unfinished", "pass": set(), "fail": set(), "skip": set()})
        if test is None:
            p["status"] = {"pass": "ok", "fail": "FAIL", "skip": "skip"}[act]
        elif "/" not in test:
            for k in ("pass", "fail", "skip"):
                p[k].discard(test)
            p[act].add(test)
    return pkgs


def nonos(report):
    """gotests.py report the packages of the --json."""
    out = {}
    for path, p in report["packages"].items():
        out[path] = {"status": p["status"], "pass": p["pass"], "fail": set(p["fail"]),
                     "skip": {t for t, _ in p["skip"]}}
    return out

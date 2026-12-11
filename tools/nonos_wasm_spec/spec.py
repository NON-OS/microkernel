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
"""spec-test.log read and two of them held together. A line is
"<source>\t|\t<call>\t=>\t\tOK: <value>" or "FAIL: <value>, should be:
<value>", the source being the .wast file and line of the assertion."""

import re

LINE = re.compile(r"^(?P<source>[^\t|]+)\t\|\t.*\t=>\t+(?P<verdict>OK|FAIL):")


def read(text):
    """{source: "ok" | "fail"}; an assertion reported again keeps its last verdict."""
    out = {}
    for line in text.splitlines():
        m = LINE.match(line)
        if m:
            out[m.group("source").strip()] = m.group("verdict").lower()
    return out


def compare(linux, nonos):
    names = sorted(set(linux) | set(nonos))
    count = lambda side: sum(1 for v in side.values() if v == "ok")
    return {
        "assertions": len(names),
        "ok": {"nonos": count(nonos), "linux": count(linux)},
        "lost": [n for n in names if linux.get(n) == "ok" and nonos.get(n) != "ok"],
        "gained": [n for n in names if nonos.get(n) == "ok" and linux.get(n) not in (None, "ok")],
        "not_run_on_nonos": [n for n in names if n not in nonos],
    }


def lines(r):
    out = [f"wasm spec: NONOS {r['ok']['nonos']} ok of {r['assertions']}, Linux {r['ok']['linux']}; "
           f"ok on Linux and not on NONOS {len(r['lost'])}; the reverse {len(r['gained'])}; "
           f"not run on NONOS {len(r['not_run_on_nonos'])}"]
    return out + [f"  lost {n}" for n in r["lost"]]

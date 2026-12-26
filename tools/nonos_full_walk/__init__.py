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
"""The verdict of one full walk of the test image: every row of
tools/nonos_test_image/rows.toml walked by tools/nonos-drive-rows in the
fewest boots, and then the whole serial log of every boot read for a crash.
A walk passes only when every row passed on its own span of the log and no
boot printed a crash line anywhere, between rows or after the last, since a
row judges only what it waited for. The areas (areas.toml) say what each
row proves, and which areas no row proves yet."""

import json
import re
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
# What the kernel and a Rust program print when they cannot go on: a kernel
# panic of any kind, a fatal stop, a fault while reporting one, and the
# panic message of a Rust program. A test that names the word is no crash.
CRASH = re.compile(r"\[PANIC|\[FATAL\]|fault while reporting a fault|panicked at |kernel panic")


def crashes(text):
    """The lines of a serial log that mark a crash."""
    return [l.strip() for l in text.splitlines() if CRASH.search(l)]


def areas(text=None):
    """[(area, [row id])] in the order of areas.toml."""
    return [(a["name"], list(a.get("rows", []))) for a in _areas(text)]


def owners(text=None):
    """{area: the lanes whose rows it awaits}."""
    return {a["name"]: a.get("owner", "") for a in _areas(text)}


def _areas(text):
    return tomllib.loads(text if text is not None else (HERE / "areas.toml").read_text())["area"]


def plan(registry_ids, area_list):
    """[(area, [(row id, held)])] and the registry rows no area names:
    `held` is whether the registry holds the row."""
    named = {r for _, rows in area_list for r in rows}
    out = [(name, [(r, r in registry_ids) for r in rows]) for name, rows in area_list]
    return out, [r for r in registry_ids if r not in named]


def verdict(out):
    """(passed, summary text) of a walk folder: results.jsonl of the rows,
    and the serial.log of each boot, in its group's folder."""
    out = Path(out)
    rows = {}
    if (out / "results.jsonl").exists():
        for line in (out / "results.jsonl").read_text().splitlines():
            if line.strip():
                rec = json.loads(line)
                rows[rec["row"]] = rec
    crashed = []
    for log in sorted(out.glob("**/serial.log")):
        crashed += [(str(log.parent.relative_to(out)), l) for l in crashes(log.read_text(errors="replace"))]
    lines = [f"- {rid}: {rec['status']}" + (f", {rec['reason']}" if rec.get("reason") else "")
             for rid, rec in sorted(rows.items())]
    lines += [f"- crash in {boot}: {l}" for boot, l in crashed]
    ok = bool(rows) and all(r["status"] == "pass" and r.get("judged") for r in rows.values()) \
        and not crashed
    head = "FULL WALK: PASS" if ok else "FULL WALK: FAIL"
    counts = f"{sum(r['status'] == 'pass' for r in rows.values())} of {len(rows)} rows passed, " \
             f"{len(crashed)} crash lines"
    return ok, f"{head} ({counts})\n" + "\n".join(lines) + "\n"


def coverage(registry_ids, area_list, owner=None):
    """The plan as text: each area with its rows, and where it has none,
    with who owes the row when `owner` names them."""
    got, other = plan(registry_ids, area_list)
    text = []
    for name, rows in got:
        held = [r for r, h in rows if h]
        due = f" (awaits {owner[name]})" if owner and owner.get(name) and not held else ""
        text.append(f"{name}: " + (", ".join(held) if held else "no row yet") + due)
        text += [f"  named, no row yet: {r}" for r, h in rows if not h]
    if other:
        text.append("other: " + ", ".join(other))
    return "\n".join(text) + "\n"

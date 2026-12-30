# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What a walk of the rows took, kept for the next walk to deal its shares
by (share.py): the seconds each row that walked took, and the longest a
walk took from its start to its first row, the prelude of its first boot.
Written by tools/nonos-drive-rows --table with --seen FILE from the walks
of every share, and committed as seen.toml beside the registry; a row the
record does not hold is dealt by its bound, so a new row needs no entry."""

import datetime
import json
from pathlib import Path

import tomllib

RECORD = "tools/nonos_test_image/seen.toml"
# Only a row that ran to a verdict took what its steps take.
TIMED = ("pass", "fail")


def at(text):
    return datetime.datetime.fromisoformat(text.replace("Z", "+00:00"))


def took(walks):
    """{"rows": {row: seconds}, "prelude": seconds or None} from the folders
    of `walks`: each row a walk took to a verdict, in whole seconds, and the
    longest start of a walk before its first row."""
    rows, preludes = {}, []
    for w in map(Path, walks):
        path, head = w / "results.jsonl", w / "walk.json"
        if not path.is_file():
            continue
        records = [json.loads(line) for line in path.read_text().splitlines() if line.strip()]
        for rec in records:
            if rec.get("status") in TIMED and isinstance(rec.get("seconds"), (int, float)):
                rows[rec["row"]] = round(rec["seconds"])
        starts = [at(r["started"]) for r in records if r.get("started")]
        if starts and head.is_file() and json.loads(head.read_text()).get("started"):
            preludes.append(round((min(starts) - at(json.loads(head.read_text())["started"])).total_seconds()))
    return {"rows": rows, "prelude": max(preludes) if preludes else None}


def text(record, said):
    """The record as seen.toml has it, under a comment of where it is from."""
    out = [f"# {line}".rstrip() for line in said.splitlines()]
    if record.get("prelude") is not None:
        out.append(f"prelude = {int(record['prelude'])}")
    out.append("")
    out.append("[rows]")
    out += [f'"{row}" = {int(s)}' for row, s in sorted(record["rows"].items())]
    return "\n".join(out) + "\n"


def read(root):
    """The record in the tree at `root`, or {} when there is none."""
    path = Path(root) / RECORD
    if not path.is_file():
        return {}
    got = tomllib.loads(path.read_text())
    return {"rows": dict(got.get("rows", {})), "prelude": got.get("prelude")}

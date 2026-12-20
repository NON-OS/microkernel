#!/usr/bin/env python3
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
"""Check every security advisory in audit/advisories against the format of
audit/advisories/README.md and against the history it names (row REL-2).

  advisory_check.py [--root DIR] [--main REF] [FILE...]

An advisory is held to what the history shows, not only to its own text:
the fix is a commit on main, the version to update to is a tag that holds
the fix, and no version named affected holds it. An audit item it names is
one the fix commit closes with its Fixes: trailer. Exit 0 when every
advisory holds, 1 with every reason when one does not, 2 on an unreadable
file."""

import argparse
import glob
import os
import re
import subprocess
import sys

DIR = "audit/advisories"
ID = re.compile(r"NONOS-SA-\d{4}-\d{3}$")
FIELDS = ("Published", "Severity", "Affected", "Fixed in", "Update to", "Audit item", "Credit")
SECTIONS = ("Impact", "Fix", "Update")
SEVERITY = ("critical", "high", "medium", "low")


def git(root, *args):
    return subprocess.run(["git", *args], cwd=root, capture_output=True, text=True)


def ancestor(root, a, b):
    return git(root, "merge-base", "--is-ancestor", a, b).returncode == 0


def tag(root, name):
    return git(root, "rev-parse", "-q", "--verify", f"refs/tags/{name}^{{commit}}").returncode == 0


def parse(text):
    """(id from the heading, {field: value}, {section: body})."""
    m = re.search(r"^# (\S+?):", text, re.M)
    fields = dict(re.findall(r"^\| *([A-Z][a-z]+(?: [a-z]+)?) *\| *(.*?) *\|$", text, re.M))
    sections, name = {}, None
    for line in text.splitlines():
        h = re.match(r"^## (.+)$", line)
        if h:
            name = h.group(1).strip()
            sections[name] = ""
        elif name:
            sections[name] += line.strip()
    return (m.group(1) if m else None), fields, sections


def problems(path, text, root, main):
    stem = os.path.splitext(os.path.basename(path))[0]
    ident, f, s = parse(text)
    out = []
    if not ID.match(stem) or ident != stem:
        out.append(f"the heading id {ident} and the file name {stem} must match NONOS-SA-YYYY-NNN")
    out += [f"no {k} field" for k in FIELDS if k not in f]
    out += [f"no {k} section, or an empty one" for k in SECTIONS if not s.get(k)]
    if out:
        return out
    if not re.match(r"\d{4}-\d{2}-\d{2}$", f["Published"]):
        out.append(f"Published {f['Published']} is not YYYY-MM-DD")
    if f["Severity"] not in SEVERITY:
        out.append(f"Severity {f['Severity']} is not one of {', '.join(SEVERITY)}")
    fix = f["Fixed in"]
    if not re.match(r"[0-9a-f]{40}$", fix) or not ancestor(root, fix, main):
        return out + [f"Fixed in {fix} is not a full commit on {main}"]
    affected = [v.strip() for v in f["Affected"].split(",") if v.strip()]
    for v in affected:
        if not tag(root, v):
            out.append(f"Affected {v} is not a tag")
        elif ancestor(root, fix, v):
            out.append(f"Affected {v} already holds the fix")
    if not affected:
        out.append("Affected names no version")
    up = f["Update to"]
    if not tag(root, up) or not ancestor(root, fix, up):
        out.append(f"Update to {up} is not a tag that holds the fix")
    item = f["Audit item"]
    if item != "none":
        body = git(root, "log", "-1", "--format=%B", fix).stdout
        if not re.match(r"NKA-\d{4}-\d{3}$", item) or f"Fixes: {item}" not in body.splitlines():
            out.append(f"Audit item {item}: the fix commit carries no Fixes: {item}")
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--root", default=git(".", "rev-parse", "--show-toplevel").stdout.strip() or ".")
    ap.add_argument("--main", default="origin/main")
    ap.add_argument("files", nargs="*")
    a = ap.parse_args(argv)
    files = a.files or sorted(p for p in glob.glob(os.path.join(a.root, DIR, "NONOS-SA-*.md")))
    bad = 0
    for path in files:
        try:
            with open(path, encoding="utf-8") as fh:
                text = fh.read()
        except OSError as e:
            print(f"advisory: cannot read {path}: {e.strerror}", file=sys.stderr)
            return 2
        for p in problems(path, text, a.root, a.main):
            print(f"advisory: {os.path.basename(path)}: {p}")
            bad = 1
    print(f"advisory: {len(files)} advisories, {'fail' if bad else 'every one holds'}")
    return bad


if __name__ == "__main__":
    sys.exit(main())

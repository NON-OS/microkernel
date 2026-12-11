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
"""No lint switch may be added to the tree.

An #[allow] silences a diagnostic instead of answering it. Every one in src
and userland is listed against scripts/baselines/allows.txt, a list that may
only shrink. Vendored and upstream sources are not ours to lint.

With --since REV a site present at REV counts as known too, so the check
fails only on a switch the commits after REV add. CI runs it that way: a
backlog the baseline does not yet hold does not hide a new switch, and does
not fail a push that adds none.
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

import gate

BASELINE = Path("scripts/baselines/allows.txt")
ROOTS = ["src", "userland"]
# capsule_std_tests/src is library/std/tests from upstream Rust, merged into one
# program and kept as upstream wrote it.
SKIP = ("userland/vendor/", "userland/upstream-src/", "userland/capsule_std_tests/src/", "/target/")
# One pattern for the tree and for a commit: POSIX ERE for git grep, and the
# same with \s for Python, so the two scans cannot disagree on a site.
PATTERN = r"#!?\[[[:space:]]*allow[[:space:]]*\("
MARK = re.compile(PATTERN.replace("[[:space:]]", r"\s"))


def sites(root):
    out = []
    for base in ROOTS:
        for p in sorted((root / base).rglob("*.rs")):
            rel = str(p.relative_to(root))
            if any(s in rel + "/" for s in SKIP):
                continue
            for n, line in enumerate(p.read_text(errors="replace").splitlines(), 1):
                if MARK.search(line):
                    out.append(f"{rel}:{n}")
    return out


def sites_at(root, rev):
    """The sites in commit `rev`, as `sites` finds them in the tree."""
    cmd = ["git", "grep", "-nE", PATTERN, rev, "--", *ROOTS]
    r = subprocess.run(cmd, cwd=root, capture_output=True, text=True)
    if r.returncode not in (0, 1):
        raise SystemExit(f"allows: git grep at {rev}: {r.stderr.strip()}")
    out = []
    for line in r.stdout.splitlines():
        _, rel, n, _ = line.split(":", 3)
        if rel.endswith(".rs") and not any(s in rel + "/" for s in SKIP):
            out.append(f"{rel}:{n}")
    return out


def with_since(root, rev):
    """The baseline entries and the sites at `rev`, as one baseline file."""
    text = (root / BASELINE).read_text() if (root / BASELINE).exists() else ""
    known = [e for e in text.splitlines() if e.strip() and not e.lstrip().startswith("#")]
    # Per site identity, the larger of the two counts, so a site in both is
    # known once and "closed since the baseline" still means closed.
    by_id = {}
    for group in (known, sites_at(root, rev)):
        mine = {}
        for e in group:
            mine.setdefault(gate.identity(e), []).append(e)
        for key, entries in mine.items():
            if len(entries) > len(by_id.get(key, [])):
                by_id[key] = entries
    f = tempfile.NamedTemporaryFile("w", suffix=".txt", delete=False)
    f.write("\n".join(e for entries in by_id.values() for e in entries) + "\n")
    f.close()
    return Path(f.name)


def self_test():
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        for base in ROOTS:
            (root / base).mkdir()
        (root / "src/decoy.rs").write_text("#[allow(dead_code)]\nfn f() {}\n")
        found = sites(root)
        if found != ["src/decoy.rs:1"]:
            print(f"allows: self-test failed, found {found}")
            return 1
        git = ["git", "-c", "user.name=t", "-c", "user.email=t@t", "-C", d]
        subprocess.run([*git[:-2], "init", "-q", d], check=True)
        subprocess.run([*git, "add", "-A"], check=True)
        subprocess.run([*git, "commit", "-q", "-m", "decoy"], check=True)
        (root / "src/decoy.rs").write_text("#[allow(dead_code)]\nfn f() {}\n#[allow(unused)]\n")
        since = with_since(root, "HEAD").read_text().split()
        if since != ["src/decoy.rs:1"]:
            print(f"allows: self-test failed, --since knew {since}")
            return 1
        # A clean tree: the commit scan and the tree scan find the same sites.
        (root / "src/spaced.rs").write_text("#![ allow (unused)]\n// #[allow(dead_code)]\n")
        subprocess.run([*git, "add", "-A"], check=True)
        subprocess.run([*git, "commit", "-q", "-m", "more"], check=True)
        if sorted(sites_at(root, "HEAD")) != sorted(sites(root)):
            print(f"allows: self-test failed, HEAD {sites_at(root, 'HEAD')} != tree {sites(root)}")
            return 1
    print("allows: self-test passed: the decoy reported, --since knew it, both scans agree")
    return 0


def main():
    ap = gate.parser(__doc__)
    ap.add_argument("--since", metavar="REV", help="sites at REV count as known")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    baseline = with_since(args.root, args.since) if args.since else BASELINE
    return gate.run("allows", "new lint switch at", sites, baseline, args)


if __name__ == "__main__":
    sys.exit(main())

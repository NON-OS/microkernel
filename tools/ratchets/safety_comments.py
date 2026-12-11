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
"""Every unsafe block says why it holds; the files that do not may only shrink.

Three kinds, counted per Rust file under the roots below:

  bare   an `unsafe {` or `unsafe impl` with no SAFETY comment above it, in
         the comment lines before its statement (or on its own line);
  short  a SAFETY comment whose text is under 20 characters ("as above");
  email  a SAFETY comment that gives an address in place of a reason.

tools/ratchets/safety-comments.txt lists, as "<kind> <count> <path>", what
each file held when the list was made. A file over its count fails, so a
new bare block, short reason or address may not land; a file under it fails
until --shrink lowers the line, so the list stays exact.

Upstream copies (VENDORED) count only in files that carry a NONOS change.

Usage, from the repository root:
    python3 tools/ratchets/safety_comments.py             check
    python3 tools/ratchets/safety_comments.py --shrink    lower fixed counts
    python3 tools/ratchets/safety_comments.py --self-test the seeded failures
    python3 tools/ratchets/safety_comments.py --seed      write an empty list
"""

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from safety_scan import scan, self_test  # noqa: E402

ROOTS = ("src", "userland", "nonos-bootloader", "nonos-mldsa65", "nonos-sign")
LIST = Path("tools/ratchets/safety-comments.txt")
SKIP = ("/target/", "/.lake/", "/vendor/")
# Upstream copies (crates.io releases, the Rust std tests): a file here counts
# only once it carries a NONOS change, which every port so far names.
VENDORED = ("userland/upstream-src/", "userland/capsule_std_tests/src/")


def ours(rel, text):
    """Whether `rel` is NONOS code: outside VENDORED, or changed for NONOS."""
    return not rel.startswith(VENDORED) or "nonos" in text.lower()


def found(root):
    rows = {}
    for top in ROOTS:
        for f in sorted((root / top).rglob("*.rs")):
            rel = f.relative_to(root).as_posix()
            if any(s in "/" + rel for s in SKIP):
                continue
            text = f.read_text(errors="replace")
            if not ours(rel, text):
                continue
            for kind, n in scan(text).items():
                rows[(kind, rel)] = n
    return rows


def listed(path):
    rows = {}
    for line in path.read_text().splitlines():
        if line.strip() and not line.startswith("#"):
            kind, n, rel = line.split(None, 2)
            rows[(kind, rel)] = int(n)
    return rows


def write(root, now):
    head = "".join(l + "\n" for l in (root / LIST).read_text().splitlines() if l.startswith("#"))
    (root / LIST).write_text(head + "".join("%s %d %s\n" % (k, now[(k, r)], r)
                                            for k, r in sorted(now)))


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--root", default=".")
    ap.add_argument("--shrink", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--seed", action="store_true")
    a = ap.parse_args(argv)
    if a.self_test:
        return self_test()
    root = Path(a.root)
    now, was = found(root), listed(root / LIST)
    if a.seed:
        if was:
            print("::error::the list has rows; it is only lowered", file=sys.stderr)
            return 1
        write(root, now)
        return 0
    over = sorted(k for k in now if now[k] > was.get(k, 0))
    under = sorted(k for k in was if now.get(k, 0) < was[k])
    for kind, rel in over:
        print("::error::%s: %d %s SAFETY (listed %d)" % (rel, now[(kind, rel)], kind,
              was.get((kind, rel), 0)), file=sys.stderr)
    if over:
        return 1
    if under and a.shrink:
        write(root, now)
        print("[safety-comments] %d lines lowered, %d left" % (len(under), sum(now.values())))
        return 0
    for kind, rel in under:
        print("::error::%s: %s SAFETY count fell to %d: lower its line (--shrink)"
              % (rel, kind, now.get((kind, rel), 0)), file=sys.stderr)
    print("[safety-comments] %d listed, %d found" % (sum(was.values()), sum(now.values())))
    return 1 if under else 0


if __name__ == "__main__":
    sys.exit(main())

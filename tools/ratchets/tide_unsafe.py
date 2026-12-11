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
"""The tide tree holds no unexplained unsafe code, with no list to ratchet.

In the crates below every unsafe block and impl has a SAFETY comment of 20
characters or more (the rules of safety_scan.py, with a count of zero), every
`unsafe fn` has a `# Safety` section in its doc comment saying what its
caller must hold, and the engine denies unsafe operations an unsafe fn
body makes outside an unsafe block of their own.

    python3 -I tools/ratchets/tide_unsafe.py              check
    python3 -I tools/ratchets/tide_unsafe.py --self-test  the seeded failures
"""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from safety_scan import scan  # noqa: E402

CRATES = ("userland/tide_engine", "userland/tide_bench", "userland/capsule_tide",
          "userland/tide_serve", "userland/tide_text", "userland/tide_abi")
LIB = Path("userland/tide_engine/src/lib.rs")
DENY = "#![deny(unsafe_op_in_unsafe_fn)]"
UNSAFE_FN = re.compile(r"^\s*(pub(\([^)]*\))?\s+)?unsafe\s+(extern\s+\"C\"\s+)?fn\b")


def undocumented(text):
    """Line numbers of `unsafe fn`s with no `# Safety` in the doc above."""
    lines, out = text.split("\n"), []
    for i, line in enumerate(lines):
        if not UNSAFE_FN.match(line):
            continue
        k, safety = i - 1, False
        while k >= 0 and re.match(r"\s*(///|#\[)", lines[k]):
            safety |= "# Safety" in lines[k]
            k -= 1
        if not safety:
            out.append(i + 1)
    return out


def problems(root):
    out = []
    for crate in CRATES:
        for f in sorted((root / crate).rglob("*.rs")):
            rel = f.relative_to(root).as_posix()
            if "/target/" in rel:
                continue
            text = f.read_text(errors="replace")
            for kind, n in sorted(scan(text).items()):
                out.append("%s: %d %s SAFETY comment(s)" % (rel, n, kind))
            for line in undocumented(text):
                out.append("%s:%d: an unsafe fn with no # Safety section" % (rel, line))
    if DENY not in (root / LIB).read_text():
        out.append("%s: must hold %s" % (LIB, DENY))
    return out


def self_test():
    good = "/// Reads it.\n///\n/// # Safety\n/// `p` is readable.\n#[inline]\npub unsafe fn f(p: *const u8) {}\n"
    bad = "/// Reads it.\npub(super) unsafe fn f(p: *const u8) {}\n"
    ok = undocumented(good) == [] and undocumented(bad) == [2]
    if not ok:
        print("self-test: the # Safety rule did not tell the seeded cases apart", file=sys.stderr)
    return 0 if ok else 1


def main():
    if "--self-test" in sys.argv:
        return self_test()
    found = problems(Path.cwd())
    for p in found:
        print("::error::tide unsafe: " + p, file=sys.stderr)
    print("[tide-unsafe] %d problem(s) in %d crates" % (len(found), len(CRATES)))
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())

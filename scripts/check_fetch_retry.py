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

"""Each download the userland build scripts make (userland/**/*.sh) tries
again after a pause when a mirror is briefly down, as a 503 or a timeout is,
and its script still holds what arrived to a pinned sum: a curl that fetches
(-f) names --retry and --retry-delay, and the script checks a sha256.

  scripts/check_fetch_retry.py [ROOT]
  scripts/check_fetch_retry.py --self-test"""

import os
import re
import sys

FETCH = re.compile(r"\bcurl\s+-[A-Za-z]*f")
RETRY = re.compile(r"--retry\s+([0-9]+)\b")
DELAY = re.compile(r"--retry-delay\s+[1-9][0-9]*\b")
SUM = re.compile(r"sha256sum\s+-c")
LEAST = 3


def problems(name, text):
    out = []
    fetches = [(n, line) for n, line in enumerate(text.splitlines(), 1)
               if FETCH.search(line) and not line.lstrip().startswith("#")]
    for n, line in fetches:
        tries = RETRY.search(line)
        if not tries or int(tries.group(1)) < LEAST:
            out.append(f"{name}:{n}: a download that is not tried again at least {LEAST} times")
        if not DELAY.search(line):
            out.append(f"{name}:{n}: a download tried again with no pause")
    if fetches and not SUM.search(text):
        out.append(f"{name}: downloads that no sha256 holds")
    return out


def tree(root):
    for here, _, files in os.walk(os.path.join(root, "userland")):
        if "/target" in here or "/.git" in here:
            continue
        for f in files:
            if f.endswith(".sh"):
                p = os.path.join(here, f)
                with open(p, errors="replace") as fh:
                    yield os.path.relpath(p, root), fh.read()


GOOD = ('[ -f "$f" ] || { curl -fsSL --retry 5 --retry-delay 10 -o "$f.part" "$u"; mv "$f.part" "$f"; }\n'
        'echo "$sum  $f" | sha256sum -c --quiet -\n')


def self_test():
    assert problems("good.sh", GOOD) == [], problems("good.sh", GOOD)
    assert problems("none.sh", "echo no fetch here\n# curl -fsSL -o x y\n") == []
    decoys = {
        "no retry": GOOD.replace("--retry 5 --retry-delay 10 ", ""),
        "one try more": GOOD.replace("--retry 5", "--retry 1"),
        "no pause": GOOD.replace(" --retry-delay 10", ""),
        "a pause of zero": GOOD.replace("--retry-delay 10", "--retry-delay 0"),
        "no sum": GOOD.replace("sha256sum -c", "true"),
    }
    for what, text in decoys.items():
        assert problems("decoy.sh", text), f"missed: {what}"
    print("check_fetch_retry self-test: ok")


def main(argv):
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    root = argv[1] if len(argv) > 1 else "."
    found = [p for name, text in tree(root) for p in problems(name, text)]
    for p in found:
        print(p, file=sys.stderr)
    if found:
        return 1
    print("check_fetch_retry: every userland download is tried again after a pause and held to a sum")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

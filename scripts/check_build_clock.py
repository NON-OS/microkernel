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
"""No build script of the kernel reads the clock.

The root build*.rs files write the manifest and the build information the
kernel embeds. A value from the clock there makes two builds of one commit
differ, on one machine or on two; SOURCE_DATE_EPOCH, the commit time that
mk/00-config.mk and tools/nix/image.nix pass, is the only time they may use.

    scripts/check_build_clock.py [FILE...]   the root build*.rs by default
    scripts/check_build_clock.py --self-test
"""
import glob
import re
import sys

CLOCK = re.compile(r"\b(SystemTime|Instant)\s*::\s*now\b|\bchrono\b|\bUNIX_EPOCH\b")


def comment_free(line):
    return line.split("//", 1)[0]


def readings(text):
    """(line number, line) of each clock read outside a // comment."""
    return [(n, l.strip()) for n, l in enumerate(text.splitlines(), 1) if CLOCK.search(comment_free(l))]


def self_test():
    assert readings("let t = SystemTime::now();") == [(1, "let t = SystemTime::now();")]
    assert readings("use std::time::{SystemTime, UNIX_EPOCH};\n")
    assert readings("let n = Instant :: now();")
    assert readings('let e = env::var("SOURCE_DATE_EPOCH");') == []
    assert readings("// never SystemTime::now(), see above") == []
    print("build-clock: self-test ok")


def main(argv):
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    files = argv[1:] or sorted(glob.glob("build*.rs"))
    bad = 0
    for path in files:
        with open(path, encoding="utf-8") as f:
            for n, line in readings(f.read()):
                print(f"build-clock: {path}:{n} reads the clock: {line}")
                bad += 1
    if bad:
        return 1
    print(f"ok no root build script reads the clock ({len(files)} files)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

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
"""The arguments clang on NONOS builds testfixture with, taken from the line
SQLite's own makefile ran to build it for NONOS (userland/nonos_llvm/sqlite/
build.sh): its defines, then its sources, each path made one of the drive
the suite is carried on. A source of the release is @D/<its path there>, one
the build generated @D/gen/<name>; cc-test puts the place of the drive where
@D stands. The include directories are those of the sources, and gen/ first,
as the makefile has the build directory first. Nothing else of the line is
kept: the compiler, its output, the libraries and their directories are
those cc-test carries."""

import shlex

DRIVE = "@D"


def line(log):
    """The one command of `log` that links testfixture, as words."""
    found = [w for w in (shlex.split(text, posix=True) for text in joined(log)) if "testfixture" in w
             and "-o" in w and w.index("-o") + 1 < len(w) and w[w.index("-o") + 1] == "testfixture"]
    if len(found) != 1:
        raise SystemExit(f"{log}: {len(found)} commands link testfixture, not one")
    return found[0]


def joined(log):
    """The commands of a make log, each continued line joined to the one
    before it."""
    out, cur = [], ""
    for text in open(log, encoding="utf-8", errors="replace").read().splitlines():
        cur += text[:-1] + " " if text.endswith("\\") else text
        if not text.endswith("\\"):
            out.append(cur)
            cur = ""
    return out + ([cur] if cur else [])


def args(words, release, build):
    """(defines, include directories, sources) of `words`, each path of the
    drive; a source outside `release` and `build` is refused."""
    release, build = release.rstrip("/") + "/", build.rstrip("/") + "/"
    defines = [w for w in words if w.startswith("-D")]
    sources = []
    for w in words:
        if not w.endswith(".c") or w.startswith("-"):
            continue
        if w.startswith(release):
            sources.append(f"{DRIVE}/{w[len(release):]}")
        elif "/" not in w or w.startswith(build):
            sources.append(f"{DRIVE}/gen/{w.rsplit('/', 1)[-1]}")
        else:
            raise SystemExit(f"{w}: a source of neither the release nor its build")
    if not sources:
        raise SystemExit("no source in the line that links testfixture")
    dirs = [f"{DRIVE}/gen"]
    for s in sources:
        d = s.rsplit("/", 1)[0]
        if d not in dirs:
            dirs.append(d)
    return defines, dirs, sources


def text(log, release, build):
    """The lines of cc-args.txt: the defines, -I of each directory, then the
    sources, one argument a line."""
    defines, dirs, sources = args(line(log), release, build)
    return "\n".join(defines + [f"-I{d}" for d in dirs] + sources) + "\n"

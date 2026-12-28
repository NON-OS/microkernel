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
"""The doctor stage: make doctor FOR=full, then the language images the stick
of make full carries (nonos_dev_image/medium.py), each held to its pin in
target/mirror; one that is not there yet, or not its pin, is made by
tools/nonos-mirror-folder, which builds it from Alpine as its page says, so
the build that follows finds every one and a server needs no step of its own.
Said a line at a time: what is made, its size on disk and about how long."""

import subprocess
import sys
from pathlib import Path

# Measured on a build host of 4 cores, each image built from Alpine v3.25
# fetched over the network, its own build reproducing its pin: the minutes
# it takes, and the MB on disk while it is made (the image and the Alpine
# packages it is built from, kept in the folder's cache; for Rust also the
# ripgrep source it ships). All six: about 36 min and 1.2 GB.
COST = {
    "gcc": (4, 156),
    "python3": (1, 42),
    "nodejs": (1, 60),
    "go": (14, 206),
    "rust": (9, 455),
    "clang23": (7, 304),
}


def lacking(root):
    """The listings of the stick whose image or chunk list is not its pin."""
    sys.path.insert(0, str(Path(root) / "tools"))
    from nonos_dev_image import medium
    return sorted({f.package for f, _ in medium.problems(root)})


def plan(packages):
    """What is said before the images are made: each with its cost, then
    the whole."""
    lines = []
    for p in packages:
        mins, mb = COST.get(p, (10, 1000))
        lines.append(f"doctor: making the image of {p}: about {mb} MB on disk, about {mins} min")
    if packages:
        mins = sum(COST.get(p, (10, 1000))[0] for p in packages)
        mb = sum(COST.get(p, (10, 1000))[1] for p in packages)
        lines.append(f"doctor: {len(packages)} image(s) to make: about {mb} MB and {mins} min in all")
    return lines


def run(root, call=subprocess.call, say=print, missing_of=lacking):
    """The stage's exit status: make doctor's when it fails, else 0 when every
    image of the stick holds its pin, made here when it did not."""
    root = Path(root)
    code = call(["make", "--no-print-directory", "doctor", "FOR=full"], cwd=root)
    if code != 0:
        return code
    sys.path.insert(0, str(root / "tools"))
    from nonos_dev_image import medium
    missing = missing_of(root)
    if not missing:
        say(f"doctor: every language image of the stick holds its pin in {medium.FOLDER}")
        return 0
    for line in plan(missing):
        say(line)
    argv = [sys.executable, str(root / "tools/nonos-mirror-folder"), "--out", str(root / medium.FOLDER)]
    for p in missing:
        argv += ["--only", p]
    call(argv, cwd=root)
    still = missing_of(root)
    if still:
        say(f"doctor: still not their pins: {', '.join(still)}; the run of "
            f"{medium.command(medium.FOLDER, still)} says why above")
    else:
        say(f"doctor: made {', '.join(missing)}; every language image holds its pin")
    return 1 if still else 0

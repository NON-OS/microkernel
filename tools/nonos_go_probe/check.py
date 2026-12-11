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

"""Checks Go programs built for NONOS before anything runs them:

    python3 -m nonos_go_probe.check --arch amd64 --src GOROOT/src \\
        --assembly LIST IMAGE...

Each IMAGE must be a static PIE for the machine with relative relocations
alone, in the one table the kernel loader applies, and the assembly files
of the build (LIST, one path a line, as `go list -deps` names them) must
trap into the kernel in the files of the port alone. The assembly check
reads source: a trap by its name, or spelled as data words in the code.
An arm64 image must also hold SVC words, and no more than the port wrote
(the linker drops a function nothing calls); no amd64 image is read for
its instructions. An image over the kernel spawn bound is reported, not
failed: it is a sound image the kernel does not start."""

import argparse
import sys

from . import image, traps
from .spawn import ELF_MAX

MACHINE = {"amd64": image.EM_X86_64, "arm64": image.EM_AARCH64}


def image_lines(path, arch, most):
    """(lines, faults) for one image; most is the trap count of the build."""
    with open(path, "rb") as f:
        data = f.read()
    try:
        img = image.Image(data)
        faults = [f"{path}: {why}" for why in img.faults(MACHINE[arch])]
    except image.Refused as why:
        return [], [f"{path}: {why}"]
    words = ""
    if arch == "arm64" and not faults:
        n = traps.svc_words(img)
        words = f", {n} SVC words"
        if not 0 < n <= most:
            faults.append(f"{path}: {n} SVC words, and the files of the port hold {most}")
    bound = "over" if len(data) > ELF_MAX else "within"
    relocs = 0 if faults else len(img.relocations())
    return [f"image {path}: {len(data)} bytes, {bound} the kernel bound of {ELF_MAX}, "
            f"{relocs} relative relocations{words}"], faults


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_go_probe.check", description=__doc__.split("\n\n")[0])
    ap.add_argument("--arch", required=True, choices=sorted(MACHINE))
    ap.add_argument("--src", required=True, help="the Go source directory, GOROOT/src")
    ap.add_argument("--assembly", required=True, help="file listing the assembly files of the build")
    ap.add_argument("images", nargs="+")
    a = ap.parse_args(argv)
    with open(a.assembly) as f:
        files = [line.strip() for line in f if line.strip()]
    most, ported, faults = traps.verdict(a.src, a.arch, files)
    print(f"traps {a.arch}: {most} in {ported} files of the port, {len(files)} assembly files read")
    for path in a.images:
        lines, bad = image_lines(path, a.arch, most)
        faults += bad
        for line in lines:
            print(line)
    for fault in faults:
        print(f"check: {fault}", file=sys.stderr)
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())

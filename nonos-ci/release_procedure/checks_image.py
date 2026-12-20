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
"""The checks of the image once it exists: its rollback floor approval, its
sums (REL-5) and the bundle of the release table (REL-4)."""

import glob
import os
import shutil

from .shell import run, tail
from .step import FAILED, PASSED, Result
from .table import PAGES

SUMS = (("IMAGE-SHA256SUMS", "sha256sum"), ("IMAGE-BLAKE3SUMS", "b3sum"))
# The files the seal sums (tools/nonos_seal/__main__.py, sums.write): a sums
# file that leaves one out would pass `-c` without checking it.
SUMMED = ("nonos.img", "nonos.iso")


def floor(ctx):
    """The floor check the seal runs before it writes release media. A
    development image carries no approval the release key signed, so on one
    the check has to refuse: accepting it would mean the gate is open."""
    code, out = run(ctx, "floor-check", ["python3", "tools/nonos-release-floor-check", "--image", ctx.opts.image])
    if ctx.opts.dev_image:
        if code == 1:
            return Result(PASSED, ["development image refused, as it must be"] + tail(out, 2))
        return Result(FAILED, [f"development image: exit {code}, a refusal is exit 1"] + tail(out, 2))
    return Result(PASSED if code == 0 else FAILED, [f"exit {code}"] + tail(out, 2))


def sums(ctx):
    """The sums the seal writes beside the image, checked as a user checks
    the published image (tools/nonos_seal/sums.py)."""
    where = os.path.dirname(os.path.abspath(ctx.opts.image))
    lines = []
    if os.path.basename(ctx.opts.image) not in SUMMED:
        return Result(FAILED, [f"{os.path.basename(ctx.opts.image)} is not a file the seal sums"])
    for name, tool in SUMS:
        if not os.path.isfile(os.path.join(where, name)):
            return Result(FAILED, [f"no {name} beside the image"])
        with open(os.path.join(where, name), encoding="utf-8") as f:
            named = sorted(l.rstrip("\n").partition("  ")[2] for l in f if l.strip())
        if named != sorted(SUMMED):
            return Result(FAILED, [f"{name} names {', '.join(named) or 'nothing'}, not {', '.join(SUMMED)}"])
        code, out = run(ctx, f"sums-{tool}", [tool, "-c", name], cwd=where)
        if code != 0:
            return Result(FAILED, [f"{tool} -c {name}: exit {code}"] + tail(out, 2))
        lines.append(f"{name}: {len(out.splitlines())} files OK")
    return Result(PASSED, lines)


def bundle(ctx):
    """The release table as it stands at this commit, the notes and the
    sums, gathered for the owner to attach; nothing leaves the run directory."""
    into = os.path.join(ctx.out, "bundle")
    os.makedirs(into, exist_ok=True)
    pages = [p for pat in PAGES for p in sorted(glob.glob(os.path.join(ctx.root, pat)))]
    for p in pages:
        dest = os.path.join(into, "table", os.path.relpath(p, ctx.root))
        os.makedirs(os.path.dirname(dest), exist_ok=True)
        shutil.copy2(p, dest)
    extra = [os.path.join(ctx.out, "notes.md")]
    extra += [os.path.join(os.path.dirname(os.path.abspath(ctx.opts.image)), n) for n, _ in SUMS]
    kept = [p for p in extra if os.path.isfile(p)]
    for p in kept:
        shutil.copy2(p, into)
    missing = len(extra) - len(kept)
    line = f"{len(pages)} table pages and {len(kept)} files in bundle/"
    return Result(PASSED if pages and not missing else FAILED, [line] + ([f"{missing} missing"] if missing else []))

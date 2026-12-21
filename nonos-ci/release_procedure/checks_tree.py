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
"""The checks of the tree itself: the commit cut, the static checks (S3), the
proof holes (S4) and the image (S1).

S3 builds every static check of the flake, the ones CI holds a commit to,
and not only nonos-ci/run-static-checks.sh: that script is the static-tree
check alone, and the hygiene, ABI and evidence checks live beside it."""

import hashlib
import os
import platform
import re

from .shell import run, tail
from .step import BLOCKED, FAILED, PASSED, Result


def tree(ctx):
    """The checkout is clean and its HEAD is the commit origin/main names: a
    release is cut from main and from nothing a checkout holds beside it."""
    _, head = run(ctx, "tree-head", ["git", "rev-parse", "HEAD"])
    _, main = run(ctx, "tree-main", ["git", "rev-parse", "origin/main"])
    _, dirty = run(ctx, "tree-status", ["git", "status", "--porcelain", "--untracked-files=no"])
    lines = [f"HEAD {head.strip()[:12]}, origin/main {main.strip()[:12]}"]
    if dirty.strip():
        return Result(FAILED, lines + ["the checkout has changes:"] + tail(dirty, 5))
    if head.strip() != main.strip():
        return Result(BLOCKED, lines + ["HEAD is not origin/main"])
    return Result(PASSED, lines)


CHECKS = "tools/nix/checks.nix"


def static_names(text):
    """The static checks the flake defines, by their attribute names, whatever
    form the definition takes: a call of `static`, or a `let` block first."""
    return re.findall(r"^\s*(static-[\w-]+)\s*=", text, re.M)


# A failing nix build ends in its own generic lines; the cause is a line the
# check printed: an ::error:: annotation, a FAIL, a new entry a ratchet
# refuses, an unreachable function or a line of a diff of generated output.
CAUSE = re.compile(r"::error::|\bFAIL\b|: new |nothing calls|^[\w-]+> [-+] ")


def causes(out, n=4):
    found = [l for l in out.splitlines() if CAUSE.search(l)]
    return found[-n:] if found else tail(out, 3)


def static(ctx):
    with open(os.path.join(ctx.root, CHECKS), encoding="utf-8") as f:
        names = static_names(f.read())
    if not names:
        return Result(FAILED, [f"no static check found in {CHECKS}"])
    system = f"{platform.machine()}-linux"
    lines, failed = [], False
    for name in names:
        code, out = run(ctx, f"s3-{name}", ["nix", "build", "--no-link", "-L", f".#checks.{system}.{name}"])
        lines.append(f"{name}: {'passed' if code == 0 else f'failed, exit {code}'}")
        if code:
            failed = True
            lines += [f"  {l}" for l in causes(out)]
    return Result(FAILED if failed else PASSED, lines)


def proof_holes(ctx):
    """S4 asks for no sorry at all; the ratchet holds the list exact, so a
    passing ratchet with holes listed is a row not yet met, not a fault."""
    code, out = run(ctx, "s4-proof-holes", ["python3", "tools/ratchets/proof_holes.py"])
    if code != 0:
        return Result(FAILED, [f"exit {code}"] + tail(out))
    m = re.search(r"(\d+) listed", out)
    listed = int(m.group(1)) if m else -1
    if listed != 0:
        return Result(BLOCKED, tail(out, 1) + ["S4 needs 0 sorry in the extraction corpus"])
    return Result(PASSED, tail(out, 1))


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def image(ctx):
    """S1: the image named exists, and its digest goes into the run record."""
    img = ctx.opts.image
    if not img or not os.path.isfile(img):
        return Result(FAILED, [f"no image at {img}: build one (make dev-image) and pass --image"])
    kind = "development" if ctx.opts.dev_image else "release"
    return Result(PASSED, [f"{kind} image {os.path.basename(img)} sha256 {sha256(img)}"])

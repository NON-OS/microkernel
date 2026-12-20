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
"""The checks that read the state of the release: the table, the holes
ledger (SEC-6), the fuzz triage (SEC-4), the advisories (REL-2), the seal
drift (REL-9) and the changelog (REL-3)."""

import os

from . import holes, table
from .shell import run, tail
from .step import BLOCKED, FAILED, PASSED, Result


def rows(ctx):
    found, pages = table.read(ctx.root)
    if not found:
        return Result(FAILED, [f"no release table rows in {len(pages)} pages"])
    done = sum(found.values())
    line = f"{done} of {len(found)} rows passed, over {len(pages)} pages"
    return Result(PASSED if done == len(found) else BLOCKED, [line])


def ledger(ctx):
    path = os.path.join(ctx.root, holes.LEDGER)
    try:
        with open(path, encoding="utf-8") as f:
            ids = holes.open_high(f.read())
    except OSError as e:
        return Result(FAILED, [f"cannot read {holes.LEDGER}: {e.strerror}"])
    if ids:
        return Result(BLOCKED, [f"{len(ids)} open at high or critical: {', '.join(ids)}"])
    return Result(PASSED, ["0 open at high or critical"])


def fuzz_triage(ctx):
    """Every crash in the triage ledger went to a fix or a holes.md row by
    the next day (nonos-ci/fuzz_triage.py); the run records stay with the
    fuzz workflow, so this reads the ledger alone."""
    code, out = run(ctx, "sec4-fuzz-triage", ["python3", "nonos-ci/fuzz_triage.py", "--root", ctx.root])
    return Result(PASSED if code == 0 else FAILED, [f"exit {code}"] + tail(out, 2))


def advisories(ctx):
    """Every advisory published so far holds against the history it names
    (nonos-ci/advisory_check.py); an advisory that does not is a fault."""
    code, out = run(ctx, "rel2-advisories", ["python3", "nonos-ci/advisory_check.py", "--root", ctx.root])
    return Result(PASSED if code == 0 else FAILED, [f"exit {code}"] + tail(out, 2))


# The line nonos-preflight says for each capsule whose grant changed since
# the release seal (tools/nonos_preflight/__main__.py, PENDING).
AWAITS = "awaits the next seal"


def preflight(ctx):
    code, out = run(ctx, "rel9-preflight", ["python3", "tools/nonos-preflight"])
    if code != 0:
        return Result(FAILED, [f"exit {code}"] + tail(out))
    waiting = [l.split(":")[2].split("'")[0].strip() for l in out.splitlines() if AWAITS in l]
    if waiting:
        return Result(BLOCKED, [f"awaiting the release seal: {', '.join(waiting)}"])
    return Result(PASSED, tail(out, 1))


def notes(ctx):
    """The notes of the range since the last release, every commit with its
    area (tools/release_notes); the Markdown is kept in the run directory."""
    base = ctx.opts.base
    code, out = run(ctx, "rel3-notes-check", ["python3", "tools/release_notes/notes.py", base, "HEAD", "--check"])
    if code != 0:
        return Result(FAILED, [f"{base}..HEAD: exit {code}"] + tail(out, 2))
    code, md = run(ctx, "rel3-notes", ["python3", "tools/release_notes/notes.py", base, "HEAD"])
    with open(os.path.join(ctx.out, "notes.md"), "w") as f:
        f.write(md)
    return Result(PASSED if code == 0 else FAILED, [f"{base}..HEAD classified, notes.md written"])

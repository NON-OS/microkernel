# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What nonos-ci/ci-local.py reads from a workflow: `${{ ... }}`
expressions, the matrix of a job, and which steps a local run takes.

Only the forms the workflows use are understood: a context path (matrix,
inputs, runner, github, env, secrets, steps), `inputs['name']`, a quoted
string, and `a || b`. Anything else is left for the caller to report, never
guessed.
"""

import itertools
import re
import subprocess
from pathlib import Path

EXPR = re.compile(r"\$\{\{\s*(.*?)\s*\}\}")
# Steps a local run never takes: they need the root of the runner, or they
# reshape a disposable machine (disk reclaim, package installs).
ROOT_ONLY = re.compile(r"\bsudo\b|\bapt-get\b|\bdocker\b|Reclaim runner disk")
# Steps that fetch and install a toolchain the runner lacks; locally the
# tool is expected on PATH already (nix develop provides most).
INSTALL = re.compile(r"^(Install|Toolchain|Provision)\b")


def matrix_rows(job):
    m = (job.get("strategy") or {}).get("matrix")
    if not m:
        return [{}]
    if isinstance(m, str):
        raise Unknown(f"matrix {m}")
    axes = {k: v for k, v in m.items() if k not in ("include", "exclude")}
    rows = [dict(zip(axes, combo)) for combo in itertools.product(*axes.values())] if axes else []
    for inc in m.get("include", []):
        rows.append(dict(inc))
    return rows or [{}]


def head():
    return subprocess.run(["git", "rev-parse", "HEAD"], cwd=Path(__file__).resolve().parent, capture_output=True,
                          text=True).stdout.strip()


class Unknown(Exception):
    """An expression this evaluator does not understand."""


def lookup(ctx, path):
    m = re.fullmatch(r"inputs\[['\"]([^'\"]+)['\"]\]", path)
    if m:
        path = f"inputs.{m.group(1)}"
    if re.fullmatch(r"'[^']*'", path):
        return path[1:-1]
    parts = path.split(".")
    if parts[0] not in ctx:
        raise Unknown(path)
    v = ctx[parts[0]]
    for p in parts[1:]:
        v = v.get(p) if isinstance(v, dict) else None
    return v


def value(ctx, expr):
    """The value of an expression: the first truthy side of `||`, else ''."""
    for side in expr.split("||"):
        v = lookup(ctx, side.strip())
        if v not in (None, "", False):
            return v
    return ""


def expand(ctx, text):
    """`text` with every expression replaced; Unknown on one not understood."""
    if not isinstance(text, str):
        return text
    return EXPR.sub(lambda m: as_text(value(ctx, m.group(1))), text)


def as_text(v):
    """A value as the runner writes it into a script: booleans lower-case."""
    return str(v).lower() if isinstance(v, bool) else str(v)


def skip_reason(step, with_installs):
    """Why a local run leaves `step` out, or None to run it."""
    if "uses" in step:
        return f"uses {step['uses'].split('@')[0]}: the local checkout and tools stand in"
    name, run = step.get("name", ""), step.get("run", "")
    if ROOT_ONLY.search(run) or ROOT_ONLY.search(name):
        return "needs the runner's root"
    if INSTALL.search(name) and not with_installs:
        return "installs a tool; expected on PATH (--with-installs runs it)"
    cond = str(step.get("if", ""))
    if "failure()" in cond or "cancelled()" in cond:
        return f"runs only on {cond}"
    return None


def took_line(times):
    """One line of where the time of a run went, each job with its seconds,
    the slowest first: the job to make faster is the first one named."""
    order = sorted(times, key=lambda t: -t[1])
    return "ci-local: time " + ", ".join(f"{label} {secs:.0f} s" for label, secs in order)


def self_test():
    ctx = {"matrix": {"name": "x"}, "inputs": {"trust-mode": "scratch"},
           "github": {"sha": "abc", "event": {}}, "secrets": {}}
    checks = [
        (expand(ctx, "a ${{ matrix.name }} b"), "a x b"),
        (expand(ctx, "${{ inputs['trust-mode'] }}"), "scratch"),
        (expand(ctx, "${{ github.event.pull_request.head.sha || github.sha }}"), "abc"),
        (expand(ctx, "${{ secrets.KEY }}"), ""),
        (skip_reason({"name": "Install Kani", "run": "cargo install kani"}, False) is not None, True),
        (skip_reason({"name": "x", "run": "sudo apt-get install -y q"}, True) is not None, True),
        (skip_reason({"name": "Kani model checks", "run": "cargo kani"}, False), None),
        (took_line([("a", 1.2), ("b", 30.4), ("c", 7.0)]), "ci-local: time b 30 s, c 7 s, a 1 s"),
    ]
    try:
        expand(ctx, "${{ fromJSON(x) }}")
        checks.append(("fromJSON accepted", "Unknown raised"))
    except Unknown:
        pass
    bad = [(got, want) for got, want in checks if got != want]
    for got, want in bad:
        print(f"ci-local: self-test failed, got {got!r}, want {want!r}")
    return 1 if bad else 0

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The checkers of the self-test and the runs each is fed.

Each entry names the checker it feeds ("path:function") and gives its runs:
"passing", which it must pass, and "empty", "failed" and "dead", which it
must not. Empty is a run that printed nothing; failed, one whose attempts
all came out the wrong way; dead, one whose machine went away part way.
`passes(run)` is the checker's own yes or no, nothing read around it."""

import collections
import contextlib
import io
import os
import re
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PACKAGES = ("tools/nonos_selftest", "nonos-ci/attack_suite", "tools/nonos_kernel_replay")
NAMES = ("verdict", "judge", "summary", "control", "case")
KINDS = ("passing", "empty", "failed", "dead")
Checker = collections.namedtuple("Checker", "name where runs passes")


def found(root=ROOT):
    """Every "path:function" that is a checker by the rule of __init__.py."""
    out = set()
    for pkg in PACKAGES:
        for p in sorted((Path(root) / pkg).glob("*.py")):
            if p.name.startswith("test_"):
                continue
            for name in re.findall(rf"^def ({'|'.join(NAMES)})\(", p.read_text(), re.M):
                out.add(f"{p.relative_to(root)}:{name}")
    return out


@contextlib.contextmanager
def quiet():
    """Standard output and error of this process and its children, dropped."""
    saved = [os.dup(1), os.dup(2)]
    null = os.open(os.devnull, os.O_WRONLY)
    try:
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            os.dup2(null, 1)
            os.dup2(null, 2)
            yield
    finally:
        os.dup2(saved[0], 1)
        os.dup2(saved[1], 2)
        for fd in (*saved, null):
            os.close(fd)


def dead(log):
    """The first third of a run's lines: the machine went away there."""
    lines = log.splitlines(keepends=True)
    return "".join(lines[:len(lines) // 3])


def failed(log):
    """Every attempt of a run come out the wrong way."""
    return log.replace(" refused:", " ESCAPED:")


def attack_scopes():
    from attack_suite import rules, sample
    from attack_suite.judge import judge
    attest, capsule, linux, lab = sample.passing()
    logs = {"capsule": capsule, "attest": attest, "linux": linux, "lab": lab, "stage": capsule}
    out = []
    for scope in rules.BOOTS:
        boots = ["capsule", "stage"] if scope == "stage" else [scope]
        good = logs[scope]
        out.append(Checker(f"attack suite, {scope}", "nonos-ci/attack_suite/judge.py:judge",
                           {"passing": good, "empty": "", "failed": failed(good), "dead": dead(good)},
                           lambda log, boots=boots: not judge([log], boots).bad))
    return out


def selftest_check():
    """The checker the self-test runs over its boots' logs (check.py), as a
    command over files: a log that is missing stands for one that is empty."""
    from attack_suite import sample
    from nonos_selftest import check
    from nonos_selftest.boots import Boot
    attest, capsule, linux, _ = sample.passing()
    good = {"capsule": capsule, "attest": attest, "linux": linux, "stage": capsule}

    def passes(logs):
        with tempfile.TemporaryDirectory() as d, contextlib.chdir(ROOT), quiet():
            boots = []
            for name, text in logs.items():
                log = os.path.join(d, f"{name}.log")
                if text is not None:
                    Path(log).write_text(text)
                boots.append(Boot(name, [], log, None, 0, None, None))
            return check.judge(boots, d, False) == 0

    def each(f):
        return {n: f(t) for n, t in good.items()}
    return [Checker("self-test checker", "tools/nonos_selftest/check.py:judge",
                    {"passing": good, "empty": each(lambda t: ""), "failed": each(failed), "dead": each(dead),
                     "missing": each(lambda t: None)}, passes)]


def selftest_verdict():
    from nonos_selftest import run
    from nonos_selftest.boots import NAMES as BOOTS

    def passes(args):
        with contextlib.redirect_stdout(io.StringIO()):
            return run.verdict(*args) == 0
    seen = [(n, "seen") for n in BOOTS]
    return [Checker("self-test verdict", "tools/nonos_selftest/run.py:verdict",
                    {"passing": (seen, 0), "empty": ([], 0), "failed": (seen, 1),
                     "dead": ([(BOOTS[0], "bound")] + seen[1:], 0),
                     "dead before its first line": ([(n, "failed: no serial line") for n in BOOTS], 0)}, passes)]


def kernel_replay():
    from nonos_kernel_replay import cases, judge, walk, words
    firmware = "BdsDxe: loading Boot0001 \"UEFI QEMU HARDDISK\"\r\n"
    booted = f"{firmware}[INFO] rollback: floor 7 index 7\r\n{words.BOOTED}\r\n[INIT] Starting\r\n"
    out = [Checker("kernel replay, control", "tools/nonos_kernel_replay/judge.py:control",
                   {"passing": booted, "empty": "", "failed": f"{firmware}{words.REFUSED['signature']}\r\n",
                    "dead": firmware}, lambda log: judge.control(log)[0])]
    for c in cases.CASES:
        refused = f"{firmware}{words.REFUSED[c.refused]}\r\nSystem will restart...\r\n"
        out.append(Checker(f"kernel replay, {c.name}", "tools/nonos_kernel_replay/judge.py:case",
                           {"passing": refused, "empty": "", "failed": booted, "dead": firmware},
                           lambda log, c=c: judge.case(c, log)[0]))
    every = [{"case": c.name, "status": "refused"} for c in cases.CASES]
    out.append(Checker("kernel replay, the walk", "tools/nonos_kernel_replay/walk.py:summary",
                       {"passing": every, "empty": [],
                        "failed": every[:-1] + [dict(every[-1], status="not-refused")],
                        "dead": every[:len(every) // 2]},
                       lambda recs: walk.summary(recs, cases.CASES)[1]))
    return out


def checkers():
    return attack_scopes() + selftest_check() + selftest_verdict() + kernel_replay()

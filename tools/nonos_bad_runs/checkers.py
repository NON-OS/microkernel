# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The checkers of the self-test and the runs each is fed.

Each entry names the checker it feeds ("path:function") and gives its runs:
"passing", which it must pass, and "empty", "failed" and "dead", which it
must not. Empty is a run that printed nothing; failed, one whose attempts
all came out the wrong way; dead, one whose machine went away part way.
`passes(run)` is the checker's own yes or no, nothing read around it.

A detector names why a run or a plan is refused, or None (DETECTORS). Its
entry gives a clean run it must not refuse and runs that carry what it
looks for, each of which it must refuse. An empty or a dead run shows a
detector nothing to refuse; the checkers above are what fail those."""

import atexit
import collections
import contextlib
import io
import os
import re
import shutil
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PACKAGES = ("tools/nonos_selftest", "nonos-ci/attack_suite", "tools/nonos_kernel_replay")
NAMES = ("verdict", "judge", "summary", "control", "case")
DETECTORS = ("refusal", "failed", "fatal")
KINDS = ("passing", "empty", "failed", "dead")
Checker = collections.namedtuple("Checker", "name where runs passes")
Detector = collections.namedtuple("Detector", "name where clean refused refuses")


def found(root=ROOT, names=NAMES):
    """Every "path:function" that is a checker by the rule of __init__.py, in
    a package or any folder under it; with DETECTORS, every detector."""
    out = set()
    for pkg in PACKAGES:
        for p in sorted((Path(root) / pkg).rglob("*.py")):
            if p.name.startswith("test_"):
                continue
            for name in re.findall(rf"^def ({'|'.join(names)})\(", p.read_text(), re.M):
                out.add(f"{p.relative_to(root).as_posix()}:{name}")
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
        """A run is (results, the checker's exit code) under the whole plan,
        or (results, code, plan)."""
        with contextlib.redirect_stdout(io.StringIO()):
            return run.verdict(*args, *(() if len(args) == 3 else (BOOTS,))) == 0
    seen = [(n, "seen") for n in BOOTS]
    return [Checker("self-test verdict", "tools/nonos_selftest/run.py:verdict",
                    {"passing": (seen, 0), "empty": ([], 0), "failed": (seen, 1),
                     "dead": ([(BOOTS[0], "bound")] + seen[1:], 0),
                     "a lane not run": ([(BOOTS[0], f"{run.NOT_RUN}: its build reached its bound")] + seen[1:], 0),
                     "the copy not built": ([("build", f"{run.NOT_RUN}: the build reached its bound")], 0),
                     "dead before its first line": ([(n, "failed: no serial line") for n in BOOTS], 0),
                     "a boot of the plan missing": (seen[1:], 0), "a plan of no boot": ([], 0, [])}, passes)]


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


def boot_lines():
    from nonos_selftest import halt, startup
    clean = "[INIT] Starting\n[ERROR] DEMO: capsule left out of this build\n[NONOS] desktop up\n"
    down = ["[INIT] Starting\n[ERROR] NET: capsule ELF load failed\n",
            "[INIT] Starting\ncapsule_endpoint_collision:net.svc\n"]
    return [Detector("kernel stop", "tools/nonos_selftest/halt.py:fatal", clean,
                     ["[FATAL] IOMMU: no IOMMU is confining device DMA\n", "[INIT] Starting\n[FATAL] no memory map\n"],
                     lambda log: halt.fatal(log) is not None),
            Detector("service start, each", "tools/nonos_selftest/startup.py:failed", clean, down,
                     lambda log: bool(startup.failed(log))),
            Detector("service start", "tools/nonos_selftest/startup.py:refusal", clean, down,
                     lambda log: startup.refusal(log) is not None)]


def plan_guard():
    """guard.refusal over plans in a made checkout: one whose boots stay in
    the copy, and one of each way out of it."""
    from nonos_selftest import guard
    from nonos_selftest.boots import TREE, Boot
    root = tempfile.mkdtemp(prefix="bad-runs-")
    atexit.register(shutil.rmtree, root, True)
    tree = os.path.join(root, TREE)
    os.makedirs(os.path.join(tree, ".keys"))
    Path(tree, ".keys/signing_key_v1.bin").write_bytes(b"k")
    Path(tree, "copy.img").write_bytes(b"i")
    image = os.path.join(TREE, "copy.img")

    def boot(**kw):
        return Boot(**{"name": "linux", "cmd": ["make", "boot"], "log": "l", "until": None, "settle": 0,
                       "cwd": tree, "env": {}, "fail": None, "build": None, **kw})
    clean = ([boot(), boot(name="attest", cmd=["nix", "run", ".#qemu", "--image", image, "x"],
                           build=guard.SEAL + ["--x"]),
              boot(name="stage", build=(["make", "a"], ["make", "b"]))], root, False)
    refused = [([boot(cwd=root)], root, True),
               ([boot(build=["cargo", "build"])], root, True),
               ([boot(build=(["make", "a"], ["cargo", "build"]))], root, True),
               ([boot(cmd=["nix", "run", "x"], build=(["nix", "run", "y"], ["make", "a"]), cwd=root)], root, True),
               ([boot(cmd=["nix", "run", ".#qemu", "--image", "elsewhere.img", "x"])], root, True),
               ([boot(env={"NONOS_SIGNING_KEY": "/etc/key"})], root, True),
               ([boot(cmd=["nix", "run", ".#qemu", "--image", os.path.join(TREE, "none.img"), "x"])], root, False)]
    return [Detector("plan guard", "tools/nonos_selftest/guard.py:refusal", clean, refused,
                     lambda run: guard.refusal(*run) is not None)]


def detectors():
    return boot_lines() + plan_guard()

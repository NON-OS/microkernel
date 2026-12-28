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
"""The stages of a full run taken in order: each in its own folder with its
own log, ended at its time limit, skipped when a stage it needs did not
pass, and the whole run stopped when the disk runs low. What starts a
command is handed in (Host), so the order and the verdicts are tested with
no build and no boot."""

import hashlib
import json
import os
import shutil
import signal
import subprocess
import sys
import time
from dataclasses import dataclass, field
from pathlib import Path

from . import stages as st

# The record of the image make full built, and for which commit: the run never
# builds the image of one commit twice.
STAMP = "target/full-run/built.json"
PASSED = ("pass", "kept")


@dataclass
class Result:
    stage: str
    result: str                     # pass, fail, skipped, kept, stopped, not run
    secs: float = 0.0
    log: str = ""
    note: str = ""
    items: list = field(default_factory=list)      # [(name, result)] of a stage with items


class Host:
    """What the run asks of the machine; the tests hand in their own."""

    def __init__(self, root):
        self.root = Path(root)

    def free_gb(self):
        s = shutil.disk_usage(self.root)
        return s.free // (1 << 30)

    def commit(self):
        r = subprocess.run(["git", "rev-parse", "HEAD"], cwd=self.root, capture_output=True, text=True)
        return r.stdout.strip() if r.returncode == 0 else ""

    def dirty(self):
        r = subprocess.run(["git", "status", "--porcelain", "--untracked-files=no"], cwd=self.root,
                           capture_output=True, text=True)
        return r.returncode != 0 or bool(r.stdout.strip())

    def digest(self, path):
        h = hashlib.sha256()
        with open(path, "rb") as f:
            for chunk in iter(lambda: f.read(1 << 20), b""):
                h.update(chunk)
        return h.hexdigest()

    def clock(self):
        return time.monotonic()

    def launch(self, cmd, env, log, limit):
        """(exit status, whether it ran past `limit` seconds) of `cmd`, its
        output in `log`; past the limit its whole process group is ended,
        QEMU with it."""
        log.parent.mkdir(parents=True, exist_ok=True)
        with open(log, "w") as out:
            p = subprocess.Popen(cmd, cwd=self.root, env=dict(os.environ, **env), stdout=out,
                                 stderr=subprocess.STDOUT, start_new_session=True)
            try:
                return p.wait(timeout=limit), False
            except subprocess.TimeoutExpired:
                for sig in (signal.SIGTERM, signal.SIGKILL):
                    try:
                        os.killpg(p.pid, sig)
                        p.wait(timeout=30)
                        break
                    except (ProcessLookupError, subprocess.TimeoutExpired):
                        continue
                return p.returncode, True


def stamp_holds(host, commit):
    """Why the stamp shows the image of `commit` built already, or ""."""
    path = host.root / STAMP
    try:
        rec = json.loads(path.read_text())
    except (OSError, ValueError):
        return ""
    image = host.root / st.FULL_IMAGE
    if rec.get("commit") != commit or not commit or not image.is_file():
        return ""
    if rec.get("sha256") != host.digest(image):
        return ""
    return f"built already for {commit[:12]}; not built again"


def write_stamp(host, commit):
    path = host.root / STAMP
    path.parent.mkdir(parents=True, exist_ok=True)
    image = host.root / st.FULL_IMAGE
    path.write_text(json.dumps({"commit": commit, "image": st.FULL_IMAGE, "sha256": host.digest(image)}) + "\n")


def command(name, out, limits):
    """(argv, environment) of a stage."""
    if name == "doctor":
        return [sys.executable, str(st.ROOT / "tools/nonos-full-run"), "--child", "doctor"], {}
    if name == "build":
        return ["make", "--no-print-directory", "full"], st.build_env(limits.cores)
    return [sys.executable, str(st.ROOT / "tools/nonos-full-run"), "--child", name, "--out", str(out),
            "--cores", str(limits.cores)], {}


def items_of(folder):
    try:
        rec = json.loads((folder / "verdict.json").read_text())
    except (OSError, ValueError):
        return [], ""
    return [tuple(i) for i in rec.get("items", [])], rec.get("why", "")


def run(host, out, limits, start="doctor", say=print):
    """[Result] of every stage, in order."""
    out = Path(out)
    commit, dirty = host.commit(), host.dirty()
    first = st.NAMES.index(start)
    results, passed = [], set()
    stopped = ""
    for k, s in enumerate(st.STAGES):
        if k < first:
            results.append(Result(s.name, "kept", note="taken from an earlier run (--from)"))
            passed.add(s.name)
            continue
        if stopped:
            results.append(Result(s.name, "not run", note=stopped))
            continue
        missing = [n for n in s.needs if n not in passed]
        if missing:
            results.append(Result(s.name, "skipped", note=f"needs {', '.join(missing)}"))
            continue
        # The doctor says the disk itself, and the language images it may
        # make take a few GB, far below the floor the build is held to
        # right after it; the floor holds from the build on.
        floor = limits.start_gb if s.name == "build" else limits.stop_gb
        free = host.free_gb() if s.name != "doctor" else floor
        if free < floor:
            stopped = f"the run stopped itself: {free} GB free, below {floor} GB"
            say(f"nonos-full-run: {stopped}, before {s.name}")
            results.append(Result(s.name, "stopped", note=stopped))
            continue
        folder = out / s.name
        log = folder / "run.log"
        if s.name == "build" and not dirty and (why := stamp_holds(host, commit)):
            say(f"nonos-full-run: build: {why}")
            results.append(Result(s.name, "pass", note=why))
            passed.add(s.name)
            continue
        say(f"nonos-full-run: {s.name}: {s.what} (at most {s.limit // 60} min, log {rel(host, log)})")
        argv, env = command(s.name, out, limits)
        began = host.clock()
        code, late = host.launch(argv, env, log, s.limit)
        secs = host.clock() - began
        got, why = ([], "") if s.name in st.SHELL else items_of(folder)
        if late:
            res = Result(s.name, "fail", secs, rel(host, log), f"ended at its limit of {s.limit // 60} min", got)
        elif code == 0:
            res = Result(s.name, "pass", secs, rel(host, log), "", got)
        else:
            res = Result(s.name, "fail", secs, rel(host, log), why or f"exit status {code}", got)
        if s.name == "build" and res.result == "pass":
            if (host.root / st.FULL_IMAGE).is_file():
                write_stamp(host, commit)
                res.note = "the tree has changes no commit holds; built, and not kept for it" if dirty else ""
            else:
                res.result, res.note = "fail", f"make full ended with no {st.FULL_IMAGE}"
        results.append(res)
        say(f"nonos-full-run: {s.name}: {res.result}" + (f", {res.note}" if res.note else ""))
        if res.result in PASSED:
            passed.add(s.name)
    return results


def rel(host, path):
    try:
        return str(Path(path).resolve().relative_to(host.root.resolve()))
    except ValueError:
        return str(path)


def clock(secs):
    secs = int(secs)
    return f"{secs // 3600}:{secs // 60 % 60:02d}:{secs % 60:02d}"


def table(results):
    """The table the run ends with: stage, result, time and log, and under a
    stage with items each item and its result."""
    width = max(len(r.stage) for r in results)
    lines = [f"{'stage':<{width}}  {'result':<8}  {'time':>8}  log"]
    for r in results:
        line = f"{r.stage:<{width}}  {r.result:<8}  {clock(r.secs) if r.secs else '-':>8}  {r.log or '-'}"
        lines.append(line + (f"  ({r.note})" if r.note else ""))
        lines += [f"  {name}: {res}" for name, res in r.items]
    return lines


def passed(results):
    return all(r.result in PASSED for r in results)

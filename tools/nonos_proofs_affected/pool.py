# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Build the proof crates one cargo call at a time and test them side by
side, within a budget of jobs and memory (budget.py).

Each crate has its own Cargo.lock, so one cargo call builds one crate:
`cargo test --quiet --locked` in its directory, with all cores, in the one
shared target directory. The calls follow each other, so none waits on the
lock of another. Cargo's runner is record.py, which writes each test binary
down with what cargo gave it instead of running it, and cargo goes on to
the next crate while the binaries of the last run beside the others. A
crate's binaries run in the order cargo gave them, one after the other,
and stop at the first that fails, as under cargo; only crates run side by
side.

A crate runs alone, with every job, when it starts a software TPM, when
its tests took HEAVY seconds of processor time on the last run here, or
when a test of it holds a time measured on the real clock under a limit
(timed): beside other crates such a test measures the load of the
machine, not its own code, so it runs alone, one test at a time, and its
limit is kept as it is; any
other takes one job (RUST_TEST_THREADS=1, unless already set) and the
memory its tests last held, or DEFAULT_BYTES. A crate passes when cargo and
every binary exit 0 and its build warns of nothing in its own code: the
flake's clippy runs with -D warnings, so a warning of a source a crate
mounts fails the flake check of that crate. The warnings are read from the
build the tests need, in cargo's JSON messages, not from a second build. A
crate the flake does not lint whole (lintNone, lintLib of checks.nix) is
not held to them. The whole output of one that fails is printed."""

import collections
import json
import os
import queue
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

from .discover import as_lane

RECORD = Path(__file__).with_name("record.py")
HEAVY = 30.0
DEFAULT_BYTES = 512 << 20
# The TPM crates start swtpm and drive it with tpm2-tools; a host with one and
# not the other fails dozens of tests on a missing binary, so both decide.
TPM_TOOLS = ("swtpm", "tpm2_pcrextend")
Result = collections.namedtuple("Result", "name ok build test cpu bytes why", defaults=((),))
# An assert of a test that holds a time it measured under a limit.
TIME_WORDS = re.compile(r"elapsed\(\)|\btook\b|Duration|Instant|\bFRAME\b")
UNDER = re.compile(r"[^<]<=?[^<=]")


def timed(crate):
    """Whether a test of `crate` asserts a time it measured on the real
    clock is under a limit."""
    for rs in sorted(Path(crate).rglob("*.rs")):
        if "target" in rs.relative_to(crate).parts:
            continue
        text = rs.read_text(errors="replace")
        # A time of a model clock is the same under any load; only the real
        # clock counts.
        if "Instant::now()" not in text:
            continue
        for line in text.splitlines():
            code = line.split("//", 1)[0]
            if "assert!(" in code and TIME_WORDS.search(code) and UNDER.search(code.split("assert!(", 1)[1]):
                return True
    return False


def failures(text):
    """Each test that failed in the output of libtest `text`, with its panic
    lines: (name, [lines])."""
    out, name, lines = [], None, []
    for line in text.splitlines():
        head = re.fullmatch(r"---- (\S+) stdout ----", line.strip())
        if head:
            if name:
                out.append((name, lines))
            name, lines = head.group(1), []
        elif name is not None:
            if line.strip() in ("", "failures:") and lines:
                out.append((name, lines))
                name, lines = None, []
            elif "panicked at" in line or lines:
                lines.append(line.rstrip())
    if name:
        out.append((name, lines))
    return out


def needs_tpm(root):
    """The crates tools/nix/checks.nix runs against a software TPM."""
    text = (root / "tools/nix/checks.nix").read_text()
    line = next((l for l in text.splitlines() if l.strip().startswith("needsTpm =")), "")
    return {root / p for p in re.findall(r'"([^"]+)"', line)}


def needs_box(root):
    """The crates tools/nix/checks.nix runs in the box of the forge, which
    maps the build user into namespaces of its own."""
    checks = root / "tools/nix/checks.nix"
    text = checks.read_text() if checks.is_file() else ""
    line = next((l for l in text.splitlines() if l.strip().startswith("needsBox =")), "")
    return {root / p for p in re.findall(r'"([^"]+)"', line)}


def box_refused(run=subprocess.run):
    """None when this machine lets an unprivileged process map itself into
    namespaces of its own, as the forge box does, else why not."""
    try:
        r = run(["unshare", "--map-root-user", "--mount", "--pid", "--fork", "true"],
                capture_output=True, text=True, timeout=30, check=False)
    except (OSError, subprocess.SubprocessError) as e:
        return str(e)
    return None if r.returncode == 0 else (r.stderr.strip() or f"unshare exited {r.returncode}")


def unlinted(root):
    """The crates the flake's clippy does not hold to -D warnings over all
    their targets (checks.nix lintNone and lintLib), by directory name."""
    checks = root / "tools/nix/checks.nix"
    text = checks.read_text() if checks.is_file() else ""
    out = set()
    for name in ("lintNone", "lintLib"):
        m = re.search(rf"\b{name}\s*=\s*\[(.*?)\];", text, re.S)
        out |= set(re.findall(r'"([^"]+)"', m.group(1))) if m else set()
    return out


def package_dir(package_id):
    """The directory of a path package from cargo's package id, either
    path+file:///dir#name@1.0 or name 1.0 (path+file:///dir); None for a
    package of a registry."""
    m = re.search(r"path\+file://([^#)\s]+)", package_id or "")
    return Path(m.group(1)).resolve() if m else None


def messages(lines, log, own=None):
    """Cargo's output in --message-format=json: each compiler message
    rendered into `log` as cargo would print it, any other line (a doctest
    run now) as it came. Returns the warnings that point at code of the
    package in directory `own`, every source it mounts included: clippy's
    -D warnings holds that package, not its path dependencies."""
    own = own.resolve() if own else None
    warned = []
    for line in lines:
        try:
            msg = json.loads(line) if line.startswith("{") else None
        except ValueError:
            msg = None
        if not isinstance(msg, dict):
            log.write(line)
            continue
        if msg.get("reason") != "compiler-message":
            continue
        m = msg.get("message", {})
        log.write(m.get("rendered") or "")
        if own and package_dir(msg.get("package_id")) != own:
            continue
        if m.get("level") == "warning" and m.get("spans"):
            warned.append(m.get("rendered") or m.get("message", ""))
    return warned


def command(root, crate, tpm):
    """cargo test with what the lane adds to it, inside the dev shell for a
    TPM crate on a host without swtpm or tpm2-tools, which the shell carries
    on Linux."""
    lane = as_lane(crate, root)
    test = ["cargo", "test", "--quiet", "--locked", *lane.args]
    if lane.dir in tpm and not all(shutil.which(t) for t in TPM_TOOLS):
        return ["nix", "develop", str(root), "--command", *test]
    return test


def low(target, floor=3 << 30):
    """The shared target directory's disk is down to `floor` free."""
    return target.is_dir() and shutil.disk_usage(target).free < floor


def runner():
    return "target.'cfg(all())'.runner=" + json.dumps([sys.executable, "-I", str(RECORD)])


def build(root, crate, env, tpm, jobs, listed, log):
    """(exit code of cargo, the binaries it gave record.py, the warnings of
    the build)."""
    cmd = command(root, crate, tpm) + ["-j", str(jobs), "--config", runner()]
    cmd.append("--message-format=json")
    try:
        p = subprocess.Popen(cmd, cwd=as_lane(crate, root).dir, env=dict(env, NONOS_PROOFS_RECORD=str(listed)),
                             stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=log, text=True,
                             errors="replace")
    except OSError as e:
        log.write(f"cannot start {cmd[0]}: {e}\n")
        if cmd[0] == "nix":
            log.write(f"proofs: {as_lane(crate, root).name} runs against a software TPM, and this host has "
                      f"neither {' nor '.join(TPM_TOOLS)} nor nix, whose dev shell carries them\n")
        return 127, [], []
    warned = messages(p.stdout, log, as_lane(crate, root).dir)
    rc = p.wait()
    text = listed.read_text() if listed.exists() else ""
    return rc, [json.loads(line) for line in text.splitlines()], warned


def test(runs, log, threads, live):
    """(exit code, processor seconds, peak bytes) of a crate's binaries,
    run in order until one fails."""
    cpu, peak = 0.0, 0
    for r in runs:
        env = dict(r["env"])
        if threads and "RUST_TEST_THREADS" not in env:
            env["RUST_TEST_THREADS"] = str(threads)
        log.flush()
        try:
            p = subprocess.Popen(r["argv"], cwd=r["cwd"], env=env, stdin=subprocess.DEVNULL,
                                 stdout=log, stderr=subprocess.STDOUT)
        except OSError as e:
            log.write(f"cannot start {r['argv'][0]}: {e}\n")
            return 127, cpu, peak
        live.add(p)
        try:
            _, status, use = os.wait4(p.pid, 0)
        finally:
            live.discard(p)
        p.returncode = os.waitstatus_to_exitcode(status)
        cpu += use.ru_utime + use.ru_stime
        peak = max(peak, use.ru_maxrss * 1024)
        if p.returncode != 0:
            return p.returncode, cpu, peak
    return 0, cpu, peak


class Slots:
    """Jobs and memory held by the crates testing now. A crate always
    starts when nothing else runs; one that runs alone starts only then and
    holds everything."""

    def __init__(self, jobs, memory):
        self.jobs, self.memory = jobs, memory
        self.cond = threading.Condition()
        self.n, self.held, self.alone = 0, 0, False

    def fits(self, need, alone):
        if self.n == 0:
            return True
        if alone or self.alone:
            return False
        return self.n < self.jobs and self.held + need <= self.memory

    def take(self, need, alone):
        with self.cond:
            self.cond.wait_for(lambda: self.fits(need, alone))
            self.n, self.held, self.alone = self.n + 1, self.held + need, alone

    def give(self, need):
        with self.cond:
            self.n, self.held = self.n - 1, self.held - need
            self.alone = self.alone and self.n > 0
            self.cond.notify_all()


def order(crates, root, history):
    """Crates never measured here first, then the longest first."""
    def key(c):
        h = history.get(as_lane(c, root).name)
        return (h is not None, -(h or {}).get("cpu", 0.0), as_lane(c, root).name)
    return sorted(crates, key=key)


def run_all(root, crates, env, tpm, jobs, memory, history, say=print, empty=None, box=frozenset(),
            refused=box_refused):
    """Build and test `crates`; a Result each, in the order they finished.
    `history` ({crate: {"cpu", "bytes"}}) is read and brought up to date.
    `empty(target)` may empty the target directory, and is called only
    when no recorded binary is left to run. A crate of `box` fails with one
    line naming what is refused when `refused()` says this machine will not
    build the forge box, instead of a failure in each test of it."""
    target = Path(env["CARGO_TARGET_DIR"])
    slots, live, results = Slots(jobs, memory), set(), []
    built, said = queue.Queue(), threading.Lock()
    open_work = threading.Condition()
    count = [0]
    tmp = Path(tempfile.mkdtemp(prefix="nonos-proofs-"))
    loose = unlinted(root)
    boxed, clocked = {}, {}

    def finish(r, log):
        with said:
            say(f"proofs: {'ok  ' if r.ok else 'FAIL'} {r.name} "
                f"(build {r.build:.0f} s, tests {r.test:.0f} s)")
            if not r.ok:
                say(log.read_text(errors="replace").rstrip("\n"))
            results.append(r)
        with open_work:
            count[0] -= 1
            open_work.notify_all()

    def builder():
        try:
            for i, crate in enumerate(order(crates, root, history)):
                if empty and low(target):
                    with open_work:
                        open_work.wait_for(lambda: count[0] == 0)
                    empty(target)
                with open_work:
                    count[0] += 1
                log = tmp / f"{i}.log"
                t = time.monotonic()
                with log.open("w") as f:
                    rc, runs, warned = build(root, crate, env, tpm, jobs, tmp / f"{i}.json", f)
                    if rc == 0 and warned and as_lane(crate, root).dir.name not in loose:
                        f.write(f"proofs: {len(warned)} warning{'s' if len(warned) > 1 else ''} in the build, "
                                "which the flake's clippy -D warnings refuses\n")
                        rc = 1
                    if rc == 0 and as_lane(crate, root).dir in box:
                        if "why" not in boxed:
                            boxed["why"] = refused()
                        if boxed["why"]:
                            f.write(f"proofs: {as_lane(crate, root).name} runs programs in the forge box, which "
                                    "maps the build user into namespaces of its own, and this machine refuses "
                                    f"that ({boxed['why']}); on Ubuntu 24.04: sudo sysctl -w "
                                    "kernel.apparmor_restrict_unprivileged_userns=0\n")
                            rc = 1
                built.put((crate, rc, runs, time.monotonic() - t, log))
        finally:
            built.put(None)

    def tester(crate, runs, took, log, need, threads):
        name = as_lane(crate, root).name
        t, rc, cpu, peak = time.monotonic(), 1, 0.0, 0
        try:
            with log.open("a") as f:
                try:
                    rc, cpu, peak = test(runs, f, threads, live)
                except Exception as e:  # noqa: BLE001  (the crate fails, the run goes on)
                    f.write(f"proofs: the tests of {name} did not run: {e!r}\n")
        finally:
            slots.give(need)
            history[name] = {"cpu": round(cpu, 1), "bytes": peak}
            why = () if rc == 0 else tuple(failures(log.read_text(errors="replace")))
            finish(Result(name, rc == 0, took, time.monotonic() - t, cpu, peak, why), log)

    workers = [threading.Thread(target=builder, daemon=True)]
    workers[0].start()
    try:
        while (item := built.get()) is not None:
            crate, rc, runs, took, log = item
            name = as_lane(crate, root).name
            if rc != 0:
                finish(Result(name, False, took, 0.0, 0.0, 0), log)
                continue
            h = history.get(name, {})
            lane = as_lane(crate, root).dir
            if lane not in clocked:
                clocked[lane] = timed(lane)
            wide = lane in tpm or h.get("cpu", 0.0) >= HEAVY
            alone = wide or clocked[lane]
            # A timed crate runs alone and one test at a time, so its own
            # tests load the machine no more than its own code does.
            threads = jobs if wide else 1
            need = h.get("bytes") or DEFAULT_BYTES
            slots.take(need, alone)
            w = threading.Thread(target=tester, args=(crate, runs, took, log, need, threads), daemon=True)
            workers.append(w)
            w.start()
        for w in workers:
            w.join()
    finally:
        for p in list(live):
            p.kill()
        shutil.rmtree(tmp, ignore_errors=True)
    return results

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A long build, step by step. At a terminal it shows one calm line, rewritten
in place: the step, of how many, what it does, what it builds now, the time
spent, and the time left only where a past run of the same build on this
machine measured every step still to come. The whole output goes to a log in
target/logs, named once. With no terminal each step is a plain line and the
output passes through as it is, into the log too. A step that fails stops the
rest: its number, the last lines of its own output, and the command to try."""

import collections
import json
import os
import re
import shutil
import subprocess
import sys
import threading
import time

LOGS = "target/logs"
TIMES = "target/steps"
TAIL = 12
# A line of a build that says what it builds now.
DOING = re.compile(r"^\s*((?:Compiling|Building|Linking|Enrolling|Signing|Packing|Sealing|Proving|Fetching|Copying)\s.*)$")


def spent(seconds):
    s = int(seconds)
    if s >= 3600:
        return f"{s // 3600}h{s % 3600 // 60:02d}m"
    if s >= 60:
        return f"{s // 60}m{s % 60:02d}s"
    return f"{s}s"


def record_path(root, word, key):
    name = re.sub(r"[^A-Za-z0-9_.-]+", "_", f"{word}-{key}" if key else word).strip("_")
    return os.path.join(root, TIMES, name + ".json")


def past(root, word, key, labels):
    """The seconds of each step of the last run that went through, or None
    when there was none of these same steps here."""
    try:
        with open(record_path(root, word, key), encoding="utf-8") as f:
            rec = json.load(f)
    except (OSError, ValueError):
        return None
    if rec.get("steps") != labels or len(rec.get("seconds", ())) != len(labels):
        return None
    return [float(s) for s in rec["seconds"]]


def keep(root, word, key, labels, seconds):
    path = record_path(root, word, key)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        json.dump({"steps": labels, "seconds": [round(s, 1) for s in seconds]}, f, indent=1)
        f.write("\n")


def left(before, k, elapsed):
    """The time still to come at step k (from 0) after `elapsed` in it, by the
    last run alone; None when that run says nothing or this step outran it."""
    if before is None or elapsed > before[k]:
        return None
    return before[k] - elapsed + sum(before[k + 1:])


def line(word, k, m, label, doing, elapsed, rest, width):
    """The live line; when it is wider than the terminal, what it builds now is
    cut first, never the step or the time."""
    text = f"make {word}: step {k + 1} of {m}, {label}, {spent(elapsed)}"
    if rest is not None:
        text += f", about {spent(rest)} left"
    if doing:
        text += f": {doing}"
    return text if len(text) < width else text[:max(10, width - 2)] + "…"


def fds():
    """The descriptors a step needs from the recipe: the lock (9) and the
    jobserver of make, which a child make finds in MAKEFLAGS."""
    wanted = {9}
    m = re.search(r"--jobserver-(?:auth|fds)=(\d+),(\d+)", os.environ.get("MAKEFLAGS", ""))
    if m:
        wanted |= {int(m.group(1)), int(m.group(2))}
    out = []
    for fd in sorted(wanted):
        try:
            os.fstat(fd)
            out.append(fd)
        except OSError:
            pass
    return tuple(out)


def pump(src, sinks, seen):
    for raw in iter(src.readline, b""):
        for s in sinks:
            s.write(raw)
            s.flush()
        seen(raw.decode("utf-8", "replace").rstrip("\n"))
    src.close()


def run(root, word, key, steps, live=None, err=None, out=None, now=time.monotonic):
    """Run (label, command, try) in order; return the exit status of make."""
    err = err or sys.stderr
    out = out or sys.stdout
    live = err.isatty() and os.environ.get("TERM") != "dumb" if live is None else live
    labels = [s[0] for s in steps]
    before = past(root, word, key, labels)
    os.makedirs(os.path.join(root, LOGS), exist_ok=True)
    log_rel = os.path.join(LOGS, f"{word}-{time.strftime('%Y%m%d-%H%M%S')}.log")
    print(f"make {word}: the whole output goes to {log_rel}", file=err, flush=True)
    took = []
    with open(os.path.join(root, log_rel), "ab") as log:
        for k, (label, command, hint) in enumerate(steps):
            log.write(f"== step {k + 1} of {len(steps)}: {label}\n$ {command}\n".encode())
            log.flush()
            tail = collections.deque(maxlen=TAIL)
            state = {"doing": ""}

            def seen(text, tail=tail, state=state):
                tail.append(text)
                m = DOING.match(text)
                if m:
                    state["doing"] = m.group(1).strip()

            start = now()
            if live:
                p = subprocess.Popen(command, shell=True, cwd=root, stdin=subprocess.DEVNULL, pass_fds=fds(),
                                     stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
                readers = [threading.Thread(target=pump, args=(p.stdout, [log], seen))]
            else:
                print(f"make {word}: step {k + 1} of {len(steps)}, {label}", file=err, flush=True)
                p = subprocess.Popen(command, shell=True, cwd=root, stdin=subprocess.DEVNULL, pass_fds=fds(),
                                     stdout=subprocess.PIPE, stderr=subprocess.PIPE)
                readers = [threading.Thread(target=pump, args=(p.stdout, [log, out.buffer], seen)),
                           threading.Thread(target=pump, args=(p.stderr, [log, err.buffer], seen))]
            for t in readers:
                t.start()
            while live and p.poll() is None:
                width = shutil.get_terminal_size((100, 20)).columns
                elapsed = now() - start
                err.write("\r\033[K" + line(word, k, len(steps), label, state["doing"], elapsed,
                                            left(before, k, elapsed), width))
                err.flush()
                try:
                    p.wait(timeout=1)
                except subprocess.TimeoutExpired:
                    pass
            try:
                code = p.wait()
            except KeyboardInterrupt:
                # Ctrl+C reached the step too, being of the same terminal.
                p.wait()
                if live:
                    err.write("\r\033[K")
                print(f"make {word}: stopped at step {k + 1} of {len(steps)}, {label}; the log is {log_rel}",
                      file=err, flush=True)
                return 130
            for t in readers:
                t.join()
            took.append(now() - start)
            if live:
                err.write("\r\033[K")
            if code != 0:
                print(f"make {word}: step {k + 1} of {len(steps)}, {label}, stopped after {spent(took[-1])}; "
                      f"its last lines, from {log_rel}:", file=err)
                for text in tail:
                    print(f"  {text}", file=err)
                print(f"Try: {hint}", file=err, flush=True)
                return code if code > 0 else 2
    keep(root, word, key, labels, took)
    print(f"make {word}: {len(steps)} steps done in {spent(sum(took))}", file=err, flush=True)
    return 0

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Every row waiting for a boot, in the fewest boots, one result per row.

Each boot of the plan (rows.plan) runs its prelude once, then each row's
body on the same machine, through nonos_drive.batch.run_rows: a row that
fails does not stop the next. When the machine is gone, the row that was
running is recorded as an error, since it ended the machine, and the rows not
yet run get a fresh boot, at most RETRIES more times; a row is never run
twice. A row whose Ctrl-C (the steps typed before it) went wrong has not
run, and takes the next boot. A shared prelude is followed by auto-lock
turned off in Settings (rows.AUTO_LOCK_OFF), which no row needs: when that
does not get through, Settings is closed, the rows run all the same, and
each of their records says auto-lock was left on and why. A row that finds
the lock screen up says so and takes no step, and the passphrase brings the
desktop back for the rows after it (ready). On the default machine the prelude
is followed by one Linux program started (linux_start), recorded as the row
linux-start, which fails by that name when the program does not start, so
a run in which no Linux program can start says so on every boot. A row whose steps all happened
passes only when its own span of the serial log holds what its tests print
when they pass (judge.py). A prelude that fails takes its rows to another
boot, at most RETRIES more times as a lost machine does; the rows still
waiting then are recorded as skipped, with the step it stopped at.

Each boot writes into its own folder (boot-N: serial.log, evidence.jsonl as
run_rows writes it, a folder per row) and every row's final record goes to
results.jsonl with the boot that ran it."""

import json
import re
import threading
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from nonos_drive.batch import GONE, Row as BatchRow, desktop_state, run_rows, since, size

from .judge import verdict
from .rows import (AUTO_LOCK_OFF, LEAVE_SETTINGS, LINUX_EXIT, LINUX_START, LINUX_STEPS, UNLOCK, Boot, bodies,
                   kept_chain, lead, plan)

RETRIES = 1
# How many groups of boots run at once (walk_side_by_side).
JOBS = 3
PRELUDE = "prelude"
# How much of the machine's own output a row with no machine shows.
OUTPUT_LINES = 40


def machine_output(folder):
    """The last lines QEMU wrote (qemu.log) and the serial console printed
    (serial.log) in a boot's folder, each "(empty)" when it holds nothing
    and "(none)" when there is no such file: why a machine never came up is
    in them, and a row that says only that it did not is no result."""
    out = {}
    for name in ("qemu.log", "serial.log"):
        try:
            text = (Path(folder) / name).read_text(errors="replace")
        except OSError:
            out[name] = ["(none)"]
            continue
        lines = [l.rstrip() for l in text.splitlines() if l.strip()]
        out[name] = lines[-OUTPUT_LINES:] or ["(empty)"]
    return out


def no_machine(why, output):
    """The reason of a row whose machine never came up, ending with the last
    line QEMU wrote."""
    return f"{why}; QEMU last said: {output['qemu.log'][-1]}; serial: {output['serial.log'][-1]}"


def prelude(q, steps, folder, serial, step):
    """(status, index of the step it stopped at, reason) of a prelude: pass,
    fail (a step did not happen), error (a step raised) or gone (the
    machine went away)."""
    for i, s in enumerate(steps):
        try:
            ok = step(q, s, folder, serial)
        except GONE as e:
            return "gone", i, f"{type(e).__name__}: {e}"
        except (Exception, SystemExit) as e:
            return "error", i, f"{type(e).__name__}: {e}"
        if not ok:
            return "fail", i, "did not happen"
    return "pass", None, ""


def shared_prelude(q, steps, folder, serial, step):
    """The prelude of a shared boot, then auto-lock turned off: (status,
    index, reason) of the prelude as prelude() gives them, or of the turning
    off when it lost the machine, and the words that say auto-lock was left
    on, "" when it was turned off. Both are written to prelude.json."""
    status, at, reason = prelude(q, steps, folder, serial, step)
    lock = ""
    if status == "pass":
        off, stop, why = prelude(q, AUTO_LOCK_OFF, folder, serial, step)
        if off == "gone":
            status, at, reason = off, None, f"turning auto-lock off: {why}"
        elif off != "pass":
            lock = (f"auto-lock was left on: turning it off in Settings stopped at its step {stop + 1} "
                    f"({AUTO_LOCK_OFF[stop]}): {why}")
            if prelude(q, LEAVE_SETTINGS, folder, serial, step)[0] == "gone":
                status, at, reason = "gone", None, "closing Settings after auto-lock stayed on"
    with open(Path(folder) / "prelude.json", "w") as f:
        json.dump({"status": status, "step": at, "reason": reason, "auto_lock": lock or "off"}, f, sort_keys=True)
    return status, at, reason, lock


# The report of a boxed Linux program on the serial log
# (userland/capsule_linux/src/linux/boxed/line.rs).
BOX = re.compile(r"^\[BOX\] .* source=capsule_linux\s*$", re.M)


def linux_start(q, folder, serial, step):
    """A Linux program started from the console (rows.LINUX_STEPS): the
    record of the row linux-start, passed when the first [BOX] line printed
    since says it started and exited LINUX_EXIT, failed with that line when
    it says otherwise or with the step when none came; and whether the
    machine was gone."""
    mark = size(serial)
    status, at, why = prelude(q, LINUX_STEPS, folder, serial, step)
    rec = {"row": LINUX_START, "title": "", "status": "fail", "failed_step": None, "steps": len(LINUX_STEPS),
           "files": []}
    if status == "gone":
        return dict(rec, status="error", reason=f"the machine was gone starting a Linux program: {why}"), True
    line = next((m.group(0).strip() for m in BOX.finditer(since(serial, mark))), None)
    if line is not None and line.endswith(f" started=yes exit={LINUX_EXIT} source=capsule_linux"):
        return dict(rec, status="pass", reason="", judged=True), False
    if line is not None:
        return dict(rec, reason=f"a Linux program did not run as started: {line}"), False
    return dict(rec, reason=f"a Linux program said nothing: step {at + 1} ({LINUX_STEPS[at]}): {why}"
                if at is not None else "a Linux program said nothing", failed_step=None if at is None else
                {"n": at + 1, "step": LINUX_STEPS[at]}), False


def locked(rec, lock):
    """A record of a boot where auto-lock was left on, saying so."""
    return dict(rec, auto_lock=lock) if lock else rec


def ready(step, folder):
    """The check before each row of a shared boot: None while the log says
    the desktop is up; when the lock screen is up, why the row is not run,
    after the passphrase has brought the desktop back for the rows after."""
    def before(q, row, serial):
        if desktop_state(since(serial, 0)) != "locked":
            return None
        back = all(step(q, s, Path(folder), serial) for s in UNLOCK)
        return "it found the lock screen up before its own steps, so none was taken; " + \
            ("the passphrase unlocked it for the rows after" if back else "the passphrase did not unlock it")
    return before


def final(record, boot):
    return dict(record, boot=boot)


def judged(rec, row, serial):
    """A record that passed its steps, held to what the row must have
    printed in its own span of the serial log, and each boot:TEXT in the
    log of the boot up to the end of the row."""
    upto = rec["serial"]["to"]
    ok, why = verdict(row.judge, since(serial, rec["serial"]["from"], upto), since(serial, 0, upto))
    if ok:
        return dict(rec, judged=True, **({"note": why} if why else {}))
    return dict(rec, judged=True, status="fail", reason=f"its tests did not pass: {why}",
                failed_step={"n": rec["steps"], "step": "pass: " + ", ".join(row.judge)})


def walk(boots, open_boot, step, results, out, retries=RETRIES, linux=False, **clocks):
    """Run the plan. open_boot(boot, n, folder) gives (q, serial, close) for
    a machine booted for `boot`, or raises when none comes up; `results` is
    an open file that gets one JSON line per row. With `linux`, each shared
    boot of the default machine starts a Linux program after its prelude
    (linux_start). Returns the records."""
    done, n = [], 0

    def record(rec):
        results.write(json.dumps(rec, sort_keys=True) + "\n")
        results.flush()
        done.append(rec)

    for boot in boots:
        pending, why, output = list(boot.rows), "", None
        for _ in range(retries + 1):
            if not pending:
                break
            n += 1
            folder = Path(out) / f"boot-{n}"
            folder.mkdir(parents=True, exist_ok=True)
            try:
                q, serial, close = open_boot(boot, n, folder)
            except Exception as e:  # the machine never came up: the next boot may
                why = f"no machine came up: {type(e).__name__}: {e}"
                output = machine_output(folder)
                continue
            output = None
            try:
                with open(folder / "evidence.jsonl", "w") as ev:
                    lock = ""
                    if any(r.body for r in pending):
                        status, at, reason, lock = shared_prelude(q, boot.prelude, folder, serial, step)
                        if status == "gone":
                            why = f"the machine was gone in the prelude ({reason})"
                            continue
                        if status != "pass":
                            why = f"the prelude stopped at step {at + 1} ({boot.prelude[at]}): {reason}"
                            continue
                        if linux and not boot.machine:
                            rec, gone = linux_start(q, folder, serial, step)
                            record(final(locked(rec, lock), n))
                            if gone:
                                why = rec["reason"]
                                continue
                    shown = type(boot)(boot.prelude, boot.machine, pending)
                    batch = [BatchRow(rid, "", 0, steps) for rid, steps in bodies(shown)]
                    shared = any(r.body for r in pending)
                    recs = run_rows(q, batch, folder, serial, step, ev,
                                    before=ready(step, folder) if shared else None, **clocks)
            finally:
                close()
            by_id = {r.id: r for r in pending}
            first = {r.id: lead(shown, i) for i, r in enumerate(shown.rows)}
            pending = []
            for rec in recs:
                row, at = by_id[rec["row"]], rec["failed_step"]
                if rec["status"] == "skipped":
                    pending.append(row)
                    why = rec["reason"]
                elif rec["status"] == "error" and at and at["n"] <= first[row.id]:
                    # The Ctrl-C before the row went wrong, not the row: it
                    # has not run. It is first in the next boot, with no
                    # Ctrl-C before it.
                    pending.append(row)
                    why = f"the Ctrl-C before it went wrong: {rec['reason']}"
                elif rec["status"] == "pass":
                    record(final(locked(judged(rec, row, serial), lock), n))
                else:
                    record(final(locked(rec, lock), n))
        for r in pending:
            if output is not None:
                # No machine came up for its last boot: an error of the run,
                # with what the machine itself printed, never a row skipped.
                record(final({"row": r.id, "title": "", "status": "error", "reason": no_machine(why, output),
                              "machine_output": output, "failed_step": None,
                              "steps": len(r.body or r.prelude), "files": []}, n))
                continue
            record(final({"row": r.id, "title": "", "status": "skipped", "reason": why or "not run",
                          "failed_step": None, "steps": len(r.body or r.prelude), "files": []}, n))
    return done


def walk_kept(chain, machines, open_boot, step, results, out, **clocks):
    """The boots of the kept disk, one a row in the order of `chain`, each
    on `machines[stage]` in a folder of its own (kept-STAGE). They share the
    disk the first makes, so none is taken again: once one does not pass,
    the starts after it are skipped, saying which stopped and how."""
    done, why = [], ""

    def record(rec):
        results.write(json.dumps(rec, sort_keys=True) + "\n")
        results.flush()
        done.append(rec)

    for row in chain:
        folder = Path(out) / f"kept-{row.kept}"
        folder.mkdir(parents=True, exist_ok=True)
        if why:
            record({"row": row.id, "title": "", "status": "skipped", "reason": why, "failed_step": None,
                    "steps": len(row.prelude), "files": [], "boot": f"kept-{row.kept}"})
            continue
        boot = Boot(row.prelude, tuple(machines[row.kept]), [row], kept=row.kept)
        try:
            q, serial, close = open_boot(boot, f"kept-{row.kept}", folder)
        except Exception as e:  # no machine: an error, with what it printed
            output = machine_output(folder)
            rec = {"row": row.id, "title": "", "status": "error",
                   "reason": no_machine(f"no machine came up: {type(e).__name__}: {e}", output),
                   "machine_output": output, "failed_step": None, "steps": len(row.prelude), "files": [],
                   "boot": f"kept-{row.kept}"}
        else:
            try:
                with open(folder / "evidence.jsonl", "w") as ev:
                    rec = run_rows(q, [BatchRow(row.id, "", 0, list(row.prelude))], folder, serial, step, ev,
                                   **clocks)[0]
            finally:
                close()
            rec = final(judged(rec, row, serial) if rec["status"] == "pass" else rec, f"kept-{row.kept}")
        record(rec)
        if rec["status"] != "pass":
            why = f"the kept disk stopped at {row.id} ({rec['status']}): there is no kept start to take"
    return done


def walk_all(rows, machines, open_boot, step, results, out, **clocks):
    """Every row: the boots of plan(rows), then the kept disk."""
    return walk(plan(rows), open_boot, step, results, out, linux=True, **clocks) + \
        walk_kept(kept_chain(rows), machines, open_boot, step, results, out, **clocks)


def group_name(i, machine):
    """The folder of the boots of one machine: main for the default one,
    else its number and its options, in letters a folder name takes."""
    if not machine:
        return "main"
    slug = re.sub(r"[^a-z0-9.=]+", "-", " ".join(a.lstrip("-") for a in machine).lower()).strip("-")
    return f"m{i}-{slug[:48].rstrip('-')}"


def alone(boot):
    """Whether `boot` holds one row: a row with a boot of its own."""
    return len(boot.rows) == 1


def groups(boots):
    """[(folder, [boots])]: the boots of each machine together, the default
    machine first, then each machine with a boot several rows share, then
    the machines of one row each, in the order of their first boot. Within a
    machine the shared boots come first, so the rows with a boot of their
    own start after every shared one has."""
    by = {}
    for b in boots:
        by.setdefault(tuple(b.machine), []).append(b)
    keys = sorted(by, key=lambda k: (k != (), all(alone(b) for b in by[k]), list(by).index(k)))
    return [(group_name(i, k), sorted(by[k], key=alone)) for i, k in enumerate(keys)]


class Shared:
    """A results file several walks write at once, a record a line, each
    marked with the group of boots it came from."""

    def __init__(self, f):
        self.f, self.lock = f, threading.Lock()

    def writer(self, group):
        shared = self

        class Writer:
            def write(self, line):
                if not line.strip():
                    return
                rec = dict(json.loads(line), group=group)
                with shared.lock:
                    shared.f.write(json.dumps(rec, sort_keys=True) + "\n")

            def flush(self):
                with shared.lock:
                    shared.f.flush()
        return Writer()


def walk_side_by_side(rows, machines, open_boot, step, results, out, jobs=JOBS, **clocks):
    """Every row on one image: the boots of each machine (groups) as a walk
    of their own in a folder of their own, and the kept disk as one more, at
    most `jobs` at once. A row needing another machine is then a short boot
    of the same image beside the rest, not after them. Returns the records,
    each with its group, the groups in order."""
    work = [(name, bs) for name, bs in groups(plan(rows))]
    chain = kept_chain(rows)
    shared = Shared(results)

    def take(name, boots):
        w, folder = shared.writer(name), Path(out) / name
        recs = walk_kept(chain, machines, open_boot, step, w, folder, **clocks) if boots is None \
            else walk(boots, open_boot, step, w, folder, linux=True, **clocks)
        return [dict(r, group=name) for r in recs]

    with ThreadPoolExecutor(max_workers=max(1, jobs)) as pool:
        futures = [pool.submit(take, name, bs) for name, bs in work + ([("kept", None)] if chain else [])]
        return [r for f in futures for r in f.result()]


def table(records):
    """The results as one Markdown table, a row a line, in the order of the
    groups."""
    out = ["| row | status | group | boot | seconds | why |", "|---|---|---|---|---|---|"]
    for r in records:
        why = " ".join((r.get("reason") or "").replace("|", "/").split())
        out.append(f"| {r['row']} | {r['status']} | {r.get('group', '')} | {r.get('boot', '')} | "
                   f"{r.get('seconds', '')} | {why} |")
    return "\n".join(out) + "\n"


def summary(records):
    """Counts by status, and whether every row passed and was judged."""
    counts = {}
    for r in records:
        counts[r["status"]] = counts.get(r["status"], 0) + 1
    return counts, bool(records) and all(r["status"] == "pass" and r.get("judged") for r in records)

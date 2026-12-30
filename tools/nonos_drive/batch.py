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

"""Many rows on one boot: a rows file in, one evidence record per row out.

A rows file holds rows, each a header and the steps under it:

    # a comment, and blank lines, are not steps
    [terminal-echo] the terminal echoes what is typed
    until:TERMINAL ready:300
    type:echo hello
    key:ret
    expect:hello:30

A header is [ID] and an optional title; an ID is 1 to 64 of a-z, 0-9, dot,
dash and underscore, starting with a letter or digit, and no two rows share
one. A line's leading spaces are dropped, and its trailing ones but on a
type: step, which types what it says. Every step is checked before the machine starts, so a typo costs no
boot. The steps are nonos-drive's own, and two more that look only at what
the serial console printed since the row began:

    expect:TEXT[:SECS]   TEXT printed since the row began, within SECS (60);
                         a tool the row typed that ends with a code that is
                         not 0 first ([EXIT] code=N tool.NAME) fails the row
                         at once, its exit line the reason
    absent:TEXT          TEXT not printed since the row began, checked when
                         the row's other steps are done

and nonos-drive's logged:TEXT[:SECS] reads the whole serial log of the
boot, from before the first row, for a line printed once at start.

A row stops at its first step that does not happen; the next row starts all
the same. Only a machine that is gone ends the run: its monitor socket
closed, QEMU saying it no longer runs the guest, or the kernel printing on
serial that it stopped for good (a [FATAL] or a panic line), which leaves
QEMU running a guest that takes no more steps; a row that expected that
very line keeps its own verdict. The machine is asked
before a row is passed and when a step of it does not happen, so the row
that lost the machine is the one recorded as an error, and the rows not yet
taken are recorded as skipped, never left out. Each row writes into a
folder of its own that must be empty, so no file of an earlier run is
taken for evidence of this one."""

import json
import os
import re
import time
from dataclasses import dataclass, field
from pathlib import Path

ID = re.compile(r"[a-z0-9][a-z0-9._-]{0,63}\Z")
NAME = re.compile(r"[A-Za-z0-9._-]+\Z")
EXPECT_SECS = 60.0
TAIL = 20


class RowsError(ValueError):
    """A rows file that cannot be run, with the line that says why."""


@dataclass
class Row:
    id: str
    title: str
    line: int
    steps: list = field(default_factory=list)


# What the desktop shell says as its lock screen comes up and goes
# (capsule_desktop_shell state/lock/words.rs, UP_LINE and UNLOCKED_LINE),
# and the line init says as it starts the shell.
LOCK_UP = "[SHELL] lock screen up"
UNLOCKED = "[SHELL] lock screen: unlocked"
SHELL_UP = "name=desktop_shell"


def desktop_state(text):
    """Where the desktop stands by the serial log `text`: "locked" when the
    last lock line is the lock screen coming up, "no desktop" before the
    shell starts, else "desktop"."""
    if SHELL_UP not in text:
        return "no desktop"
    return "locked" if text.rfind(LOCK_UP) > text.rfind(UNLOCKED) else "desktop"


def number(text, kind):
    try:
        v = float(text)
    except ValueError:
        raise RowsError(f"{kind}: {text!r} is not a number of seconds") from None
    if not v >= 0 or v == float("inf"):
        raise RowsError(f"{kind}: {text!r} is not a number of seconds")
    return v


def text_and_secs(arg, kind, default):
    timed = arg.rsplit(":", 1)[-1]
    if ":" in arg and timed.replace(".", "", 1).isdigit():
        text, _, secs = arg.rpartition(":")
        secs = number(secs, kind)
    else:
        text, secs = arg, default
    if not text:
        raise RowsError(f"{kind}: no text to wait for")
    return text, secs


def keys(arg, kind):
    if not arg or any(not k for k in arg.split("+")):
        raise RowsError(f"{kind}: {arg!r} is not keys joined by +")


def ints(arg, n, kind):
    parts = arg.split(",")
    if len(parts) not in n or not all(re.fullmatch(r"-?\d+", p) for p in parts):
        raise RowsError(f"{kind}: {arg!r} is not {' or '.join(map(str, n))} whole numbers")


def check_step(s):
    """Refuse a step nonos-drive or the batch would not take, with why."""
    kind, colon, arg = s.partition(":")
    if kind in ("until", "after", "then"):
        text_and_secs(arg, kind, 600.0)
    elif kind == "expect":
        text_and_secs(arg, kind, EXPECT_SECS)
    elif kind == "logged":
        text_and_secs(arg, kind, 0.0)
    elif kind == "desktop":
        if arg:
            number(arg, kind)
    elif kind in ("upto", "ends"):
        texts, _, secs = arg.rpartition(":")
        if not texts or not all(texts.split("|")):
            raise RowsError(f"{kind}: {arg!r} is not TEXT|TEXT:SECS")
        number(secs, kind)
    elif kind == "within":
        texts, _, secs = arg.rpartition(":")
        if len(texts.split("|")) != 2 or not all(texts.split("|")):
            raise RowsError(f"within: {arg!r} is not FIRST|SECOND:SECS")
        number(secs, kind)
    elif kind == "absent":
        if not arg:
            raise RowsError("absent: no text")
    elif kind in ("wait", "pause"):
        number(arg, kind)
    elif kind == "shot":
        # A name, not a path: shots stay in the row's own folder.
        if not NAME.match(arg):
            raise RowsError(f"shot: {arg!r} is not a file name of letters, digits, . _ -")
    elif kind == "regs":
        if arg and not NAME.match(arg):
            raise RowsError(f"regs: {arg!r} is not a file name of letters, digits, . _ -")
    elif kind == "key":
        keys(arg, kind)
    elif kind == "hold":
        k, _, ms = arg.rpartition(":")
        keys(k, kind)
        if not ms.isdigit():
            raise RowsError(f"hold: {ms!r} is not milliseconds")
    elif kind == "seek":
        parts = arg.split(":", 2)
        if len(parts) != 3 or not parts[1]:
            raise RowsError(f"seek: {arg!r} is not KEYS:TEXT:SECS")
        for group in parts[0].split(","):
            keys(group, kind)
        number(parts[2], kind)
    elif kind == "goto":
        parts = arg.split(":", 2)
        if len(parts) != 3 or not parts[1]:
            raise RowsError(f"goto: {arg!r} is not X,Z:TEXT:SECS")
        xz = parts[0].split(",")
        if len(xz) != 2:
            raise RowsError(f"goto: {parts[0]!r} is not X,Z")
        for v in xz:
            number(v.lstrip("-"), kind)
        number(parts[2], kind)
    elif kind == "move":
        ints(arg, (2,), kind)
    elif kind in ("abs", "glide"):
        where, _, ms = arg.partition(":")
        ints(where, (2, 4), kind)
        if ms and not (kind == "glide" and ms.isdigit()):
            raise RowsError(f"{kind}: {ms!r} after the point is not milliseconds of a glide")
    elif kind == "place":
        if arg:
            text, _, where = arg.rpartition(":")
            if not text:
                raise RowsError(f"place: {arg!r} is not TEXT:X,Y")
            ints(where, (2,), kind)
    elif kind in ("click", "press", "release"):
        if arg not in ("", "left", "right", "middle"):
            raise RowsError(f"{kind}: {arg!r} is not left, right or middle")
    elif kind in ("keydown", "keyup"):
        if not arg or "+" in arg:
            raise RowsError(f"{kind}: {arg!r} is not one key")
    elif kind == "none":
        text, _, secs = arg.rpartition(":")
        if not text:
            raise RowsError(f"none: {arg!r} is not TEXT:SECS")
        number(secs, kind)
    elif kind == "unplug":
        if not arg:
            raise RowsError("unplug: no device id")
    elif kind == "plug":
        if not arg.partition(",")[0]:
            raise RowsError("plug: no device driver")
    elif kind == "link":
        name, _, state = arg.rpartition(":")
        if not name or state not in ("up", "down"):
            raise RowsError(f"link: {arg!r} is not NAME:up or NAME:down")
    elif kind == "rounds":
        done, _, rest = arg.partition(":")
        most, _, body = rest.partition(":")
        if not done or not most.isdigit() or int(most) < 1 or not body:
            raise RowsError(f"rounds: {arg!r} is not DONE:MOST:STEP;STEP")
        for sub in body.split(";"):
            if sub.partition(":")[0] in ("rounds", "expect", "absent"):
                raise RowsError(f"rounds: a round holds no {sub.partition(':')[0]} step")
            check_step(sub)
    elif kind == "power":
        if arg != "button":
            raise RowsError(f"power: {arg!r} is not button")
    elif kind == "reply":
        texts, _, words = arg.rpartition(":")
        if not words or not all(texts.split("|")):
            raise RowsError(f"reply: {arg!r} is not QUESTION|END|END:WORDS")
    elif kind in ("say", "type"):
        pass
    else:
        raise RowsError(f"{s!r}: no step of kind {kind!r}")
    if kind not in ("click", "press", "release", "regs", "say", "place") and not colon:
        raise RowsError(f"{kind}: needs a ':' and what follows it")


def parse(text):
    """The rows of a rows file; RowsError with the line number on the first
    thing wrong."""
    rows, seen = [], set()
    for n, raw in enumerate(text.splitlines(), 1):
        # A type: step types what it says, trailing spaces too.
        line = raw.lstrip()
        if not line.startswith("type:"):
            line = line.rstrip()
        if not line or line.startswith("#"):
            continue
        if line.startswith("["):
            close = line.find("]")
            if close < 0:
                raise RowsError(f"line {n}: a header with no ]")
            rid, title = line[1:close], line[close + 1:].strip()
            if not ID.match(rid):
                raise RowsError(f"line {n}: {rid!r} is not a row id (a-z 0-9 . _ -, up to 64)")
            if rid in seen:
                raise RowsError(f"line {n}: row {rid} twice")
            if rows and not rows[-1].steps:
                raise RowsError(f"line {rows[-1].line}: row {rows[-1].id} has no steps")
            seen.add(rid)
            rows.append(Row(rid, title, n))
            continue
        if not rows:
            raise RowsError(f"line {n}: a step before any [row]")
        try:
            check_step(line)
        except RowsError as e:
            raise RowsError(f"line {n}: {e}") from None
        rows[-1].steps.append(line)
    if not rows:
        raise RowsError("no rows")
    if not rows[-1].steps:
        raise RowsError(f"line {rows[-1].line}: row {rows[-1].id} has no steps")
    return rows


def render(rows):
    """A rows file that parses back to `rows`."""
    out = []
    for r in rows:
        out.append(f"[{r.id}] {r.title}".rstrip())
        out += r.steps
        out.append("")
    return "\n".join(out)


def since(serial, offset, upto=None):
    """What the serial log holds from byte `offset` on, up to byte `upto`."""
    try:
        with open(serial, "rb") as f:
            f.seek(offset)
            data = f.read() if upto is None else f.read(max(0, upto - offset))
    except FileNotFoundError:
        return ""
    return data.decode(errors="replace")


def size(serial):
    try:
        return os.path.getsize(serial)
    except FileNotFoundError:
        return 0


# What the kernel prints when a process ends with a code that is not 0
# (src/syscall/microkernel/process.rs, sys_exit): a command run at the
# Terminal's console is the process tool.<its first word>.
EXIT = re.compile(r"\[EXIT\] code=(\d+) tool\.([A-Za-z0-9._+-]+)")


def tools_of(steps):
    """The tools a row runs: the first word of each line it types."""
    return {s[5:].split()[0] for s in steps if s.startswith("type:") and s[5:].split()}


def exited(text, tools):
    """The first line of `text` in which one of `tools` ended with a code
    that is not 0, or None."""
    for m in EXIT.finditer(text):
        if m.group(1) != "0" and m.group(2) in tools:
            return m.group(0)
    return None


def expect(serial, offset, text, secs, clock=time.monotonic, sleep=time.sleep, tools=()):
    """True once TEXT is printed since `offset`; False when SECS pass first,
    or when one of the row's `tools` ends with a code that is not 0 before
    TEXT comes: what it would have printed will not come (expect_why)."""
    return expect_why(serial, offset, text, secs, clock, sleep, tools)[0]


def expect_why(serial, offset, text, secs, clock=time.monotonic, sleep=time.sleep, tools=()):
    """(met, why not): as expect, with the [EXIT] line of the tool that
    ended, or "" when the time ran out."""
    end = clock() + secs
    while True:
        printed = since(serial, offset)
        if text in printed:
            return True, ""
        if (line := exited(printed, tools)):
            return False, f"its tool ended before {text!r}: {line}"
        if clock() >= end:
            return False, ""
        sleep(0.5)


# What the kernel prints as it stops for good (src/boot/stop.rs, the panic
# handler, the fatal fault notice and the exception handlers): QEMU runs on,
# but the guest takes no more steps.
DEATH = re.compile(r"^[ \t]*(?:\[FATAL\] |\[PANIC |!!! KERNEL PANIC !!!)[^\r\n]*"
                   r"|(?:KERNEL PANIC|SYSTEM HALTED): [^\r\n]*", re.MULTILINE)


def kernel_death(text):
    """The first line of `text` in which the kernel stopped for good, or None."""
    m = DEATH.search(text)
    return m.group(0).strip() if m else None


# What a closed monitor socket raises: the machine is gone.
GONE = (ConnectionError, BrokenPipeError, EOFError)
# What QEMU's query-status says of a guest that cannot take another step.
STOPPED = ("guest-panicked", "internal-error", "io-error", "shutdown")


def machine_state(q):
    """None while the machine runs its guest; else why it is gone. A
    monitor that answers with no status is taken for a machine gone."""
    try:
        reply = q.cmd("query-status")
    except GONE as e:
        return f"{type(e).__name__}: {e}"
    state = reply.get("return", {}).get("status") if isinstance(reply, dict) else None
    if state is None:
        return f"query-status gave no status: {reply!r}"
    return f"the guest is {state}" if state in STOPPED else None


def run_rows(q, rows, out, serial, step, evidence, clock=time.time, sleep=time.sleep, monotonic=time.monotonic,
             dead=None, alive=machine_state, before=None, keep=None):
    """Take each row in turn on the machine behind `q`, with `step(q, s,
    dir, serial)` for nonos-drive's steps, `dir` the Path of the row's
    folder, writing one record per row to the open file `evidence` as it
    ends. `dead` says why there is no machine at all: every row is then
    an error, with that reason. `alive(q)` is None while the machine runs, else why it is gone.
    `keep(q, dir)` saves what a failed row leaves to look at.
    Returns the records; RowsError, before any row runs, when a row's folder
    already holds files."""
    full = [r.id for r in rows if (Path(out) / r.id).is_dir() and any((Path(out) / r.id).iterdir())]
    if full:
        raise RowsError(f"{out}: the folders of {', '.join(full)} hold files of an earlier run")
    records, gone, seen = [], dead, size(serial)
    for row in rows:
        rowdir = Path(out) / row.id
        rowdir.mkdir(parents=True, exist_ok=True)
        start, t0 = size(serial), clock()
        status, failed, reason = "pass", None, ""
        if gone and dead is not None and gone == dead:
            # No machine ever came up: an error of the run, not a row skipped.
            status, reason = "error", f"not run: no machine came up ({dead})"
        elif gone:
            status, reason = "skipped", f"not run: the machine was gone ({gone})"
        else:
            absent, tools = [], tools_of(row.steps)
            try:
                refused = before(q, row, serial) if before else None
            except GONE as e:
                gone = refused = f"{type(e).__name__}: {e}"
                status = "error"
            if refused:
                status, reason = status if status == "error" else "fail", refused
            for i, s in enumerate([] if refused else row.steps):
                kind, _, arg = s.partition(":")
                why = ""
                try:
                    if kind == "expect":
                        text, secs = text_and_secs(arg, kind, EXPECT_SECS)
                        ok, why = expect_why(serial, start, text, secs, monotonic, sleep, tools)
                    elif kind == "absent":
                        absent.append((i, arg))
                        ok = True
                    else:
                        ok = step(q, s, rowdir, serial)
                except GONE as e:
                    gone = f"{type(e).__name__}: {e}"
                    status, failed, reason = "error", i, gone
                    break
                except (Exception, SystemExit) as e:
                    status, failed, reason = "error", i, f"{type(e).__name__}: {e}"
                    break
                if not ok:
                    status, failed, reason = "fail", i, why or "did not happen"
                    break
            upto = size(serial)
            death = None if gone else kernel_death(since(serial, seen, upto))
            seen = upto
            if death:
                gone = f"the kernel stopped: {death}"
                wanted = any(text_and_secs(s.partition(":")[2], "expect", EXPECT_SECS)[0] in death
                             for s in row.steps if s.startswith(("expect:", "until:", "logged:")))
                if not wanted:
                    reason = f"the machine is gone: {gone}" + (f"; the step: {reason}" if reason else "")
                    status, failed = "error", len(row.steps) - 1 if failed is None else failed
            if not gone and (why := alive(q)):
                gone = why
                reason = f"the machine is gone: {why}" + (f"; the step: {reason}" if reason else "")
                status, failed = "error", len(row.steps) - 1 if failed is None else failed
            if status == "pass":
                printed = since(serial, start)
                for i, text in absent:
                    if text in printed:
                        status, failed, reason = "fail", i, f"{text!r} was printed"
                        break
        if status == "fail" and not gone and keep:
            keep(q, rowdir)
        end = size(serial)
        tail = since(serial, start, end).splitlines()[-TAIL:]
        record = {
            "row": row.id, "title": row.title, "status": status,
            "steps": len(row.steps),
            "failed_step": None if failed is None else {"n": failed + 1, "step": row.steps[failed]},
            "reason": reason,
            "started": stamp(t0), "seconds": round(clock() - t0, 3),
            "serial": {"from": start, "to": end}, "serial_tail": tail,
            "files": sorted(os.listdir(rowdir)),
        }
        evidence.write(json.dumps(record, sort_keys=True) + "\n")
        evidence.flush()
        records.append(record)
    return records


def stamp(t):
    return time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(t))


def summary(records):
    """Counts by status, and whether every row passed."""
    counts = {}
    for r in records:
        counts[r["status"]] = counts.get(r["status"], 0) + 1
    return counts, bool(records) and all(r["status"] == "pass" for r in records)

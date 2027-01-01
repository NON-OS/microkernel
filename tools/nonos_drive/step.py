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

"""One step of a drive: the forms nonos-drive's own help lists."""

import os
import re
import sys
import threading
import time

from qmp import let_go
from steps import until

from .batch import desktop_state
from .caption import say
from .dump import dump
from .glide import glide
from .plug import link, plug, power, unplug
from .steer import goto


class Wall:
    """The clock the waits of a step keep, and the taps of Awake with them:
    the time of the machine that drives. A test hands the module another
    (CLOCK), so a slow machine counts the same taps a fast one does."""

    def time(self):
        return time.time()

    def sleep(self, secs):
        time.sleep(secs)

    def wait(self, event, secs):
        """Whether `event` was set within `secs`."""
        return event.wait(secs)


CLOCK = Wall()


def rel(q, dx, dy):
    q.cmd("input-send-event", events=[
        {"type": "rel", "data": {"axis": "x", "value": dx}},
        {"type": "rel", "data": {"axis": "y", "value": dy}},
    ])


def absolute(q, x, y, w=1920, h=1080):
    """The pointer to pixel (x, y) of a w x h screen, for a machine with an
    absolute device (nonos-qemu --lane usb-tablet): QEMU's axes run 0 to 0x7fff."""
    scale = lambda v, n: max(0, min(0x7FFF, v * 0x7FFF // max(1, n - 1)))
    q.cmd("input-send-event", events=[
        {"type": "abs", "data": {"axis": "x", "value": scale(x, w)}},
        {"type": "abs", "data": {"axis": "y", "value": scale(y, h)}},
    ])


def press(q, button="left", down=True):
    """One mouse button held down, or let go with down=False: a drag is a
    press, moves, and a release."""
    event = {"type": "btn", "data": {"down": down, "button": button}}
    q.cmd("input-send-event", events=[event])


def key_event(q, name, down):
    """Key `name` (a QEMU qcode) put down, or let up with down=False, and
    nothing more: a key held down across other steps, a device pulled out
    with it held among them. False when QEMU refused the name."""
    event = {"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": name}}}
    reply = q.cmd("input-send-event", events=[event])
    ok = "error" not in reply
    if not ok:
        print(f"  key{'down' if down else 'up'} {name}: {reply['error'].get('desc', reply['error'])}",
              flush=True)
    return ok


def click(q, button="left"):
    for down in (True, False):
        press(q, button, down)
        time.sleep(0.08)


def count(serial, text):
    with open(serial, errors="replace") as f:
        return f.read().count(text)


def count_upto(serial, text, since):
    """How often TEXT is in the log before byte `since`; the whole log when
    `since` is None, or past the end of a log begun again."""
    try:
        with open(serial, "rb") as f:
            data = f.read()
    except FileNotFoundError:
        return 0
    if since is not None and since <= len(data):
        data = data[:since]
    return data.decode(errors="replace").count(text)


# Where each serial log ended when the step before the current one began,
# by log: what a `then:` step reads from.
BEGAN = {}
# When each step began, by log, as CLOCK keeps it: where a `within:` step
# counts from when its first line was already there.
BEGAN_AT = {}
# Where the line a `then:` step found ends, by log. A `then:` straight after
# another reads from there: the lines a key brings about can all come while
# the key step runs, and a second `then:` that read only from where the
# first began waited for good on a line already said (first-hour, the
# desktop shell spawned 32 lines after the consent its step waited for).
THEN_END = {}
# The step last taken, by log, and the steps that send the machine input.
# A key brings its line about while the key step still runs, so an `until:`
# straight after one of them reads from where that step began.
LAST = {}
INPUT = ("key", "hold", "type", "reply", "click", "press", "release", "keydown", "keyup")
# How long a `within:` step waits for its first line, and polls between
# reads: a fifth of a tenth of a second against a bound of seconds.
WITHIN_WAIT, WITHIN_POLL = 120.0, 0.02


def size(serial):
    """The length of the serial log; 0 for none, or for a drive run with no
    log at all."""
    try:
        return os.path.getsize(serial)
    except (OSError, TypeError):
        return 0


# The end of a program as the Terminal prints it, with the status it left.
ENDED = re.compile(rb"(?s)(.* ended with status )(\d+)\Z")


def ended_otherwise(needle, found):
    """The status a program left in `found` when `needle` waits for another
    of that same program, None while it has not ended or is not such a line:
    a program that has ended does not end a second time."""
    wanted = ENDED.match(needle)
    if not wanted:
        return None
    left = re.search(re.escape(wanted[1]) + rb"(\d+)[^\d]", found)
    return int(left[1]) if left and left[1] != wanted[2] else None


def then(serial, start, text, secs):
    """TEXT printed since `start`, within SECS: after a key, the line that
    key brings about, though it came while the key step still ran."""
    return then_at(serial, start, text, secs) is not None


def then_at(serial, start, text, secs):
    """`then`, with where in the log the line found ends: None when it did
    not come within SECS, or the program it waits for left another status."""
    end = CLOCK.time() + secs
    needle = text.encode(errors="replace")
    while True:
        try:
            with open(serial, "rb") as f:
                at = start if start <= os.path.getsize(serial) else 0
                f.seek(at)
                since = f.read()
                found = since.find(needle)
                if found >= 0:
                    return at + found + len(needle)
                status = ended_otherwise(needle, since)
                if status is not None:
                    print(f"  it ended with status {status} instead", flush=True)
                    return None
        except FileNotFoundError:
            pass
        if CLOCK.time() >= end:
            return None
        CLOCK.sleep(0.25)


def within(serial, start, since, first, second, secs=WITHIN_WAIT):
    """The seconds from FIRST to SECOND, both printed since `start`: None
    when FIRST did not come within SECS, inf when SECOND did not come after
    it within them. FIRST is timed from the read that first finds it; one
    already there at the first read is timed from `since`, when the step
    before began, so a gap is never counted shorter than it was."""
    end, seen_at, first_read = CLOCK.time() + secs, None, True
    while True:
        now = CLOCK.time()
        try:
            with open(serial, "rb") as f:
                f.seek(start if start <= os.path.getsize(serial) else 0)
                text = f.read().decode(errors="replace")
        except FileNotFoundError:
            text = ""
        at = text.find(first)
        if at >= 0:
            if seen_at is None:
                seen_at = since if first_read else now
            if second in text[at + len(first):]:
                return now - seen_at
        first_read = False
        if now >= end:
            return None if seen_at is None else float("inf")
        CLOCK.sleep(WITHIN_POLL)


def upto(serial, start, texts, secs):
    """The first of TEXTS printed since `start`, or None once SECS passed: a
    wait that ends as soon as a round says it is over, and is never a fault
    when it says nothing, as the fixed wait it stands for was not."""
    end = CLOCK.time() + secs
    while True:
        try:
            with open(serial, "rb") as f:
                f.seek(start if start <= os.path.getsize(serial) else 0)
                seen = f.read().decode(errors="replace")
                hit = next((t for t in texts if t in seen), None)
                if hit is not None:
                    return hit
        except FileNotFoundError:
            pass
        if CLOCK.time() >= end:
            return None
        CLOCK.sleep(0.25)


# Where the serial log stood when the last `upto` step began, by log: the
# start of the last round, which an `ends:` step judges.
ROUND = {}

# Where the next `upto` reads from, by log, when a `reply:` typed nothing:
# the round it judged is over, and its last line was said before the next
# wait began.
FROM = {}

# The shift of the pointer steps of a row (`place:`), by its serial log and its
# folder: a row of a batch writes into a folder of its own, so a shift taken
# in a row ends with it.
PLACE = {}
AT = re.compile(r" at (-?\d+),(-?\d+)")


def place(serial, out, arg):
    """A `place:TEXT:X,Y` step: the pointer steps after it were written for
    the window that the last line holding TEXT says opened at X,Y, and are
    moved by where it really opened (the line ends `at A,B`). With no line
    holding TEXT, or none saying where, the step did not happen. `place:`
    alone ends the shift: what follows is in screen places again."""
    key = (serial, str(out))
    if not arg:
        PLACE.pop(key, None)
        print("  place: pointer steps in screen places", flush=True)
        return True
    text, _, where = arg.rpartition(":")
    x, y = (int(v) for v in where.split(","))
    try:
        with open(serial, "rb") as f:
            log = f.read().decode(errors="replace")
    except FileNotFoundError:
        log = ""
    lines = [ln for ln in log.splitlines() if text in ln]
    found = AT.search(lines[-1][lines[-1].index(text) + len(text):]) if lines else None
    if not found:
        print(f"  place {text!r}: NOT SEEN with a place", flush=True)
        return False
    dx, dy = int(found.group(1)) - x, int(found.group(2)) - y
    PLACE[key] = (dx, dy)
    print(f"  place {text!r}: opened {dx:+d},{dy:+d} from where the steps were written", flush=True)
    return True


def shifted(arg, by):
    """The point of an abs: or glide: step moved by `by` (dx, dy), its grid
    and its time kept."""
    if not by:
        return arg
    point, colon, ms = arg.partition(":")
    numbers = point.split(",")
    try:
        numbers[0] = str(int(numbers[0]) + by[0])
        numbers[1] = str(int(numbers[1]) + by[1])
    except (ValueError, IndexError):
        return arg
    return ",".join(numbers) + colon + ms


def first_line(seen, texts):
    """The first line of `seen` that holds one of `texts`, and that text."""
    for line in seen.splitlines():
        hit = next((t for t in texts if t in line), None)
        if hit is not None:
            return hit, line.strip()
    return None, None


def ends(serial, start, texts, secs):
    """How the last round ended, read from `start`: the first line said of
    TEXTS and the text it holds, or (None, the last line of the log) once
    SECS passed. Only the first text is a pass; a round that stopped with
    another one is over, and waiting on for the first would wait for a
    line no one is left to say."""
    end, seen = CLOCK.time() + secs, ""
    while True:
        try:
            with open(serial, "rb") as f:
                f.seek(start if start <= os.path.getsize(serial) else 0)
                seen = f.read().decode(errors="replace")
        except FileNotFoundError:
            pass
        hit, line = first_line(seen, texts)
        if hit is not None:
            return hit, line
        if CLOCK.time() >= end:
            lines = seen.strip().splitlines()
            return None, lines[-1].strip() if lines else "nothing"
        CLOCK.sleep(0.25)


def reply(serial, texts):
    """What a `reply:` step reads of the last round, from where its `upto`
    began: whether its first line of TEXTS is the question, the first text,
    and that line. A round that ended another way asked nothing, and what
    would be typed as the answer goes to whatever is in front instead."""
    start = ROUND.get(serial, 0)
    try:
        with open(serial, "rb") as f:
            f.seek(start if start <= os.path.getsize(serial) else 0)
            seen = f.read().decode(errors="replace")
    except FileNotFoundError:
        seen = ""
    hit, line = first_line(seen, texts)
    return hit is not None and hit == texts[0], line


def logged(serial, text, secs):
    """TEXT anywhere in the serial log of this boot, from its first byte,
    within SECS: a line printed before the step began counts, where until:
    counts only what is printed after it begins."""
    end = CLOCK.time() + secs
    while True:
        try:
            with open(serial, "rb") as f:
                if text in f.read().decode(errors="replace"):
                    return True
        except FileNotFoundError:
            pass
        if CLOCK.time() >= end:
            return False
        CLOCK.sleep(0.25)


def desktop(serial, secs):
    """The desktop up and not behind its lock screen, by the whole log,
    within SECS; else what it is instead."""
    end = CLOCK.time() + secs
    while True:
        try:
            with open(serial, "rb") as f:
                state = desktop_state(f.read().decode(errors="replace"))
        except FileNotFoundError:
            state = "no desktop"
        if state == "desktop" or CLOCK.time() >= end:
            return state
        CLOCK.sleep(0.25)


def after(serial, text, secs, since=None):
    """TEXT once more than when the step began: a line every install says.
    With `since`, once more than up to that place in the log: straight after
    a key, the line that key brings about can come while the key step still
    runs, and counted as there already, it was waited for in vain (a volume
    key said its level before the step after it began, and the row failed
    as if the key had been lost)."""
    seen, end = count_upto(serial, text, since), CLOCK.time() + secs
    while CLOCK.time() < end:
        if count(serial, text) > seen:
            return True
        CLOCK.sleep(1)
    return False


def seek(q, serial, groups, text, secs):
    """Hold each of `groups` in turn in short pulses until TEXT shows once
    more than when the step began and is still the last of its kind, or
    `secs` pass: a walk to a place that does not depend on how fast the
    machine draws its frames. Single keys taken in turn (d,s) walk between
    their diagonals evenly; a chord does not quite, as its keys are pressed
    and let go at different times."""
    seen, end, n = count(serial, text), time.time() + secs, 0
    while time.time() < end:
        # QEMU presses a chord's keys in order and lets them go in reverse,
        # so the first key is held alone at both ends of a pulse and a
        # diagonal walk drifts its way. Every other pulse is pressed in the
        # other order, so the drift of one undoes the other's.
        keys = groups[n % len(groups)]
        q.key(*(keys if (n // len(groups)) % 2 == 0 else keys[::-1]), hold_ms=200)
        n += 1
        time.sleep(let_go(len(keys), 200))
        # A let-go that reaches the machine late walks on past the place, so
        # it counts only once the figure is still there after the pulses.
        now = count(serial, text)
        if now > seen and stays(serial, text):
            return True
        seen = now
    return False


def stays(serial, text):
    """The last line of TEXT's kind, after a moment, is still TEXT: a place
    reached is the last one the figure came near."""
    time.sleep(1.5)
    kind = " ".join(text.split()[:2])
    with open(serial, errors="replace") as f:
        last = [l for l in f.read().splitlines() if l.startswith(kind)]
    return bool(last) and text in last[-1]


def sent(reply, keys):
    """Whether QEMU took a key step's keys. A name QEMU does not know (its
    qcode for ` is grave_accent, not grave) is refused, and a run that went
    on would act as if the keys were pressed when nothing was."""
    if isinstance(reply, dict) and "error" in reply:
        print(f"  key {keys!r}: QEMU refused it: {reply['error'].get('desc', reply['error'])}", flush=True)
        return False
    return True


def shot(reply, path):
    """Whether QEMU took a shot step's screendump: a reply that is an error,
    or no file where it was asked to write one, is a shot not taken, and a
    run that went on would show no picture for the step it names."""
    if isinstance(reply, dict) and "error" in reply:
        print(f"  shot {path.name}: QEMU refused it: {reply['error'].get('desc', reply['error'])}", flush=True)
        return False
    if not path.is_file() or path.stat().st_size == 0:
        print(f"  shot {path.name}: no picture was written", flush=True)
        return False
    print(f"  shot {path.name}", flush=True)
    return True


def subtitle(text, film):
    """A `say:` step: the drive's log names it; a drive filmed (`film`, a
    record.Film) draws it from the next frame on and notes when, in the
    video, it came up."""
    at = ""
    if film is not None:
        say(film.caption, text)
        at = f" at {film.cue(text)}"
    print((f"  say {text!r}" if text else "  say: caption cleared") + at, flush=True)


# A wait that sends no key leaves the machine idle, and the shell locks the
# screen after the auto-lock time of its policy (5 minutes by default,
# capsule_policy store/defaults): what the next step types then goes to the
# lock screen. A lone Shift every KEEP_AWAKE_S types nothing and counts as
# input, so a long wait leaves the screen as it found it.
KEEP_AWAKE_S = 120
WAITING = ("then", "logged", "upto", "ends", "after", "until", "none", "wait", "pause", "within")


class Locked:
    """`q` with its calls one at a time, so a tap of Awake never meets a
    call of the step on the same QMP socket."""

    def __init__(self, q):
        self._q, self._lock = q, threading.Lock()

    def __getattr__(self, name):
        attr = getattr(self._q, name)
        if not callable(attr):
            return attr

        def call(*a, **k):
            with self._lock:
                return attr(*a, **k)
        return call


class Awake:
    """Taps Shift on `q` every KEEP_AWAKE_S while the step it holds runs."""

    def __init__(self, q, every=None):
        self.q, self.every, self.stop, self.taps = q, every or KEEP_AWAKE_S, threading.Event(), 0
        self.thread = threading.Thread(target=self.tap, daemon=True)

    def tap(self):
        while not CLOCK.wait(self.stop, self.every):
            try:
                self.q.key("shift")
                self.taps += 1
            except Exception:  # noqa: BLE001 - the step itself says what failed
                return

    def __enter__(self):
        if callable(getattr(self.q, "key", None)):
            self.thread.start()
        return self

    def __exit__(self, *_):
        self.stop.set()
        if self.thread.is_alive():
            self.thread.join()


# A step that waits for a line can wait many minutes over a log that says
# nothing (a core fetched over Tor, a join over a slow circuit). After
# QUIET_S with no byte on the serial, Quiet prints which line it waits for,
# so the output of the drive shows where a long run stands.
QUIET_S = 60
NAMED = ("then", "logged", "after", "until", "upto", "ends")


def awaited(s):
    """The text a waiting step `s` waits for, None for a step that waits for
    none: its argument with a trailing :SECONDS taken off."""
    kind, _, arg = s.partition(":")
    if kind not in NAMED:
        return None
    text, _, secs = arg.rpartition(":")
    return text if secs.isdigit() else arg


class Quiet:
    """Says once every QUIET_S of silence on `serial` which `text` the step
    it holds still waits for."""

    def __init__(self, serial, text, every=None):
        self.serial, self.text, self.every = serial, text, every or QUIET_S
        self.began = self.heard = CLOCK.time()
        self.last, self.said = size(serial), 0
        self.stop = threading.Event()
        self.thread = threading.Thread(target=self.watch, daemon=True)

    def look(self, now):
        """The line to say at `now`, None while the serial has grown within
        the last QUIET_S."""
        grown = size(self.serial)
        if grown != self.last:
            self.last, self.heard = grown, now
            return None
        if now - self.heard < self.every:
            return None
        log = os.path.join(os.path.basename(os.path.dirname(self.serial)), os.path.basename(self.serial))
        return (f"  still waiting for {self.text!r}: nothing on {log} for {now - self.heard:.0f} s, "
                f"{now - self.began:.0f} s into the step")

    def watch(self):
        while not CLOCK.wait(self.stop, self.every):
            line = self.look(CLOCK.time())
            if line:
                print(line, flush=True)
                self.said += 1

    def __enter__(self):
        if self.text is not None and self.serial:
            self.thread.start()
        return self

    def __exit__(self, *_):
        self.stop.set()
        if self.thread.is_alive():
            self.thread.join()


def rounds(q, arg, out, serial, film=None):
    """A `rounds:DONE:MOST:STEP;STEP;...` step: the steps after the second
    colon, one round, again and again until DONE has been printed since the
    first round began, at most MOST rounds. A run that stops in batches and
    goes on with a resume is so driven to its end, however many batches it
    takes; a sub-step that did not happen ends the step, and the `ends:`
    after it judges the last round."""
    done, most, body = arg.split(":", 2)
    began = size(serial)
    for n in range(int(most)):
        if then(serial, began, done, 0):
            break
        print(f"  round {n + 1}", flush=True)
        if not all(run(q, s, out, serial, film) for s in body.split(";")):
            return False
    print(f"  rounds {done!r}: {'seen' if then(serial, began, done, 0) else 'not seen'}", flush=True)
    return True


def run(q, s, out, serial, film=None):
    """Take step `s`; False when it did not happen. `film` is the Film of a
    drive filmed (record.py), None for one that is not. A step that waits
    keeps the machine awake while it does (Awake)."""
    if s.partition(":")[0] in WAITING and q is not None:
        q = Locked(q)
        with Awake(q), Quiet(serial, awaited(s)):
            return take(q, s, out, serial, film)
    return take(q, s, out, serial, film)


def begin(serial, kind):
    """A step of `kind` begins: the place in the log a wait behind it reads
    from. Also for a tool that types for itself."""
    LAST[serial], BEGAN[serial], BEGAN_AT[serial] = kind, size(serial), CLOCK.time()


def take(q, s, out, serial, film=None):
    """Take step `s` (run)."""
    kind, _, arg = s.partition(":")
    after_then = LAST.get(serial) == "then"
    sent_input = LAST.get(serial) in INPUT
    before, before_at = BEGAN.get(serial, 0), BEGAN_AT.get(serial, CLOCK.time())
    begin(serial, kind)
    if kind == "within":
        texts, _, bound = arg.rpartition(":")
        first, second = texts.split("|", 1)
        gap = within(serial, before, before_at, first, second)
        ok = gap is not None and gap <= float(bound)
        said = "the first never came" if gap is None else "the second never came" if gap == float("inf") \
            else f"{gap:.2f} s"
        print(f"  within {bound} s, {first!r} to {second!r}: {said}{'' if ok else ', TOO SLOW'}", flush=True)
        if not ok:
            dump(q, out)
        return ok
    if kind == "then":
        timed = arg.rsplit(":", 1)[-1].isdigit()
        text, _, secs = arg.rpartition(":") if timed else (arg, "", "600")
        start = min(before, THEN_END[serial]) if after_then and serial in THEN_END else before
        ok = then(serial, start, text, float(secs or 600))
        found = then_at(serial, start, text, 0) if ok else None
        THEN_END[serial] = size(serial) if found is None else found
        print(f"  then {text!r}: {'seen' if ok else 'NOT SEEN'}", flush=True)
        if not ok:
            dump(q, out)
        return ok
    if kind == "rounds":
        return rounds(q, arg, out, serial, film)
    if kind == "upto":
        start = ROUND[serial] = FROM.pop(serial, before)
        texts, _, secs = arg.rpartition(":")
        hit = upto(serial, start, texts.split("|"), float(secs))
        print(f"  upto {texts!r}: {hit or 'none in ' + secs + ' s'}", flush=True)
        return True
    if kind == "ends":
        texts, _, secs = arg.rpartition(":")
        want = texts.split("|")
        hit, line = ends(serial, ROUND.get(serial, before), want, float(secs))
        ok = hit == want[0]
        why = "seen" if ok else f"NOT SEEN, the round ended on: {line}" if hit \
            else f"NOT SEEN in {secs} s, the last line: {line}"
        print(f"  ends {want[0]!r}: {why}", flush=True)
        if not ok:
            dump(q, out)
        return ok
    if kind == "after":
        timed = arg.rsplit(":", 1)[-1].isdigit()
        text, _, secs = arg.rpartition(":") if timed else (arg, "", "600")
        ok = after(serial, text, float(secs or 600), before if sent_input else None)
        print(f"  after {text!r}: {'seen' if ok else 'NOT SEEN'}", flush=True)
        if not ok:
            dump(q, out)
        return ok
    if kind == "until":
        timed = arg.rsplit(":", 1)[-1].isdigit()
        text, _, secs = arg.rpartition(":") if timed else (arg, "", "600")
        ok = sent_input and then(serial, before, text, 0) or until(serial, text, float(secs or 600)) \
            or sent_input and then(serial, before, text, 0)
        print(f"  until {text!r}: {'seen' if ok else 'NOT SEEN'}", flush=True)
        if not ok:
            dump(q, out)
        return ok
    if kind == "desktop":
        state = desktop(serial, float(arg or 0))
        ok = state == "desktop"
        why = {"locked": "the lock screen is up", "no desktop": "the desktop shell has not started"}.get(state, "")
        print(f"  desktop: {'up' if ok else 'NOT UP, ' + why}", flush=True)
        if not ok:
            dump(q, out)
        return ok
    if kind == "logged":
        timed = arg.rsplit(":", 1)[-1].isdigit()
        text, _, secs = arg.rpartition(":") if timed else (arg, "", "0")
        ok = logged(serial, text, float(secs or 0))
        print(f"  logged {text!r}: {'in the log' if ok else 'NOT IN THE LOG'}", flush=True)
        if not ok:
            dump(q, out)
        return ok
    if kind == "none":
        text, _, secs = arg.rpartition(":")
        ok = not then(serial, BEGAN[serial], text, float(secs))
        print(f"  none {text!r} for {secs} s: {'none came' if ok else 'IT CAME'}", flush=True)
        if not ok:
            dump(q, out)
        return ok
    if kind in ("wait", "pause"):
        CLOCK.sleep(float(arg))
    elif kind == "say":
        subtitle(arg, film)
    elif kind == "shot":
        if not shot(q.shot(str(out / f"{arg}.png")), out / f"{arg}.png"):
            return False
    elif kind == "key":
        keys = arg.split("+")
        if not sent(q.key(*keys), arg):
            return False
        time.sleep(let_go(len(keys), least=0.3))
    elif kind == "hold":
        keys, _, ms = arg.rpartition(":")
        names = keys.split("+")
        if not sent(q.key(*names, hold_ms=int(ms)), keys):
            return False
        time.sleep(let_go(len(names), int(ms), least=int(ms) / 1000 + 0.3))
    elif kind == "seek":
        keys, text, secs = arg.split(":", 2)
        ok = seek(q, serial, [k.split("+") for k in keys.split(",")], text, float(secs))
        print(f"  seek {text!r}: {'reached' if ok else 'NOT REACHED'}", flush=True)
        if not ok:
            dump(q, out)
        return ok
    elif kind == "goto":
        point, text, secs = arg.split(":", 2)
        x, z = (float(v) for v in point.split(","))
        ok = goto(q, serial, (x, z), text, float(secs))
        print(f"  goto {text!r}: {'reached' if ok else 'NOT REACHED'}", flush=True)
        if not ok:
            dump(q, out)
        return ok
    elif kind == "type":
        q.type_text(arg)
    elif kind == "reply":
        texts, _, words = arg.rpartition(":")
        asked, line = reply(serial, texts.split("|"))
        if not asked:
            FROM[serial] = ROUND.get(serial, before)
            print(f"  reply {words!r}: nothing typed, the round ended on: {line or 'no line of it'}", flush=True)
            return True
        q.type_text(words)
        if not sent(q.key("ret"), "ret"):
            return False
        print(f"  reply {words!r}: typed to: {line}", flush=True)
        time.sleep(0.3)
    elif kind == "move":
        dx, dy = (int(v) for v in arg.split(","))
        rel(q, dx, dy)
        time.sleep(0.1)
    elif kind == "place":
        return place(serial, out, arg)
    elif kind in ("abs", "glide"):
        glide(q, shifted(arg, PLACE.get((serial, str(out)))), kind == "glide", absolute)
    elif kind == "click":
        click(q, arg or "left")
    elif kind in ("press", "release"):
        press(q, arg or "left", kind == "press")
        time.sleep(0.08)
    elif kind == "regs":
        dump(q, out, f"regs-{arg or 'now'}.txt")
    elif kind in ("keydown", "keyup"):
        if not key_event(q, arg, kind == "keydown"):
            return False
        time.sleep(0.08)
    elif kind == "unplug":
        return unplug(q, arg)
    elif kind == "plug":
        return plug(q, arg)
    elif kind == "link":
        return link(q, arg)
    elif kind == "power":
        return power(q, arg)
    else:
        sys.exit(f"nonos-drive: unknown step {s!r}")
    return True

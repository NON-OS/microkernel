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
"""What a row must have printed to pass: its `pass` list in rows.toml, read
against the row's own span of the serial log once its steps are done.

A row's steps only wait: `until:SUMMARY total` is met by a suite that ran
nothing or failed every test. So each row names what its tests print when
they pass, and every condition of the list must hold:

    summary      the last `SUMMARY total T pass P fail F ...` line: P more
                 than 0, F and every crash and timeout 0, and the counts it
                 gives adding up to T; with `known K` (libc-test), the
                 XFAIL cases exactly the cases of its printed known list
    line:TEXT    TEXT was printed
    boot:TEXT    TEXT was printed by the boot the row ran on, from its first
                 line up to the end of the row: for a line a service says
                 once as the machine starts, which a row sharing a boot
                 comes after (the logged:TEXT step of the row reads the same)
    regex:RE     RE matches what was printed
    none:TEXT    TEXT was not printed
    most:N:TEXT  TEXT was printed at most N times (N a whole number, 1 or
                 more): a line said once is not said again, so a service
                 that started again, or says a line in a loop, fails
    expected:F   the cases of F, a file of the repository with one
                 PASS, FAIL or SKIP line a case and its SUMMARY (the
                 reference run of the suite), each ran, and every case F
                 says passes passed; a case F says fails may fail. A run
                 shorter than F, a case F names that did not run, or a
                 failure F does not name fails the row; a case F says fails
                 that passed is said, and the row passes.

A suite with failures known on its reference run can only fail `summary`;
`expected` holds it to the failures the repository names."""

import re
from pathlib import Path

from nonos_libc_compare import parse

ROOT = Path(__file__).resolve().parents[2]
SUMMARY = re.compile(r"SUMMARY total (\d+)((?: [a-z]+ \d+)*)")
KINDS = ("summary", "line", "boot", "regex", "none", "most", "expected")
FAILING = ("fail", "crash", "timeout", "unfinished")


class JudgeError(ValueError):
    pass


def check(cond):
    """Refuse a condition that could not be judged, with why."""
    kind, colon, arg = cond.partition(":")
    if kind == "summary" and not colon:
        return
    if kind not in KINDS[1:] or not colon or not arg:
        raise JudgeError(f"{cond!r} is not summary, line:TEXT, boot:TEXT, regex:RE, none:TEXT, most:N:TEXT or expected:FILE")
    if kind == "most":
        most(cond)
    if kind == "expected":
        reference(arg)
    if kind == "regex":
        try:
            re.compile(arg)
        except re.error as e:
            raise JudgeError(f"{cond!r}: {e}") from None


def most(cond):
    """(N, TEXT) of a `most:N:TEXT` condition; JudgeError when N is not a
    whole number of 1 or more or TEXT is empty."""
    n, colon, text = cond.partition(":")[2].partition(":")
    if not colon or not text or not n.isdigit() or int(n) < 1:
        raise JudgeError(f"{cond!r} is not most:N:TEXT with N a whole number of 1 or more")
    return int(n), text


def summary(text):
    """None when the last summary line says every test passed; else why not."""
    found = SUMMARY.findall(text)
    if not found:
        return "no SUMMARY total line"
    total, rest = found[-1]
    counts = {k: int(v) for k, v in re.findall(r" ([a-z]+) (\d+)", rest)}
    line = f"SUMMARY total {total}{rest}"
    if "pass" not in counts or "fail" not in counts:
        return f"{line!r} gives no pass and fail counts"
    if counts["pass"] == 0:
        return f"{line!r}: no test passed"
    bad = [f"{k} {counts[k]}" for k in ("fail", "crash", "timeout") if counts.get(k)]
    if bad:
        return f"{line!r}: {', '.join(bad)}"
    if sum(counts.values()) != int(total):
        return f"{line!r}: the counts do not add up to the total"
    if "known" in counts:
        return known(text, counts["known"], line)
    return None


# libc-test names each case it knows to fail, with why, before its first
# case ("KNOWN name: why"), and each such case that failed so ("XFAIL name").
KNOWN_LISTED = re.compile(r"^(?:\[\S+\]\s*)?KNOWN (\S+): ", re.M)
KNOWN_FAILED = re.compile(r"^(?:\[\S+\]\s*)?XFAIL (\S+) ", re.M)


def known(text, count, line):
    """None when the known failures are exactly the cases the list names,
    each failing; else why not. A listed case that passed is a FAIL of the
    run, so the list shrinks as cases are fixed."""
    listed, failed = set(KNOWN_LISTED.findall(text)), set(KNOWN_FAILED.findall(text))
    if not listed:
        return f"{line!r}: known {count}, and no known list was printed"
    if failed != listed:
        gone = sorted(listed - failed)
        extra = sorted(failed - listed)
        return f"{line!r}: the known failures are not the list" + \
            (f"; listed and not failing so: {', '.join(gone)}" if gone else "") + \
            (f"; failing so and not listed: {', '.join(extra)}" if extra else "")
    if count != len(listed):
        return f"{line!r}: known {count}, and the list names {len(listed)}"
    return None


def reference(path):
    """The verdict of each case of the reference file `path` and its total;
    JudgeError when it names no case or gives no SUMMARY."""
    try:
        cases, total = parse.verdicts((ROOT / path).read_text())
    except OSError as e:
        raise JudgeError(f"expected:{path}: {e}") from None
    if not cases or total is None or total != len(cases):
        raise JudgeError(f"expected:{path}: no case, or a SUMMARY that does not count its cases")
    return cases, total


def against(path, text):
    """(why the run of `text` falls short of the reference `path` or None,
    the cases the reference fails that passed)."""
    ref, total = reference(path)
    run, summ = parse.report(text)
    if summ is None:
        return "no complete SUMMARY line", []
    if summ.total < total:
        return f"the run counts {summ.total} cases, the reference {total}", []
    missing = sorted(n for n in ref if n not in run)
    if missing:
        return f"{len(missing)} cases of {path} did not run: {', '.join(missing[:5])}", []
    lost = sorted(n for n, k in ref.items() if k == "pass" and run[n] != "pass")
    new = sorted(n for n, k in run.items() if k in FAILING and n not in ref)
    if lost or new:
        named = [f"{n} {run[n]}" for n in lost + new]
        return f"{len(named)} cases fail that {path} does not: {', '.join(named[:5])}", []
    if not any(k == "pass" for k in run.values()):
        return "no case passed", []
    return None, sorted(n for n, k in ref.items() if k in FAILING and run[n] == "pass")


def verdict(conds, text, boot=""):
    """(True, note) when every condition holds of `text`, the span of the row,
    and each boot:TEXT of `boot`, the log of the boot up to the row end; the
    note names any case a reference fails that passed; else (False, why)."""
    if not conds:
        return False, "nothing says what this row prints when it passes"
    notes = []
    for cond in conds:
        kind, _, arg = cond.partition(":")
        if kind == "expected":
            why, gained = against(arg, text)
            notes += [f"passes now where {arg} fails: {', '.join(gained)}"] if gained else []
        elif kind == "summary":
            why = summary(text)
        elif kind == "line":
            why = None if arg in text else f"{arg!r} was not printed"
        elif kind == "boot":
            why = None if arg in boot else f"{arg!r} was not printed by the boot"
        elif kind == "regex":
            why = None if re.search(arg, text) else f"nothing printed matches {arg!r}"
        elif kind == "none":
            why = f"{arg!r} was printed" if arg in text else None
        elif kind == "most":
            n, said = most(cond)
            times = text.count(said)
            why = f"{said!r} was printed {times} times, more than {n}" if times > n else None
        else:
            why = f"{cond!r} is no condition"
        if why:
            return False, why
    return True, "; ".join(notes)

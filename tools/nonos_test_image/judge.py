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
                 gives adding up to T
    line:TEXT    TEXT was printed
    regex:RE     RE matches what was printed
    none:TEXT    TEXT was not printed"""

import re

SUMMARY = re.compile(r"SUMMARY total (\d+)((?: [a-z]+ \d+)*)")
KINDS = ("summary", "line", "regex", "none")


class JudgeError(ValueError):
    pass


def check(cond):
    """Refuse a condition that could not be judged, with why."""
    kind, colon, arg = cond.partition(":")
    if kind == "summary" and not colon:
        return
    if kind not in KINDS[1:] or not colon or not arg:
        raise JudgeError(f"{cond!r} is not summary, line:TEXT, regex:RE or none:TEXT")
    if kind == "regex":
        try:
            re.compile(arg)
        except re.error as e:
            raise JudgeError(f"{cond!r}: {e}") from None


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
    return None


def verdict(conds, text):
    """(True, "") when every condition holds of `text`; else (False, why)."""
    if not conds:
        return False, "nothing says what this row prints when it passes"
    for cond in conds:
        kind, _, arg = cond.partition(":")
        if kind == "summary":
            why = summary(text)
        elif kind == "line":
            why = None if arg in text else f"{arg!r} was not printed"
        elif kind == "regex":
            why = None if re.search(arg, text) else f"nothing printed matches {arg!r}"
        elif kind == "none":
            why = f"{arg!r} was printed" if arg in text else None
        else:
            why = f"{cond!r} is no condition"
        if why:
            return False, why
    return True, ""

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

"""A hardware report read into matrix evidence rows.

  python3 -m hwmatrix report FILE...

A report (docs/hardware/hwreport.md) is checked whole, line by line, and
refused by the first line that is wrong: an unknown kind, a field out of
its grammar, a log line or census reason holding a value the scrub masks,
a count that does not match. A refused report gives no rows. A row holds
only fields read from fixed grammars; no log text and no reason text of a
report is ever carried into one."""

from collections import namedtuple

from .report_grammar import HEADER, PATTERNS, kind_word, leaks

Row = namedtuple("Row", "cpu chip cls driver state reason census build image")
FIELDS = Row._fields


class ReportRefused(ValueError):
    """Why a report gave no rows, and on which line, counted from 1."""

    def __init__(self, line, why):
        super().__init__(f"line {line}: {why}")
        self.line, self.why = line, why


def cpu_of(eax):
    """Family and model from leaf 1 EAX, as `06/9e`."""
    v = int(eax, 16)
    family, model = (v >> 8) & 0xF, (v >> 4) & 0xF
    if family in (0x6, 0xF):
        model |= ((v >> 16) & 0xF) << 4
    if family == 0xF:
        family += (v >> 20) & 0xFF
    return f"{family:02x}/{model:02x}"


def lines_of(text):
    """Each line with its number and the match of its kind, all checked."""
    if not text.endswith("\n"):
        raise ReportRefused(text.count("\n") + 1, "the report does not end with a newline")
    lines = text[:-1].split("\n")
    if lines[0] != HEADER:
        raise ReportRefused(1, f"the first line is not {HEADER!r}")
    seen = {}
    for n, line in enumerate(lines[1:], start=2):
        kind = line.split(" ", 1)[0]
        pattern = PATTERNS.get(kind)
        if pattern is None:
            raise ReportRefused(n, f"unknown line kind {kind_word(line)!r}")
        m = pattern.fullmatch(line)
        if m is None:
            raise ReportRefused(n, f"a {kind} line out of its grammar")
        if kind == "bench" and int(m.group("runs")) > 0xFFFFFFFF:
            raise ReportRefused(n, "a bench line out of its grammar")
        if kind in ("log", "census") and leaks(m.group("text" if kind == "log" else "why")):
            raise ReportRefused(n, f"a {kind} line holds a value the scrub masks")
        place = {"build": 2, "posture": 3}.get(kind)
        if (place is not None and n != place) or (n in (2, 3) and kind not in ("build", "posture")):
            raise ReportRefused(n, f"a {kind} line out of its place")
        if kind in ("cpu", "tpm", "image", "build", "posture") and kind in seen:
            raise ReportRefused(n, f"a second {kind} line")
        seen[kind] = m
        if kind == "end":
            if int(m.group("count")) != n - 1:
                raise ReportRefused(n, "the end line does not count the lines before it")
            if n != len(lines):
                raise ReportRefused(n + 1, "a line after the end line")
        yield n, kind, m
    if "end" not in seen:
        raise ReportRefused(len(lines), "the report has no end line")


def rows(text):
    """The rows of one report: one a driver line, then one a PCI function no
    driver line names. Refuses the whole report on any wrong line."""
    found = list(lines_of(text))
    one = {k: m for _, k, m in found if k in ("build", "cpu", "image")}
    verdicts = [m.group("verdict") for _, k, m in found if k == "census" and m.group("verdict")]
    classes = {m.group("id"): m.group("cls") for _, k, m in found if k == "pci"}
    common = {
        "cpu": cpu_of(one["cpu"].group("eax")) if "cpu" in one else "-",
        "census": verdicts[-1] if verdicts else "-",
        "build": one["build"].group("commit"),
        "image": one["image"].group("digest") if "image" in one else "-",
    }
    driven = set()
    for _, kind, m in found:
        if kind == "driver":
            chip = m.group("id")
            driven.add(chip)
            state = "bound" if m.group("bound") else "failed"
            yield Row(chip=chip, cls=classes.get(chip, "-"), driver=m.group("name"), state=state,
                      reason=m.group("reason") or "-", **common)
    for chip, cls in classes.items():
        if chip not in driven:
            yield Row(chip=chip, cls=cls, driver="-", state="none", reason="-", **common)


def read(path):
    """Every row of the report at `path`, or ReportRefused."""
    with open(path, "rb") as f:
        data = f.read()
    try:
        text = data.decode("ascii")
    except UnicodeDecodeError as e:
        raise ReportRefused(data[:e.start].count(b"\n") + 1, "a byte outside ASCII") from None
    return list(rows(text))

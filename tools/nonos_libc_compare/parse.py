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
"""One runner log as the last verdict of each test. A line may carry the
the bracketed prefixes of serial console; the verdict words are the runner. A test
that a resume reports again keeps the later verdict; one that started and
reported nothing is "unfinished"."""

import re

# Only bracketed console prefixes may come before the word of the runner, so a
# the message of test that says FAIL is not read as a verdict.
PREFIX = r"^(?:\[[^\]]*\]\s*)*"
VERDICT = re.compile(PREFIX + r"(PASS|FAIL|CRASH|TIMEOUT|SKIP) ([^\s:]+)(.*)$")
STARTED = re.compile(PREFIX + r"RUN \d+ (\S+)\s*$")
SUMMARY = re.compile(PREFIX + r"SUMMARY total (\d+)")
ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")


def verdicts(text):
    """{test: pass|fail|crash|timeout|skip|unfinished}, and the SUMMARY total or None."""
    out, total = {}, None
    for raw in text.splitlines():
        line = ANSI.sub("", raw).rstrip("\r")
        m = VERDICT.search(line)
        if m:
            word, name, rest = m.groups()
            kind = word.lower()
            if kind == "fail" and "timed out" in rest:
                kind = "timeout"
            out[name] = kind
            continue
        m = STARTED.search(line)
        if m:
            out.setdefault(m.group(1), "unfinished")
            continue
        m = SUMMARY.search(line)
        if m:
            total = int(m.group(1))
    return out, total

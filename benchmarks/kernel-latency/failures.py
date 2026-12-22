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
"""Every failure of a run: a run that did not run (its build or its boot
failed, and the runner says why), a log that holds no latency line at
all, and every line that says FAIL, whatever printed it: a case of this
harness, an O-K probe, or a check the booted image runs on its way to its
figures. A system whose runs all failed would otherwise only be missing
from the table; a figure taken from a boot where something failed is
read beside that failure, never alone. The run lists them all and ends
non-zero."""

import re

WORD = re.compile(r"\bFAIL(?:ED|S|URE)?\b")
# A line of a case, figure or failure, as src/summary.rs reads it.
CASE = re.compile(r"^\S+ latency .+: ", re.M)


def lines(text):
    """The lines of `text` that hold FAIL, FAILED, FAILS or FAILURE as a
    word, in capitals as the checks print it, trailing blanks and
    carriage returns removed; the kernel log a Linux guest prints is read
    for where its boot time went, not judged."""
    return [l.rstrip() for l in text.splitlines() if WORD.search(l) and not l.startswith("LINUX dmesg ")]


def section(logs):
    """The summary section for `logs`, each a (label, path, text, why), `why`
    the runner's reason the run failed or None, and the number of failures
    it lists."""
    found = []
    for label, path, text, why in logs:
        name = f"- {label}, {path.rsplit('/', 1)[-1]}:"
        if why:
            found.append(f"{name} the run failed: {why}")
        if not CASE.search(text):
            found.append(f"{name} the log holds no latency line")
        found += [f"{name} `{l.strip()}`" for l in lines(text)]
    if not found:
        return "No run failed, and no line of any run says FAIL.\n", 0
    return "\n".join([f"{len(found)} failures:", "", *found]) + "\n", len(found)

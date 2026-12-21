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
"""Every line of a run that says FAIL, whatever printed it: a case of this
harness, an O-K probe, or a check the booted image runs on its way to its
figures. A figure taken from a boot where something failed is read beside
that failure, never alone, so the run lists them all and ends non-zero."""

import re

WORD = re.compile(r"\bFAIL(?:ED|S|URE)?\b")


def lines(text):
    """The lines of `text` that hold FAIL, FAILED, FAILS or FAILURE as a
    word, in capitals as the checks print it, trailing blanks and
    carriage returns removed."""
    return [l.rstrip() for l in text.splitlines() if WORD.search(l)]


def section(logs):
    """The summary section for `logs`, each a (label, path, text), and the
    number of lines it lists."""
    found = [(label, path, l) for label, path, text in logs for l in lines(text)]
    if not found:
        return "No line of any run says FAIL.\n", 0
    out = [f"{len(found)} lines say FAIL:", ""]
    out += [f"- {label}, {path.rsplit('/', 1)[-1]}: `{l.strip()}`" for label, path, l in found]
    return "\n".join(out) + "\n", len(found)

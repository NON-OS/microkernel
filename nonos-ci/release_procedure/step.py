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
"""A step of the procedure and the verdicts it can reach.

The verdicts are kept apart on purpose: a broken check (failed) is a fault in
the tree or the tool, a row not yet ready (blocked) is the honest state of
the release, and an owner or bench step is work this host may not do. None
of the last three ever reads as passed."""

from dataclasses import dataclass, field
from typing import Callable

PASSED = "passed"
FAILED = "failed"
BLOCKED = "blocked"
OWNER = "owner"
BENCH = "bench"
SKIPPED = "skipped"

# A step kind: a check runs here; an owner step and a bench step only print.
CHECK = "check"


@dataclass
class Result:
    verdict: str
    lines: list = field(default_factory=list)


@dataclass
class Step:
    id: str
    rows: str
    kind: str
    what: str
    run: Callable = None
    # The text an owner or bench step prints: what is done, by whom, with what.
    hand: tuple = ()

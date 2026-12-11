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

"""The capability table of a process lives exactly as long as the process. The
kernel ends a process of eight threads three ways (src/userspace/
capsule_attack/life.rs) and prints one [CAP-LIFE] line for each. The capsule
boot passes only when every case says its table closed and its pid is free:
a leaked membership would pin a pid and a table for the rest of the boot."""

import re

from .base import capsule_boot

CASES = ("exit-group", "worker-fault", "kill")
CLOSED = "table closed, pid free"
LINE = re.compile(r"\[CAP-LIFE\] (\S+) ([^\r\n]*)")


def life_failures(log):
    """Each case of the capsule boot that did not report, or did not end
    with its table closed and its pid free."""
    if not capsule_boot(log):
        return []
    said = {}
    for m in LINE.finditer(log):
        said.setdefault(m.group(1), []).append(m.group(2).strip())
    out = []
    for case in CASES:
        lines = said.get(case)
        if not lines:
            out.append(f"{case}: never reported")
            continue
        out += [f"{case}: {l[:160]}" for l in lines if "LEAKED" in l or not l.endswith(CLOSED)]
    return out

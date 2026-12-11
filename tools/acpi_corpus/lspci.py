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

"""The PCI functions of one `lspci -vvnn` report: the address of each function,
class, subclass, programming interface and vendor and device ids, nothing
else (no subsystem, serial or driver).

The first line of a function reads "BB:DD.F Name [CCSS]: Vendor ... [VVVV:DDDD]",
with "(prog-if PP ...)" after it when the interface byte is not zero, which
is the only time lspci prints it. A function whose line does not read that
way is set aside by name, and the rest of the report is kept: lspci cuts a
long name short with "...", ids and all, and a pcilib error can land in the
middle of a line."""

import re

FUNCTION = re.compile(r"^(?:([0-9a-f]{4}):)?([0-9a-f]{2}:[0-9a-f]{2}\.[0-7]) ")
FIELDS = re.compile(r"\[([0-9a-f]{2})([0-9a-f]{2})\]: .*\[([0-9a-f]{4}):([0-9a-f]{4})\]")
PROGIF = re.compile(r"\(prog-if ([0-9a-f]{2})")


class Refused(ValueError):
    def __init__(self, name, line, detail=""):
        super().__init__(f"line {line}: {name}" + (f": {detail}" if detail else ""))
        self.name, self.line = name, line


def refusal(line):
    if "pcilib:" in line:
        return "pcilib-message-in-line"
    if "..." in line:
        return "ids-cut-by-lspci"
    return "unreadable-function"


def functions(text):
    """([(address, class, subclass, progif, vendor, device)], [(line, refusal)])
    in report order. A report with no function at all is refused whole."""
    out, set_aside = [], []
    for number, line in enumerate(text.splitlines(), 1):
        head = FUNCTION.match(line)
        if not head:
            continue
        fields = FIELDS.search(line)
        if not fields:
            set_aside.append((number, refusal(line)))
            continue
        progif = PROGIF.search(line)
        address = f"{head.group(1) or '0000'}:{head.group(2)}"
        out.append((address, int(fields.group(1), 16), int(fields.group(2), 16),
                    int(progif.group(1), 16) if progif else 0,
                    int(fields.group(3), 16), int(fields.group(4), 16)))
    if not out:
        raise Refused("no-functions", 0)
    return out, set_aside

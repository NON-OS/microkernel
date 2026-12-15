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
"""What a run made of the kernel: every call by its tag with how often it
was made, the operations of the file service, the most the store held
against each of its bounds, what was left unanswered (a call by its tag, a
file operation by its number, a service by its name) and the notes, as
lines a script reads."""

from . import abi, wire

OPS = {getattr(wire, n): n for n in ("OPEN CLOSE READ WRITE STAT LIST MKDIR UNLINK RENAME RMDIR "
                                     "TRUNCATE CHMOD SEEK DIRSTAT SETTIMES LOCK PREAD PWRITE").split()}


def needed(m):
    """The capabilities the calls made ask for, by name."""
    names = set()
    for name in m.census:
        d = m.table.calls.get(abi.number(name)) if len(name) == 4 else None
        names.update(n for n in (d or {}).get("caps", []) if n != "valid_token")
    return sorted(names)


def lines(m, code):
    out = [f"exit {code}"]
    out += [f"call {name} {n}" for name, n in sorted(m.census.items())]
    out += [f"file {OPS.get(op, op)} {n}" for op, n in sorted(m.vfs.ops.items())]
    out.append("capabilities " + " ".join(needed(m)))
    out += [f"store {line}" for line in m.vfs.budget.lines()]
    out += [f"unanswered {name} {n}" for name, n in sorted(m.unanswered.items())]
    out += [f"note {text}" for text in m.notes]
    return out

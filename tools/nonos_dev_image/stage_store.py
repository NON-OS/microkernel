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

"""The store of the stage lane of ADR 0004, in the copy only."""

import re
import sys


# Left out of the stage store, so the 16 MiB stage_pad fits the 96 MiB cap
# (tools/nonos_preflight/checks.py): no attack reads a Linux tool.
STAGE_STORE_OFF = ("linux",)


def with_store(text, off):
    """nonos.toml with each key of `off` in [store] set false, written when
    absent; a copy with no [store] table stops the build."""
    head = text.find("\n[store]\n")
    if head == -1:
        sys.exit("nonos-dev-image: nonos.toml has no [store] table")
    body = head + len("\n[store]\n")
    for key in off:
        table = text[body:]
        line = re.search(rf"(?m)^{key} = (true|false)\b", table.split("\n[", 1)[0])
        at = body + line.start() if line else body
        cut = body + line.end() if line else body
        text = text[:at] + f"{key} = false" + ("" if line else "\n") + text[cut:]
    return text

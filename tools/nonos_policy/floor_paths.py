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

"""The (platform family, boot path) pairs a release declares for its rollback
floor, and the PCR 4 it measured on each, from
nonos-data/trust/policy/floor_paths.toml:

    [[path]]
    family = "pc-uefi-x86_64"
    boot = "stick"
    pcr4 = "<64 hex digits>"

Every family declares both boot paths: "stick", the release medium, and
"installed", the installed disk booted through the loader's own NØNOS entry
(docs/security/rollback-floor-authorisation.md, the release steps)."""

import tomllib

BOOTS = ("stick", "installed")


def declared(text):
    """The declared pairs as (family, boot, pcr4 bytes), in file order.
    Raises ValueError for a malformed file, a duplicate pair, or a family
    that does not declare both boot paths."""
    rows = tomllib.loads(text).get("path", [])
    out, seen = [], set()
    for row in rows:
        family, boot, pcr4 = row.get("family"), row.get("boot"), row.get("pcr4", "")
        if not isinstance(family, str) or not family:
            raise ValueError(f"a path without a family: {row}")
        if boot not in BOOTS:
            raise ValueError(f"{family}: boot must be one of {', '.join(BOOTS)}, not {boot!r}")
        try:
            value = bytes.fromhex(pcr4)
        except (TypeError, ValueError):
            value = b""
        if len(value) != 32:
            raise ValueError(f"{family} {boot}: pcr4 must be 64 hex digits, the PCR 4 measured for this release")
        if (family, boot) in seen:
            raise ValueError(f"{family} {boot}: declared twice")
        seen.add((family, boot))
        out.append((family, boot, value))
    for family in {f for f, _, _ in out}:
        missing = [b for b in BOOTS if (family, b) not in seen]
        if missing:
            raise ValueError(f"{family}: no {' or '.join(missing)} path declared")
    return out

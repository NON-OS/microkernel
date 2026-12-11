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

"""The PCI functions of the machines of the corpus, out of a checkout of
github.com/linuxhw/LsPCI (CC BY 4.0). That repository files each report
under the same hardware id the ACPI one uses, so the device list and the
tables are those of the same machine. Where a machine has several reports, the
first in path order is taken."""

import os

from .lspci import Refused, functions

COLUMNS = ("report", "hwid", "address", "class", "subclass", "progif", "vendor", "device")


def reports(source, hwids):
    """{hwid: the path of the first report under `source`} for the ids given."""
    found = {}
    for top, dirs, names in os.walk(source):
        dirs.sort()
        if ".git" in dirs:
            dirs.remove(".git")
        parts = set(os.path.relpath(top, source).split(os.sep))
        for hwid in parts & hwids:
            for name in sorted(names):
                found.setdefault(hwid, os.path.join(top, name))
    return found


def extract(source, out, hwids):
    """Write OUT/pci.tsv and OUT/pci-refused.tsv; return (functions, machines)."""
    rows, refused = [], []
    found = reports(source, set(hwids))
    for hwid in sorted(hwids):
        path = found.get(hwid)
        if path is None:
            refused.append((hwid, "-", "no-report"))
            continue
        report = os.path.relpath(path, source)
        try:
            with open(path, encoding="utf-8", errors="replace") as f:
                kept, aside = functions(f.read())
        except Refused as e:
            refused.append((hwid, report, e.name))
            continue
        refused += [(hwid, f"{report}:{line}", name) for line, name in aside]
        rows += [(report, hwid, addr, f"{c:02x}", f"{s:02x}", f"{p:02x}", f"{v:04x}", f"{d:04x}")
                 for addr, c, s, p, v, d in kept]
    for name, head, body in (("pci.tsv", COLUMNS, rows),
                             ("pci-refused.tsv", ("hwid", "where", "refusal"), refused)):
        with open(os.path.join(out, name), "w", encoding="utf-8") as f:
            f.write("\t".join(head) + "\n")
            f.writelines("\t".join(r) + "\n" for r in body)
    return len(rows), len({r[1] for r in rows}), len(refused)

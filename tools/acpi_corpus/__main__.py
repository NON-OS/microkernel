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

"""The replay corpus: real machines' ACPI tables, out of a checkout of
github.com/linuxhw/ACPI (CC BY 4.0) at the commit docs/hardware/corpus.md pins.

  python3 -m acpi_corpus SOURCE OUT      write OUT/<hwid>/<SIG>.<n>.table and OUT/manifest.tsv
  python3 -m acpi_corpus --check OUT     every table in the manifest is there, at its digest
  python3 -m acpi_corpus --pci LSPCI OUT  OUT/pci.tsv: the PCI functions of the machines of OUT,
                                         from a checkout of github.com/linuxhw/LsPCI (CC BY 4.0)

A table is written as .table, not .bin: the tree ignores every .bin, which
is how key files are kept out of it. Only the tables the replay feeds are kept: the license and product-key
tables (SLIC, MSDM) and everything else stay in the source. A dump that
cannot be read back exactly is listed in OUT/refused.tsv with its name."""

import argparse
import os
import sys

from nonos_linux_pack.blake3 import blake3

from . import pci
from .acpidump import Refused, checksum_ok, tables

KEEP = ("DSDT", "SSDT", "APIC", "FACP", "MCFG", "DMAR", "IVRS")
COLUMNS = ("machine", "hwid", "sig", "n", "bytes", "blake3", "checksum")


def dumps(source):
    for top, _, names in os.walk(source):
        for name in sorted(names):
            if name.endswith(".bin"):
                yield os.path.join(top, name)


def extract(source, out):
    rows, refused = [], []
    for path in sorted(dumps(source)):
        machine = os.path.relpath(path, source)[:-len(".bin")]
        hwid = os.path.basename(machine)
        try:
            with open(path, encoding="latin-1") as f:
                found = tables(f.read())
        except Refused as e:
            refused.append((machine, e.name, str(e)))
            continue
        seen = {}
        for sig, _, data in found:
            if sig not in KEEP:
                continue
            n = seen[sig] = seen.get(sig, -1) + 1
            os.makedirs(os.path.join(out, hwid), exist_ok=True)
            with open(os.path.join(out, hwid, f"{sig}.{n}.table"), "wb") as f:
                f.write(data)
            rows.append((machine, hwid, sig, str(n), str(len(data)), blake3(data).hex(),
                         "ok" if checksum_ok(data) else "bad"))
    write_tsv(os.path.join(out, "manifest.tsv"), COLUMNS, rows)
    write_tsv(os.path.join(out, "refused.tsv"), ("machine", "refusal", "detail"), refused)
    print(f"acpi_corpus: {len(rows)} tables from {len(rows and {r[1] for r in rows})} machines, "
          f"{len(refused)} dumps refused")
    return 0


def write_tsv(path, head, rows):
    with open(path, "w", encoding="utf-8") as f:
        f.write("\t".join(head) + "\n")
        f.writelines("\t".join(r) + "\n" for r in rows)


def check(out):
    bad = 0
    with open(os.path.join(out, "manifest.tsv"), encoding="utf-8") as f:
        next(f)
        for line in f:
            _, hwid, sig, n, size, digest, _ = line.rstrip("\n").split("\t")
            path = os.path.join(out, hwid, f"{sig}.{n}.table")
            try:
                with open(path, "rb") as t:
                    data = t.read()
            except OSError as e:
                print(f"acpi_corpus: {path}: {e.strerror}")
                bad += 1
                continue
            if len(data) != int(size) or blake3(data).hex() != digest:
                print(f"acpi_corpus: {path}: not the bytes the manifest names")
                bad += 1
    print(f"acpi_corpus: {bad} table(s) missing or changed")
    return 1 if bad else 0


def pci_lists(source, out):
    with open(os.path.join(out, "manifest.tsv"), encoding="utf-8") as f:
        hwids = {line.split("\t")[1] for line in list(f)[1:]}
    functions, machines, refused = pci.extract(source, out, hwids)
    print(f"acpi_corpus: {functions} PCI functions of {machines} machines, {refused} set aside")
    return 0


def main():
    ap = argparse.ArgumentParser(prog="acpi_corpus", description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--check", metavar="OUT")
    ap.add_argument("--pci", metavar="LSPCI")
    ap.add_argument("source", nargs="?")
    ap.add_argument("out", nargs="?")
    a = ap.parse_args()
    if a.check:
        return check(a.check)
    if a.pci:
        if not a.source:
            ap.error("--pci LSPCI OUT")
        return pci_lists(a.pci, a.source)
    if not a.source or not a.out:
        ap.error("SOURCE and OUT, or --check OUT")
    return extract(a.source, a.out)


if __name__ == "__main__":
    sys.exit(main())

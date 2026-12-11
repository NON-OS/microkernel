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

"""The emulated hardware matrix.

  python3 -m hwmatrix --image IMG [ROW ...]     boot rows, write one result each
  python3 -m hwmatrix --list                    the rows and their axes
  python3 -m hwmatrix --plan                    what this runner would do with each
  python3 -m hwmatrix --render                  docs/hardware/emulated-matrix.md from the results
  python3 -m hwmatrix report FILE...            evidence rows from hwreport files, tab-separated

Run from tools/ (or with tools/ on PYTHONPATH); paths are those of the checkout.
The exit status is the number of rows that booted and failed, or for
`report` the number of files refused."""

import argparse
import hashlib
import os
import sys
from types import SimpleNamespace

from . import facts, feasible, render, report
from .rows import select
from .run import row_record, write

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
RESULTS = os.path.join(ROOT, "docs/hardware/evidence/hwmatrix")


def arguments():
    ap = argparse.ArgumentParser(prog="hwmatrix", description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("rows", nargs="*")
    ap.add_argument("--image", help="the selftest image (tools/nonos-dev-image --profile selftest)")
    ap.add_argument("--image-nic", help="the selftest image with the wired NIC drivers (row.IMAGE_FEATURES)")
    ap.add_argument("--image-desktop", help="the desktop image (tools/nonos-dev-image --profile qemu)")
    ap.add_argument("--kernel-aarch64", help="the aarch64 core kernel ELF (make nonos-mk-arm)")
    ap.add_argument("--kernel-riscv64", help="the riscv64 kernel ELF (make nonos-mk-riscv)")
    ap.add_argument("--out", default=RESULTS)
    ap.add_argument("--scratch", default=os.path.join(ROOT, "target/hwmatrix"))
    ap.add_argument("--timeout", type=int, default=1800, help="seconds for one boot")
    mode = ap.add_mutually_exclusive_group()
    mode.add_argument("--list", action="store_true")
    mode.add_argument("--plan", action="store_true")
    mode.add_argument("--render", action="store_true")
    return ap.parse_args()


def sha256_of(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def report_rows(files):
    """Each file read into rows, printed under one heading; a refused file
    is named with its line and why, and gives no row."""
    print("\t".join(report.FIELDS))
    refused = 0
    for path in files:
        try:
            for r in report.read(path):
                print("\t".join(r))
        except (OSError, report.ReportRefused) as e:
            refused += 1
            print(f"hwmatrix: {path}: refused: {e}", file=sys.stderr)
    return refused


def main():
    if sys.argv[1:2] == ["report"]:
        return report_rows(sys.argv[2:])
    a = arguments()
    if a.render:
        return render.write(a.out, os.path.join(ROOT, "docs/hardware/emulated-matrix.md"))
    rows = select(a.rows)
    if a.list:
        print("\n".join(f"{r.name}\t{r.axis}" for r in rows))
        return 0
    images = {"selftest": a.image, "selftest-nic": a.image_nic, "desktop": a.image_desktop,
              "aarch64-core": a.kernel_aarch64, "riscv64-core": a.kernel_riscv64}
    given = {k: os.path.abspath(v) for k, v in images.items() if v and os.path.isfile(v)}
    runner = facts.runner(rows, a.scratch, given)
    if a.plan:
        for r in rows:
            kind, reason = feasible.decide(r, runner)
            print(f"{r.name}\t{kind}\t{reason}")
        return 0
    if not given:
        sys.exit("hwmatrix: give at least one built image (--image, --image-nic, --kernel-*)")
    os.makedirs(a.scratch, exist_ok=True)
    # SHA-256, as the build-receipt.json of the seal names the image, so the
    # two can be compared without hashing it again.
    image_facts = {k: {"name": k, "path": os.path.relpath(v, ROOT), "sha256": sha256_of(v)} for k, v in given.items()}
    ctx = SimpleNamespace(root=ROOT, images=given, timeout=a.timeout, runner=runner,
                          scratch=a.scratch, commit=facts.commit(ROOT), image_facts=image_facts,
                          host=facts.host(runner), qemu_version=facts.qemu_version("qemu-system-x86_64"))
    failed = 0
    for r in rows:
        print(f"hwmatrix: {r.name}", flush=True)
        rec, log = row_record(r, ctx)
        write(a.out, rec, log)
        failed += rec["status"] == "fail"
        codes = ", ".join(f["code"] for f in rec["failures"])
        print(f"hwmatrix: {r.name}: {rec['status']} {codes} ({rec['seconds']}s) id {rec['id'][:16]}", flush=True)
    return failed


if __name__ == "__main__":
    sys.exit(main())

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

"""The matrix page, made only from the result records. A record that does
not parse is listed by its file and the name of its refusal, never shown."""

import os

from .parse import Refused, load
from .rows import ROWS

PAGE = "emulated-matrix.md"
LINK = "evidence/hwmatrix"

HEAD = """# Emulated hardware matrix

`tools/hwmatrix` writes this page from the result records in
[`{link}`]({link}); do not edit by hand. Each row boots the selftest image
under QEMU with one thing changed from the baseline, and passes only when
the attack suite runs to its end, `nonos-ci/attack_suite_check.py --boot
capsule` passes its log, and every device line the row expects is in it.

These are emulator results. A row here says what NØNOS did on QEMU's model
of a part, on the runner named in its record, at the commit named there. It
is not a hardware result, and no speed is taken from it. A record is shaped
as a receipt (`abi/receipt_chain.md`): its id is the BLAKE3 of its fields.
No TPM quotes it.

Rows that need KVM name the features TCG lacks; they were not booted. A row
asking for more memory than the runner has runs on file-backed memory when
the runner's disk can hold it, and says so; past both, it is a runner limit.
Failures are listed with their codes in [failures.md](failures.md).

{totals}

| Row | Axis | Configuration | Status | Codes | Record |
|---|---|---|---|---|---|
"""


def config_words(c):
    words = [c["arch"], c["machine"], c["cpu"], c["firmware"], f"{c['mem_gb']} GiB", f"{c['smp']} CPU"]
    words += [f"lane {x}" for x in c["lanes"]]
    words += [w for w, on in (("swtpm", c["tpm"]), ("NVMe disk", c["nvme"]), ("SATA disk", c["sata"])) if on]
    return ", ".join(words)


def line(rec):
    memory = ", file-backed memory" if rec["qemu"].get("memory") == "file" else ""
    codes = ", ".join(sorted({f["code"] for f in rec["failures"]})) or rec["decision"]["reason"] or "-"
    return (f"| `{rec['row']}` | {rec['axis']} | {config_words(rec['config'])}{memory} | {rec['status']} | {codes} "
            f"| [`{rec['id'][:16]}`]({LINK}/{rec['row']}.json) |")


def collect(out_dir):
    good, refused = {}, []
    names = sorted(n for n in os.listdir(out_dir) if n.endswith(".json") and not n.endswith(".selftest.json")) \
        if os.path.isdir(out_dir) else []
    for name in names:
        try:
            with open(os.path.join(out_dir, name), encoding="utf-8") as f:
                rec = load(f.read())
        except Refused as e:
            refused.append((name, e.name))
            continue
        good[rec["row"]] = rec
    return good, refused


def page(good, refused):
    order = [r.name for r in ROWS if r.name in good] + sorted(set(good) - {r.name for r in ROWS})
    counts = {}
    for rec in good.values():
        counts[rec["status"]] = counts.get(rec["status"], 0) + 1
    totals = ", ".join(f"{counts[k]} {k}" for k in sorted(counts)) or "no records"
    missing = [r.name for r in ROWS if r.name not in good]
    text = HEAD.format(link=LINK, totals=f"Records: {totals}.") + "\n".join(line(good[n]) for n in order) + "\n"
    if missing:
        text += "\nRows in the table with no record yet: " + ", ".join(f"`{n}`" for n in missing) + ".\n"
    if refused:
        text += "\nRecords refused by the parser: " + ", ".join(f"`{n}` ({why})" for n, why in refused) + ".\n"
    return text


def write(out_dir, path):
    good, refused = collect(out_dir)
    with open(path, "w", encoding="utf-8") as f:
        f.write(page(good, refused))
    print(f"hwmatrix: wrote {path}: {len(good)} records, {len(refused)} refused")
    return 1 if refused else 0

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
"""The R8 boot: Qwen3-30B-A3B, 18.6 GB, on an 8 GB machine. The disk carries
only the model and its fitted file, as the B7 boot does at 32 GB, so the
class pass stops at the first member of the 8 GB class and the fit pass
times the model streamed whole and fitted ("[TIDE-FIT] done" ends the
boot). The model is read from the drive past the page cache of the host,
which would otherwise hold model bytes beyond the 8 GB of the guest.
llama.cpp runs the same file in a 32 GB KVM guest (`nonos-llama-guest.py
--record r8`), and r8.md sets the two side by side."""

import os

from . import fit

NAME = "8g-r8"
MEMORY = "8192M"
MODEL = ("qwen3-30b-a3b", "reviewer", "streamed")
CLASS = (NAME, 5632, 0, [MODEL])
LLAMA_MEMORY = "32768M"
LLAMA = (NAME, 5632, 1, [MODEL])


def argv(fitted, pinned, set_files, models_dir, image, serial, smp, timeout):
    """nonos-qemu arguments: the B7 boot at 8 GB, the data disk uncached."""
    args = fit.argv(fitted, pinned, set_files, models_dir, image, serial, smp, timeout,
                    cls=CLASS, memory=MEMORY)
    return args + ["--data-cache", "none"]


def versus(serial_text, bench):
    """The comparison of r8.md: the NONOS decode rates at 8 GB (whole and
    fitted) beside llama-bench tg128 at 32 GB, or what is missing."""
    rows = fit.fits(serial_text)
    if not rows or not bench or isinstance(bench[0][2], str):
        said = "no [TIDE-FIT] line" if not rows else f"llama.cpp: {bench[0][2] if bench else 'none'}"
        return f"R8: {said}\n"
    tier, budget, full, _, fitted, _, same = rows[0]
    commit, cpu, _, decode, _ = bench[0][2]
    best = max(float(full), float(fitted))
    return ("| Side | Memory | Decode tokens/s |\n|---|---|---|\n"
            f"| NONOS, streamed whole | {MEMORY} | {full} |\n"
            f"| NONOS, fitted to {budget} MiB | {MEMORY} | {fitted} |\n"
            f"| llama.cpp {commit} | {LLAMA_MEMORY} | {decode:.2f} |\n\n"
            f"{tier}: NONOS best at 8 GB against llama.cpp at 32 GB: "
            f"{best / decode:.2f}x; fitted tokens {'the same' if same else 'different'}; "
            f"CPU {cpu}\n")


def run(a, pinned, set_files, boot):
    """Boots R8 once, writes OUT/8g-r8/serial.log and OUT/r8.md, and returns
    the text of r8.md. The llama.cpp side is nonos-llama-guest.py --record r8."""
    if not os.path.isfile(a.r8):
        raise SystemExit(f"nonos_tide_ladder: {a.r8}: no such fitted file")
    out = os.path.join(a.out, NAME)
    os.makedirs(out, exist_ok=True)
    serial = os.path.join(out, "serial.log")
    rc, text = boot(NAME, argv(a.r8, pinned, set_files, a.models, a.image, serial, a.smp,
                               a.timeout), serial)
    report = (fit.fit_table(text) + f"\nrc {rc}, fitted file {os.path.basename(a.r8)}; "
              f"NONOS guest {MEMORY} RAM, data disk cache=none (O_DIRECT)\n")
    with open(os.path.join(a.out, "r8.md"), "w") as f:
        f.write(report)
    return report


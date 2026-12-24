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

"""The rules of the attack suite: every attack a boot must show refused, and the
isolation matrix rows each refusal has to prove. Data only; judge.py
applies it, rows.py holds the matrix rows and dropped.py the rows dropped."""

# The report format, raised when a record changes shape.
REPORT_VERSION = 1

# Every attack a run must show refused, by the boot that prints it (attest_refusal,
# capsule_attack, linux_guests). A run judged for some boots is judged for theirs.
# The lab boot is the lab profile, where net.raw exists: its attack capsule
# asks net.raw for raw sockets, where the selftest boot finds no net.raw.
BOOTS = {
    "attest": ("trailer-flip", "trailer-extra-cap", "trailer-kernel-kind", "trailer-stale-epoch"),
    "capsule": ("cap-escape", "foreign-memory", "service-squat", "held-escape", "deputy-escape",
                "market-escape", "settle-escape", "reply-twice", "fault-containment", "raw-absent", "elf-reloc-straddle",
                "copy-flood", "thread-churn", "served-alias", "page-protection", "map-flood"),
    "linux": ("linux-fs-escape", "linux-foreign-memory", "linux-raw-syscall"),
    "lab": ("raw-escape",),
    # The stage lane (ADR 0004): the capsule boot of a kernel built with
    # nonos-staged-load, its store carrying stage_pad and stage_page. Its log
    # is judged with the capsule boot. stage-tail judges itself only with
    # AttestRead, which the attack capsule does not hold, so it is no row:
    # the lane reads the tail from the serial log.
    # stage-broker-kill is printed by the stage reaper, the one test capsule
    # that may kill the installer, and only in this lane.
    "stage": ("stage-rate", "stage-kill", "stage-selfkill", "stage-parent-kill", "load-flood",
              "served-alias-load", "open-bound", "stage-broker-kill"),
}
ATTACKS = tuple(a for attacks in BOOTS.values() for a in attacks)
# Judged when no boot is named: every boot but the stage lane, so a log with
# no stage lines is judged as before the lane existed.
DEFAULT_BOOTS = tuple(b for b in BOOTS if b != "stage")

from .rows import ROWS as CAPSULE_ROWS  # noqa: E402
from .rows_stage import STAGE_ROWS  # noqa: E402

ROWS = CAPSULE_ROWS + STAGE_ROWS  # every row, for --list


def rows_of(boots):
    """The rows the judged boots are held to: the stage rows only with the
    stage lane."""
    return CAPSULE_ROWS + (STAGE_ROWS if "stage" in boots else ())


def attacks_of(boots):
    """Every attack a mutant may touch: the stage attacks only with the stage
    lane, the others as before it."""
    return tuple(a for a in ATTACKS if "stage" in boots or a not in BOOTS["stage"])

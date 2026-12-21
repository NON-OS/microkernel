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

"""The isolation matrix rows of the stage lane (ADR 0004), for rules.py,
each refusal as capsule_attack prints it (userland/capsule_attack/src), or
the stage reaper for the broker kill. Data only; rules.rows_of holds a log to
them only when the stage lane is judged."""

STAGE_ROWS = (
    # The ninth stage of one second in one class of one account is EAGAIN
    # (stage_rate.rs).
    ("stage: the rate of an account", "stage-rate", (r"the ninth 1 EAGAIN",)),
    # A thread killed mid-call leaves no heap and no frames (stage_kill.rs).
    ("stage: a call killed mid-copy", "stage-kill", (r"not back after the drain 0 of 100",)),
    # Killed calls keep counting: never past two (stage_selfkill.rs).
    ("stage: killed calls keep counting", "stage-selfkill",
     (r"never past two calls, all back after \d+ rounds",)),
    # A parent killed mid-stage leaves nothing charged (C4, stage_parent_kill.rs).
    ("stage: a parent killed mid-stage", "stage-parent-kill",
     (r"left frames, heap and installer asks whole after \d+ rounds",)),
    # The read budget of the installer holds under a flood (load_flood.rs).
    ("installer: loads within the read budget", "load-flood",
     (r"read within its budget and answered within 2 s, admitted \d+ loads",)),
    # A load beside an alias of the installer pid is never EPERM (C1,
    # served_alias_load.rs).
    ("ipc: loads beside an alias of the installer", "served-alias-load",
     (r"as a shell launch, refused EPERM 0 loads",)),
    # An image a page past the open bound is refused before any copy
    # (copy_flood.rs).
    ("heap: an image past 16 MiB", "open-bound", (r"a page past 16 MiB EINVAL \(22\)",)),
    # The installer killed while it stages (userland/capsule_stage_reaper):
    # what the kill comes to is in the kernel lines stage_lines.py asks.
    ("stage: the broker killed mid-stage", "stage-broker-kill",
     (r"installer pid \d+ killed mid-stage of 4096 frames, its entry left to the drain",)),
)

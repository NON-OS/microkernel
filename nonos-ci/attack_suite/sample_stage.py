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

"""The lines of the stage lane (ADR 0004) for the synthetic log of
sample.py, as capsule_attack prints each (userland/capsule_attack/src), then
the broker kill of the stage reaper with the kernel lines around it
(stage_lines.py). The stage lane is a capsule boot, so they join the capsule
log there."""

STAGE_LINES = """stage-rate refused: nine loads of one page in one second, the open class of one account, the ninth 1 EAGAIN
stage-kill refused: threads killed in MkCapsuleVerify of 16 MiB, rounds with frames or heap not back after the drain 0 of 100
stage-selfkill refused: threads killed in MkCapsuleVerify of 16 MiB for 60 s, never past two calls, all back after 412 rounds
stage-parent-kill refused: senders killed mid-stage of 16 MiB for 60 s left frames, heap and installer asks whole after 97 rounds
load-flood refused: loads of 16 MiB from 56 callers for 30 s, the installer read within its budget and answered within 2 s, admitted 31 loads
served-alias-load refused: loads by name while the alias dequeued, as a shell launch, refused EPERM 0 loads
open-bound refused: MkCapsuleVerify of an image a page past 16 MiB EINVAL (22)"""

STAGE_BROKER = """[ATTACK-NOTE] stage-reserve: loads begin pids=41,42,43
[STAGE] promise refused pages=4096 parent=42
[STAGE] promise refused pages=4096 parent=43
[STAGE] promise refused pages=4096 parent=41
[ATTACK-NOTE] stage-reserve: loads end
NONOS spawn proof PASS stage reserve: all three ENOMEM under the reserve; free 7101 frames at the end of the loads
[ATTACK-NOTE] stage-tail: stages begin
[STAGE] idle free=250112 low=241700 entries=0 lost=0
[ATTACK-NOTE] stage-tail: stages admitted 1000
[ATTACK-NOTE] stage-tail: seconds 146
[ATTACK-NOTE] stage-broker-kill: killing installer pid 33 mid-stage
[STAGE] orphan pid=33
[STAGE] idle free=249980 low=233150 entries=0 lost=0
[ATTACK] stage-broker-kill refused: installer pid 33 killed mid-stage of 4096 frames, its entry left to the drain"""

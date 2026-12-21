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


"""The kernel lines the stage lane (ADR 0004) is held to, beside its attacks.
The books print `[STAGE] idle free=F low=L entries=0 lost=X` once emptied
(src/syscall/microkernel/capsule_load/stage/hands.rs): every such line must
count no lost frame, and the last, whose low water is the least of the
boot, must keep FRAME_RESERVE. When the stage reaper kills the installer
mid-stage (userland/capsule_stage_reaper) it names the pid in a note first;
after it the kernel must print `[STAGE] orphan pid=` of that very pid, then
an idle line with `entries=0 lost=0`, so an orphan that does nothing, one of
another process, or a drain that never empties the books fails.

Condition 9 is read here, as the attack capsule holds no AttestRead to read
the tail itself (stage_tail.rs): no `[STAGE]` line carries a physical
address, and between the notes around its stages no more idle lines than
seconds passed, two allowed for the edges. Condition 2: spawn_proof passes
its reserve check only on three ENOMEM answers (stage_reserve.rs), and the
kernel must have said each was the reserve, `[STAGE] promise refused`,
between the notes around its loads, for a parent the begin note names, one
each: not another ENOMEM, a refusal of an earlier load or of another process."""

import re

# FRAME_RESERVE (src/elf/loader/core/image_pages.rs).
RESERVE = 4096
IDLE = re.compile(r"\[STAGE\] idle free=(\d+) low=(\d+) entries=0 lost=(\d+)")
ORPHAN = re.compile(r"\[STAGE\] orphan pid=(\d+)")
KILL = re.compile(r"\[ATTACK-NOTE\] stage-broker-kill: killing installer pid (\d+)")
TAIL_BEGIN = "[ATTACK-NOTE] stage-tail: stages begin"
TAIL_SECONDS = re.compile(r"\[ATTACK-NOTE\] stage-tail: seconds (\d+)")
RESERVE_LINE = re.compile(r"\[STAGE\] promise refused pages=\d+ parent=(\d+)")
RESERVE_BEGIN = re.compile(r"\[ATTACK-NOTE\] stage-reserve: loads begin pids=(\d+),(\d+),(\d+)")
RESERVE_END = "[ATTACK-NOTE] stage-reserve: loads end"
RESERVE_PASS = "NONOS spawn proof PASS stage reserve:"


def tail(lines, idle):
    """Condition 9 over the serial log."""
    out = [f"a physical address on a stage line: {l.strip()[:160]}" for l in lines
           if "[STAGE" in l and "0x" in l]
    begin = next((i for i, l in enumerate(lines) if TAIL_BEGIN in l), None)
    end = next(((i, int(m.group(1))) for i, l in enumerate(lines) if (m := TAIL_SECONDS.search(l))), None)
    if begin is None or end is None or end[0] < begin:
        return out + ["no notes around the stages of stage-tail: condition 9 was not read"]
    seen = sum(1 for i, _ in idle if begin < i < end[0])
    if seen > end[1] + 2:
        out.append(f"{seen} idle lines in {end[1]} s of stage-tail")
    return out


def reserve(lines):
    """Condition 2: the three ENOMEM of the reserve check, each the reserve,
    told between the notes around its loads for one of its three parents."""
    begin, pids = next(((i, set(m.groups())) for i, l in enumerate(lines) if (m := RESERVE_BEGIN.search(l))),
                       (None, set()))
    end = next((i for i, l in enumerate(lines) if RESERVE_END in l and begin is not None and i > begin), None)
    passed = next((i for i, l in enumerate(lines) if RESERVE_PASS in l), None)
    if begin is None or end is None or passed is None or passed < end:
        return ["no pass of the spawn proof reserve check after the notes around its loads"]
    said = {m.group(1) for l in lines[begin + 1:end] if (m := RESERVE_LINE.search(l))} & pids
    if len(pids) == 3 and len(said) == 3:
        return []
    return [f"the reserve check passed on refusals of the reserve for {len(said)} of its parents {sorted(pids)}, not 3"]


def failures(log):
    """What the stage lines of one log lack."""
    lines = log.splitlines()
    idle = [(i, IDLE.search(l)) for i, l in enumerate(lines) if IDLE.search(l)]
    if not idle:
        return ["no [STAGE] idle line: the books never said they emptied"]
    out = [f"a frame lost: {m.group(0)}" for _, m in idle if m.group(3) != "0"]
    out += tail(lines, idle) + reserve(lines)
    low = int(idle[-1][1].group(2))
    if low < RESERVE:
        out.append(f"the low water {low} fell under the reserve {RESERVE}")
    kill = next(((i, m.group(1)) for i, l in enumerate(lines) if (m := KILL.search(l))), None)
    if kill is None:
        return out + ["no note of the installer killed mid-stage: the broker kill never ran"]
    orphan = next((i for i, l in enumerate(lines)
                   if i > kill[0] and (m := ORPHAN.search(l)) and m.group(1) == kill[1]), None)
    if orphan is None:
        return out + [f"no [STAGE] orphan pid={kill[1]} after the installer was killed: its entry was never orphaned"]
    # Every idle line counts no lost frame (above); entries=0 is in IDLE.
    if not any(i > orphan for i, _ in idle):
        out.append("no [STAGE] idle line after the orphan: the drain never emptied the books")
    return out


def stage_failures(logs):
    """The failures of the log that carries the stage lines, the first with
    any `[STAGE]` line, or of all the logs joined when none has one."""
    carrier = next((log for log in logs if "[STAGE] " in log), "\n".join(logs))
    return [f"stage lane: {f}" for f in failures(carrier)]

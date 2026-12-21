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


"""Mutants of passing logs: each takes one expectation away, and each must
then fail the check. A mutant that still passes is a rule that bites on
nothing, and fails the mutant run. Each is applied to every log on its own,
as the boots wrote them:

  the lines of - every attack removed, its first refusal flipped to ESCAPED, its
    refusals emptied of how, and its errnos renamed;
  the needed refusal of - every matrix row reworded so it no longer matches;
  - an escape said without the colon, and an attack line split mid-word;
  - the fault of the attacker: its trap for another pid, the log ending at the
    trap, a kernel fault after it, and the fault replaced by a line that
    claims its refusal;
  - each gate (gates.py): its kill removed, its kill for another pid, its
    kill at another call, and its line removed;
  - with the stage lane judged, its stage attacks and rows as above, and each
    of its kernel lines (stage_lines.py) taken away or turned."""

import re

from .fault import FAULT, TRAP
from .gates import GATE
from .judge import judge
from .mutant_edits import FORGED, after_kill, at_trap, first, gate_kill, own, per_line
from .rules import DEFAULT_BOOTS, attacks_of, rows_of
from .stage_lines import IDLE, KILL, ORPHAN, RESERVE_LINE

def transforms(boots):
    for name in attacks_of(boots):
        if name == "fault-containment":
            yield f"{name}: its fault marker removed", per_line(FAULT.search, lambda l: "")
            yield f"{name}: its fault replaced by a line claiming the refusal", \
                per_line(FAULT.search, lambda l: FORGED)
            continue
        yield f"{name}: its lines removed", per_line(own(name), lambda l: "")
        yield f"{name}: its first refusal flipped", first(own(name), lambda l: l.replace(" refused:", " ESCAPED:", 1))
        yield f"{name}: its refusals say not how", per_line(own(name), lambda l: l.split(" refused:", 1)[0] + " refused:\n")
        yield f"{name}: its errnos renamed", per_line(own(name), lambda l: re.sub(r"\bE[A-Z]+ \((\d+)\)", r"ENOENT (\1)", l))
    for row, name, needs in rows_of(boots):
        for need in needs:
            if need != ".":
                yield (f"matrix row {row}: {need!r} reworded",
                       per_line(lambda l, n=name, p=need: own(n)(l) and re.search(p, l),
                                lambda l, p=need: re.sub(p, "<reworded>", l)))
    yield "an escape said without the colon", lambda t: t + "[ATTACK] cap-escape ESCAPED\n"
    yield "an attack line split mid-word", lambda t: t + "[ATTACK] cap-escape ESC\nAPED: x\n"
    yield "fault: the trap names another pid", per_line(TRAP.match, lambda l: re.sub(r"pid=0x[0-9a-f]+", "pid=0xffff", l))
    yield "fault: the log ends at the trap", at_trap
    yield "gate: its kill removed", gate_kill(lambda l: "")
    yield "gate: its kill names another pid", gate_kill(lambda l: re.sub(r"pid=\d+", "pid=9999", l))
    yield "gate: its kill names another call", gate_kill(lambda l: re.sub(r"syscall=Mk\w+", "syscall=MkYield", l))
    yield "gate: its line removed", first(GATE.search, lambda l: "")
    yield "fault: the kernel faults after", lambda t: t + "[PANIC PF] fatal kernel fault, no recovery path rip=0x1\n" \
        if FAULT.search(t) else t
    yield "base: init's spawn summary removed", per_line(lambda l: l.startswith("[INIT] Capsules spawned"), lambda l: "")
    yield "base: a service's endpoint refused", lambda t: t + "[BENCH] 1022 capsule_endpoint_unheld:crypto_pool\n" \
        if "[INIT] Capsules spawned" in t else t


def early(t):
    """The first reserve refusal moved to the start of the log, before the
    note that begins the loads."""
    lines = t.splitlines(keepends=True)
    i = next((i for i, l in enumerate(lines) if RESERVE_LINE.search(l)), None)
    return t if i is None else "".join([lines[i]] + lines[:i] + lines[i + 1:])


TAIL_FLOOD = "[STAGE] idle free=9000 low=9000 entries=0 lost=0\n" * 3 + "[ATTACK-NOTE] stage-tail: seconds 0\n"


def stage_transforms():
    """The kernel lines of the stage lane (stage_lines.py), each taken away or turned."""
    yield "stage: the note of the broker kill removed", per_line(KILL.search, lambda l: "")
    yield "stage: the orphan line removed", per_line(ORPHAN.search, lambda l: "")
    yield "stage: every idle line removed", per_line(IDLE.search, lambda l: "")
    yield "stage: the idle lines after the kill removed", after_kill(IDLE.search, lambda l: "")
    yield "stage: an idle line counts a lost frame", first(IDLE.search, lambda l: l.replace("lost=0", "lost=16"))
    yield "stage: the low water under the reserve", per_line(IDLE.search, lambda l: re.sub(r"low=\d+", "low=4095", l))
    yield "stage: a stage line with an address", first(IDLE.search, lambda l: l.replace("lost=0", "lost=0 at=0x1000"))
    yield "stage: the notes around stage-tail removed", per_line(lambda l: "stage-tail: s" in l, lambda l: "")
    yield "stage: idle lines past the seconds of stage-tail", \
        per_line(lambda l: "stage-tail: seconds" in l, lambda l: TAIL_FLOOD)
    yield "stage: one reserve refusal not said", first(RESERVE_LINE.search, lambda l: "")
    yield "stage: a reserve refusal for another process", \
        first(RESERVE_LINE.search, lambda l: re.sub(r"parent=\d+", "parent=9999", l))
    yield "stage: a reserve refusal said before the loads began", early
    yield "stage: the orphan names another pid", per_line(ORPHAN.search, lambda l: re.sub(r"pid=\d+", "pid=9999", l))
    yield "stage: the idle line after the orphan counts a lost frame", after_kill(IDLE.search, lambda l: l.replace("lost=0", "lost=4"))


def mutants(logs, boots=DEFAULT_BOOTS):
    edits = list(transforms(boots)) + (list(stage_transforms()) if "stage" in boots else [])
    for desc, f in edits:
        changed = [f(t) for t in logs]
        if changed != list(logs):
            yield desc, changed


def survivors(logs, boots=None):
    """The mutants that pass, and how many were run. Logs that do not pass
    themselves have no mutants to judge; that is the failure of the caller."""
    run = list(mutants(logs, boots or DEFAULT_BOOTS))
    return [desc for desc, m in run if not judge(m, boots).bad], len(run)

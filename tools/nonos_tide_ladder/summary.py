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
"""The class lines of the gate from the serial log of each class, as a table."""

import re

LINE = re.compile(r"\[TIDE-GATE\] class (\S+) (\S+): (\d+) sessions, (\d+) waves, (\d+) tokens, "
                  r"([\d.]+) tokens per wave(?:, (\d+) ms, ([\d.]+) tokens/s together)?")
RATE = re.compile(r"\[TIDE-GATE\] class (\S+) (\S+): determinism rate (\d+) of (\d+)")
TIER = re.compile(r"\[TIDE\] tier (\S+): heap (\d+) MiB")
# engine_replay (0x0403) as the log writes it: the whole digest of the record first.
REPLAY = re.compile(r"\[TIDE\] nevl 0403 \S+ ([0-9a-f]{64})")


def rows(serial_text):
    """[(class, tier, sessions, waves, tokens, per_wave, matched, replayed,
    together)]: together is every session tokens per second over the
    pass, or "-" from a gate that did not time it."""
    rates = {(m[1], m[2]): (int(m[3]), int(m[4])) for m in RATE.finditer(serial_text)}
    out = []
    for m in LINE.finditer(serial_text):
        matched, replayed = rates.get((m[1], m[2]), (0, 0))
        out.append((m[1], m[2], int(m[3]), int(m[4]), int(m[5]), m[6], matched, replayed,
                    m[8] or "-"))
    return out


def heap(serial_text):
    """(class, heap MiB) engine.tide chose at start, or None."""
    m = TIER.search(serial_text)
    return (m[1], int(m[2])) if m else None


def records(serial_text):
    """The digest of every replayed record, in order: each covers the receipt and
    the token streams, so two machines that agree on all agree on both."""
    return REPLAY.findall(serial_text)


def twice(first, second):
    """Bd for one class: (identical, of) over the records of two boots."""
    a, b = records(first), records(second)
    return sum(x == y for x, y in zip(a, b)), max(len(a), len(b))


def table(results):
    """results: [(class, memory, rc, serial_text)] as one markdown table."""
    out = ["| Class | Memory | Chosen (heap MiB) | Model | Sessions | Waves | Tokens per wave "
           "| Tokens/s together | Determinism | rc |", "|---|---|---|---|---|---|---|---|---|---|"]
    for name, memory, rc, text in results:
        chosen = heap(text)
        picked = f"{chosen[0]} ({chosen[1]})" if chosen else "none"
        found = rows(text) or [(name, "-", 0, 0, 0, "-", 0, 0, "-")]
        for _, tier, sessions, waves, _, per, matched, replayed, together in found:
            out.append(f"| {name} | {memory} | {picked} | {tier} | {sessions} | {waves} | {per} "
                       f"| {together} | {matched} of {replayed} | {rc} |")
    return "\n".join(out) + "\n"

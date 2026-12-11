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
"""Tide booted beside llama.cpp on the host, member by member: the gate
[TIDE-SPEED] lines from the serial log of each class against llama-bench
pp512 and tg128 at the same memory and thread count."""

from .speed import speeds

HEAD = ["| Class | Model | First token ms (Tide / llama.cpp) | Prompt tokens/s (Tide / llama.cpp) "
        "| Decode tokens/s (Tide / llama.cpp) | Decode ratio |", "|---|---|---|---|---|---|"]


def ratio(tide, llama):
    """The decode rate of Tide over those of llama.cpp, two decimals, or "-"."""
    try:
        return f"{float(tide) / llama:.2f}"
    except (ValueError, ZeroDivisionError):
        return "-"


def table(serials, llama):
    """serials: {class: serial_text}; llama: [(class, tier, result or error,
    cap)]. The last lines name llama.cpp commit, its CPU and each cap."""
    tide = {(c, t): (ttft, pp, tg) for text in serials.values()
            for c, t, _, ttft, pp, _, _, tg in speeds(text)}
    out, seen, caps = list(HEAD), set(), {}
    for name, tier, got, cap in llama:
        caps.setdefault(cap, []).append(name)
        mine = tide.get((name, tier), ("-", "-", "-"))
        if isinstance(got, str):
            out.append(f"| {name} | {tier} | {mine[0]} / - | {mine[1]} / - | {mine[2]} / - "
                       f"| llama.cpp: {got} |")
            continue
        seen.add((got[0], got[1]))
        _, _, pp, tg, first = got
        out.append(f"| {name} | {tier} | {mine[0]} / {first} | {mine[1]} / {pp:.2f} "
                   f"| {mine[2]} / {tg:.2f} | {ratio(mine[2], tg)} |")
    for commit, cpu in sorted(seen):
        out.append(f"\nllama.cpp {commit} on {cpu}")
    for cap, names in caps.items():
        out.append(f"\nllama.cpp memory cap: {cap} ({', '.join(dict.fromkeys(names))})")
    return "\n".join(out) + "\n"

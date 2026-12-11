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
"""llama.cpp twin of the class pass of the gate: llama-batched-bench on each
member, one sequence and then as many as the gate ran sessions on it, at
the class memory cap and the boots' threads. Its rate is counted as the
gate counts \"tokens/s together\": every sequence generated tokens over
the time of the whole run, prompts included."""

import json
import os
import subprocess

from .cap import capped, scope_works
from .llama import model_path
from .summary import rows
from .table import MEMORY

# The sessions of the gate (capsule_tide gate_run.rs): prompts of up to 8
# tokens, 8 tokens generated each.
PROMPT, TOKENS = 8, 8


def command(exe, path, threads, agents):
    ctx = max(agents, 1) * (PROMPT + TOKENS) + 64
    return [exe, "-m", path, "-c", str(ctx), "-b", "2048", "-ub", "512", "-npp", str(PROMPT),
            "-ntg", str(TOKENS), "-npl", f"1,{agents}", "-t", str(threads),
            "--output-format", "jsonl"]


def parse(text):
    """{sequences: tokens/s together} from the JSONL of llama-batched-bench."""
    out = {}
    for line in text.splitlines():
        if not line.startswith("{"):
            continue
        r = json.loads(line)
        out[r["pl"]] = r["pl"] * r["tg"] / r["t"]
    if not out:
        raise ValueError("no results")
    return out


def run(cls, pinned, set_files, models_dir, exe, threads, out, serial, scope=None):
    """[(class, tier, {sequences: rate} or error, cap)] for every member the
    gate ran sessions on, as many sequences as it ran sessions."""
    name, _, _, members = cls
    sessions = {tier: n for _, tier, n, *_ in rows(serial)}
    scope = scope_works() if scope is None else scope
    found = []
    for tier, role, _ in members:
        if role == "draft":
            continue
        agents = sessions.get(tier) or 1
        plain = command(exe, model_path(tier, pinned, set_files, models_dir), threads, agents)
        argv, preexec, cap = capped(plain, MEMORY[name], scope)
        print(f"nonos_tide_ladder: llama.cpp batched {name} {tier} ({cap}): {' '.join(argv)}",
              flush=True)
        p = subprocess.run(argv, capture_output=True, text=True, preexec_fn=preexec)
        base = os.path.join(out, name, f"llama-batched-{tier}")
        with open(base + ".jsonl", "w") as f:
            f.write(p.stdout)
        with open(base + ".err", "w") as f:
            f.write(p.stderr)
        try:
            found.append((name, tier, parse(p.stdout), cap))
        except (ValueError, KeyError, ZeroDivisionError):
            found.append((name, tier, f"rc {p.returncode}, see {base}.err", cap))
    return found


def table(serials, found):
    """Tide class pass beside llama-batched-bench, member by member."""
    tide = {(c, t): (n, together) for text in serials.values()
            for c, t, n, _, _, _, _, _, together in rows(text)}
    out = ["| Class | Model | Agents | Tokens/s together (Tide / llama.cpp) "
           "| One sequence, llama.cpp |", "|---|---|---|---|---|"]
    for name, tier, got, _ in found:
        n, together = tide.get((name, tier), ("-", "-"))
        if isinstance(got, str):
            out.append(f"| {name} | {tier} | {n} | {together} / - | llama.cpp: {got} |")
            continue
        many = max(got)
        out.append(f"| {name} | {tier} | {n} | {together} / {got[many]:.2f} | {got[min(got)]:.2f} |")
    return "\n".join(out) + "\n"

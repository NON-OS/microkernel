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
"""The timed runs of the gate (`[TIDE-SPEED]`, capsule_tide gate_speed.rs):
each member alone, a 512-token prompt then 128 decoded tokens, as
llama-bench pp512 and tg128 measure them."""

import re

SPEED = re.compile(r"\[TIDE-SPEED\] class (\S+) (\S+): prompt (\d+) tokens, first token (\d+) ms, "
                   r"(\S+) tokens/s prompt; (\d+) tokens in (\d+) ms, (\S+) tokens/s decode")
FAILED = re.compile(r"\[TIDE-SPEED\] class (\S+) (\S+): failed at (\S+): errno (-?\d+)")


def speeds(serial_text):
    """[(class, tier, prompt, ttft_ms, prompt_rate, decoded, decode_ms, decode_rate)]."""
    return [(m[1], m[2], int(m[3]), int(m[4]), m[5], int(m[6]), int(m[7]), m[8])
            for m in SPEED.finditer(serial_text)]


def failures(serial_text):
    """[(class, tier, step, errno)] for each timed run that did not finish."""
    return [(m[1], m[2], m[3], int(m[4])) for m in FAILED.finditer(serial_text)]


def speed_table(results):
    """results: [(class, memory, rc, serial_text)] as one markdown table."""
    out = ["| Class | Memory | Model | Prompt tokens | First token (ms) | Prompt tokens/s "
           "| Decoded | Decode tokens/s |", "|---|---|---|---|---|---|---|---|"]
    for name, memory, _, text in results:
        for _, tier, n, ttft, pp, decoded, _, tg in speeds(text):
            out.append(f"| {name} | {memory} | {tier} | {n} | {ttft} | {pp} | {decoded} | {tg} |")
        for _, tier, step, errno in failures(text):
            out.append(f"| {name} | {memory} | {tier} | failed at {step}, errno {errno} "
                       "| - | - | - | - |")
    return "\n".join(out) + "\n"

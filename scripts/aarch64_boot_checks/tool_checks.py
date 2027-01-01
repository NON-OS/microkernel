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
"""The desktop with the tool self-test built in (nonos-tool-selftest): each
command-line tool was attested, ran and ended with exit 0."""

import re

from .desktop_checks import DESKTOP_UP, desktop_cases, judge_desktop

# The label and the service of each run, in order (src/userspace/init/tool_runs.rs).
TOOLS = [("grex", "grex"), ("tokei", "tokei"), ("csview", "csview"), ("pastel", "pastel"), ("jsonxf", "jsonxf"),
         ("huniq", "huniq"), ("dotenv-linter", "dotenv-linter"), ("rg", "ripgrep"), ("sd", "sd")]
LAST_DONE = f"[TOOL-SELFTEST done] {TOOLS[-1][0]}"


def judge_tools(lines, elf):
    """The desktop, and between the run and done line of each tool its
    attestation and its own end: done alone is printed for a run that failed."""
    failed = judge_desktop(lines, elf)
    for label, service in TOOLS:
        run, done = f"[TOOL-SELFTEST run] {label}", f"[TOOL-SELFTEST done] {label}"
        if lines.count(run) != 1 or lines.count(done) != 1 or lines.index(done) < lines.index(run):
            failed.append(f"no one run of {label}")
            continue
        said = lines[lines.index(run):lines.index(done)]
        if f"[ZK-ATTEST] ok tool.{service} vendor" not in said:
            failed.append(f"not attested: {label}")
        end = re.compile(rf"\[END\] tool\.{re.escape(service)} pid 0x[0-9a-f]+: (.*)")
        ends = [m.group(1) for m in map(end.fullmatch, said) if m]
        if ends != ["exit 0"]:
            failed.append(f"{label} did not end with exit 0: {ends}")
    return failed


def tools_over(lines):
    text = "\n".join(lines)
    return LAST_DONE in lines and DESKTOP_UP in text or "[FATAL]" in text or "[TRAP]" in text


def tool_cases():
    """Return the boot log cases and expected verdicts."""
    desktop = desktop_cases()[0][1]
    runs = []
    for at, (label, service) in enumerate(TOOLS):
        runs += [f"[TOOL-SELFTEST run] {label}", f"[ZK-ATTEST] ok tool.{service} vendor",
                 f"[END] tool.{service} pid 0x{at + 0x23:x}: exit 0", f"[TOOL-SELFTEST done] {label}"]
    good = desktop + runs

    def swapped(old, new):
        return [line.replace(old, new) for line in good]

    return [
        ("esp-tools", good, True),
        ("esp-tools", runs, False),
        ("esp-tools", desktop, False),
        ("esp-tools", good[:-1], False),
        ("esp-tools", good + runs[:4], False),
        ("esp-tools", desktop + runs[1:3] + runs[:1] + runs[3:], False),
        ("esp-tools", [line for line in good if "[END] tool.ripgrep" not in line], False),
        ("esp-tools", [line for line in good if "[ZK-ATTEST] ok tool.sd" not in line], False),
        ("esp-tools", swapped("tool.grex pid 0x23: exit 0", "tool.grex pid 0x23: exit 101"), False),
        ("esp-tools", swapped("tool.grex pid 0x23: exit 0", "tool.grex pid 0x23: killed by signal 11"), False),
    ]

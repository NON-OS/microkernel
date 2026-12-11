#!/usr/bin/env python3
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
"""Only wake_timer arms the timer of each CPU once it runs.

The timer of the scheduler is one-shot (src/arch/x86_64/interrupt/apic/
preemption/wake_timer.rs): each firing arms the next. A zero count or a
masked timer entry written anywhere else stops that the timer of CPU for good,
as an earlier stall did. So:

- the functions that set, arm, mask or stop a timer are called only from
  wake_timer.rs and install.rs (the periodic fallback and shutdown);
- the registers of the timer are written only where those functions are
  defined, and by bring-up code that runs before the timer starts.

    python3 nonos-ci/lapic_timer_writers.py
"""
import os
import re
import sys

ARMS = ("arm_oneshot", "setup_oneshot", "timer_rearm", "timer_oneshot", "timer_enable",
        "timer_deadline_tsc", "setup_timer", "stop_timer", "timer_mask", "timer_unmask")
CALLERS = {
    "src/arch/x86_64/interrupt/apic/preemption/wake_timer.rs": "arms each firing",
    "src/arch/x86_64/interrupt/apic/preemption/install.rs": "periodic fallback and shutdown",
}
REGISTERS = ("LAPIC_TIMER_INIT", "LAPIC_LVT_TIMER", "LAPIC_INITCNT", "IA32_X2APIC_INITCNT",
             "IA32_X2APIC_LVT_TIMER", "IA32_TSC_DEADLINE")
WRITERS = {
    "src/sys/apic/local/oneshot.rs": "setup_oneshot, arm_oneshot",
    "src/sys/apic/local/timer.rs": "setup_timer",
    "src/sys/apic/local/stop_timer.rs": "stop_timer",
    "src/sys/apic/local/program.rs": "masks the entry at bring-up, before the timer starts",
    "src/sys/apic/local_calibrate/calibrate_lapic_ticks_per_ms.rs": "calibration, before start",
    "src/arch/x86_64/interrupt/apic/timer_ops.rs": "timer_oneshot, timer_enable, timer_rearm",
    "src/arch/x86_64/interrupt/apic/timer_mask.rs": "timer_mask, timer_unmask",
    "src/arch/x86_64/interrupt/apic/init_xapic.rs": "masks the entry at bring-up",
    "src/arch/x86_64/interrupt/apic/init_x2apic.rs": "masks the entry at bring-up",
}
CALL = re.compile(r"(?<![\w:])(?:[\w:]*::)?(" + "|".join(ARMS) + r")\s*\(")
WRITE = re.compile(r"\b(lapic_write_raw|mmio_w32|wrmsr)\s*\(\s*(" + "|".join(REGISTERS) + r")\b")


def findings(path, text):
    """What `text`, the file at `path`, does that only the allowed files may."""
    out = []
    for n, line in enumerate(text.splitlines(), 1):
        code = line.split("//", 1)[0]
        if re.search(r"\bfn\s+(" + "|".join(ARMS) + r")\b", code):
            continue
        if CALL.search(code) and path not in CALLERS:
            out.append(f"{path}:{n}: arms or stops a CPU's timer outside wake_timer: {line.strip()}")
        if WRITE.search(code) and path not in WRITERS:
            out.append(f"{path}:{n}: writes a timer register: {line.strip()}")
    return out


def main():
    bad = []
    for d, _, files in os.walk("src"):
        for f in files:
            if f.endswith(".rs"):
                p = os.path.join(d, f)
                with open(p, encoding="utf-8") as fh:
                    bad += findings(p, fh.read())
    for line in bad:
        print(line)
    if bad:
        return 1
    print("ok only wake_timer arms a running CPU's timer")
    return 0


if __name__ == "__main__":
    sys.exit(main())

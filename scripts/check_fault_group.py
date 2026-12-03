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
"""A fault ends its whole process (src/process/exit/fault_group.rs): the
lines that keep it from hanging a CPU or tearing a thread down twice.

  - The wait for the group's claim answers TLB shootdowns: it runs with
    interrupts masked, and the claimant's teardown of the shared address
    space may wait on this CPU.
  - A waiting thread parks once it is no longer alive, and takes over a
    claim whose claimant is no longer alive.
  - Teardown gives up a dead thread's claims, and runs once per process.
  - exit_and_yield waits, answering shootdowns, for a teardown another CPU
    holds.
  - Every x86 exception handler ends a user thread through
    end_group_on_exception, never exit_and_yield itself.
  - The threads ended are chosen by fault_select::ends, the function the
    Lean model (Formal/Cap/FaultGroup.lean) is proved against, in a file
    that imports nothing so the extraction reads it alone.

  check_fault_group.py [--root DIR] [--self-test]
"""

import argparse
import sys
from pathlib import Path

PINS = {
    "src/process/exit/fault_group.rs": [
        """    while !claim(tgid, pid) {
        if !alive(pid) {
            super::park::park(pid)
        }
        crate::smp::serve_shootdowns();
        core::hint::spin_loop();
    }""",
        """    if alive(holder) {
        return false;
    }""",
        ".filter(|p| ends(p.pid, p.thread_group_id(), live(&p.state), pid, tgid))",
        "crate::smp::lock_responsive(&ENDING)",
    ],
    "src/process/exit/fault_select.rs": [
        "    q != faulting && q_tgid == tgid && q_live\n",
    ],
    "src/process/exit/teardown.rs": [
        "    if pcb.teardown_claimed.swap(true, Ordering::AcqRel) {\n        return;\n    }",
        "    *pcb.state.lock() = ProcessState::Zombie(exit_code);\n    super::fault_group::release_claims_of(pid);\n",
    ],
    "src/process/exit/exit_and_yield.rs": [
        """        while super::fault_group::alive(pid) {
            crate::smp::serve_shootdowns();
            core::hint::spin_loop();
        }""",
    ],
}

# A plain lock on ENDING would spin deaf to shootdowns.
ABSENT = {"src/process/exit/fault_group.rs": ["ENDING.lock()"],
          # The proof's extraction reads fault_select.rs alone.
          "src/process/exit/fault_select.rs": ["use ", "crate::"]}

# Every x86 exception handler ends a user thread through the group end: one
# that called exit_and_yield itself would end only the faulting thread.
HANDLERS = "src/interrupts/handlers/exceptions"


def handler_files(root):
    return sorted(str(p.relative_to(root)) for p in (root / HANDLERS).rglob("*.rs"))


def check(read, handlers=()):
    bad = []
    for path in handlers:
        if "exit_and_yield(" in read(path):
            bad.append(f"{path}: ends a user thread with exit_and_yield, not end_group_on_exception")
    for path, pins in PINS.items():
        text = read(path)
        for pin in pins:
            if pin not in text:
                bad.append(f"{path}: missing {pin.strip().splitlines()[0]!r}")
    for path, lines in ABSENT.items():
        text = read(path)
        for line in lines:
            if line in text:
                bad.append(f"{path}: has {line!r}")
    return bad


def self_test(root):
    hs = handler_files(root)
    files = {p: (root / p).read_text() for p in set(PINS) | set(ABSENT) | set(hs)}
    assert not check(files.__getitem__, hs), "the tree itself fails"
    mutants = []
    for path, pins in PINS.items():
        for pin in pins:
            mutants.append((path, pin, None))
    mutants.append(("src/process/exit/fault_group.rs", "crate::smp::serve_shootdowns();\n        core::hint", "core::hint"))
    mutants.append(("src/process/exit/fault_group.rs", "crate::smp::lock_responsive(&ENDING)", "ENDING.lock()"))
    pf = HANDLERS + "/page_fault.rs"
    mutants.append((pf, "crate::process::exit::end_group_on_exception(crate::process::signal::SIGSEGV, -11)",
                    "crate::process::exit::exit_and_yield(-11, true)"))
    mutants.append(("src/process/exit/fault_select.rs", "pub fn ends(", "use crate::process::core::Pid;\npub fn ends("))
    for path, old, new in mutants:
        m = dict(files)
        assert old in m[path], (path, old)
        m[path] = m[path].replace(old, "") if new is None else m[path].replace(old, new, 1)
        if not check(m.__getitem__, hs):
            sys.exit(f"check_fault_group: self-test: a mutant of {path} passed: {old.strip().splitlines()[0]!r}")
    print(f"check_fault_group: self-test: {len(mutants)} mutants, each refused")


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", type=Path, default=Path("."))
    ap.add_argument("--self-test", action="store_true")
    a = ap.parse_args()
    if a.self_test:
        self_test(a.root)
        return 0
    hs = handler_files(a.root)
    bad = check(lambda p: (a.root / p).read_text(), hs)
    for line in bad:
        print(f"check_fault_group: {line}")
    print(f"check_fault_group: {sum(map(len, PINS.values()))} pins and {len(hs)} exception handlers, {len(bad)} broken")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())

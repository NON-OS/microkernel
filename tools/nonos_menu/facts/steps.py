# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""How far make image is, read from what it prints. Each step begins with a
line of the build itself; the parts are counted by their signatures, against
the number the build says at its start. Nothing here is a guess: with no such
line there is no number."""

import re
import time

STEPS = ("Check the choice", "Apps and drivers", "Kernel", "Sign with your key", "Write the image", "Check the image")
TOTAL = re.compile(r"Parts to build: (\d+)")
BUILDS = re.compile(r"Building (\S+) capsule\.\.\.")
SIGNED = re.compile(r"Signing (\S+) capsule manifest\.\.\.")
ALL = re.compile(r"Signed and attested (\d+) included capsules")
# (what the line holds, the step it begins, what is being done)
MARKS = (("Building kernel (", 2, "The kernel"), ("Building UEFI bootloader", 2, "The loader"), ("Signing kernel (", 3, "Signing"),
         ("Packaging EFI System Partition", 4, "Writing the image"), ("Bootable image ready", 5, "Checking the image"))


def clock(seconds):
    """A time passed: 12 s, 3 min 12 s, 1 h 04 min."""
    s = int(seconds)
    if s < 60:
        return f"{s} s"
    return f"{s // 60} min {s % 60} s" if s < 3600 else f"{s // 3600} h {s % 3600 // 60:02d} min"


class Steps:
    def __init__(self, names=None, now=time.monotonic):
        """`names` {handle or program: the name for people}."""
        self.names, self.clock = names or {}, now
        self.at, self.parts, self.total, self.what = 0, set(), 0, "Reading the choice"
        self.began, self.took = {0: now()}, {}
        self.start, self.status, self.stopped = now(), None, False
        self.last = []                  # the last lines, for the log and a failure

    def feed(self, line):
        line = re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", line).rstrip()
        self.last = (self.last + [line])[-2000:]
        total, builds, signed, all_ = (r.search(line) for r in (TOTAL, BUILDS, SIGNED, ALL))
        if total:
            self.total = int(total.group(1))
            self.go(1)
            self.what = "Reading what is there already"
        elif builds:
            self.go(1)
            self.what = self.names.get(builds.group(1), builds.group(1))
        elif signed:
            self.go(1)
            self.parts.add(signed.group(1))
            self.what = "Signed: " + self.names.get(signed.group(1), signed.group(1))
        elif all_:
            self.total = int(all_.group(1))
            self.parts = set(range(self.total))
        elif self.at == 1 and "zk_root_cache" in line or line.startswith("Enrolling"):
            self.what = "Proofs of every part"
        else:
            for words, step, what in MARKS:
                if words in line:
                    self.go(step)
                    self.what = what

    def go(self, step):
        if step > self.at:
            now = self.clock()
            for s in range(self.at, step):
                self.took[s] = now - self.began.get(s, now)
            self.at = step
            self.began[step] = now

    def end(self, status):
        self.status, self.stop = status, self.clock()
        if status == 0:
            self.go(len(STEPS))
            self.what = "Done"

    @property
    def passed(self):
        return (self.stop if self.status is not None else self.clock()) - self.start

    def rows(self):
        """[(name, value, done, now or waiting)]"""
        out = []
        for i, name in enumerate(STEPS):
            state = "done" if i < self.at else "now" if i == self.at else "waiting"
            value = clock(self.took[i]) if state == "done" and self.took.get(i, 0) >= 1 else ""
            if i == 1 and self.total and state != "waiting":
                value = f"{min(len(self.parts), self.total)} of {self.total}"
            out.append((name, value, "stopped" if state == "now" and self.status else state))
        return out

    def share(self):
        """The part of the counted steps that is done, 0 to 1."""
        whole = self.total + len(STEPS) - 1
        done = min(len(self.parts), self.total) + self.at - (self.at > 1)
        return min(1.0, done / whole) if self.status != 0 else 1.0

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Take the guest link down and up again during a timed capture, so the
capture holds what the guest sends when its network goes away and comes back.

It is not a move to a network of another shape: the same user network
returns, with the same addresses, so it tests the loss of carrier and what
the guest sends to get a lease again, not a new subnet. Each change is QMP
set_link on the netdev net0, which QEMU passes on to the NIC peered with it,
so the guest sees its carrier drop.

filter-dump stamps a frame with the second its filter was attached plus the
virtual clock of the VM, not the host clock, so no host time can be placed
among the frames. Each return therefore gets captures of its own, attached
while the link is still down: no frame passes then, so those files hold
exactly what the guest sent and was sent after the link came back, and a
judge reads them alone. The record beside the capture names them, with the
host time of each change. A run that ended before its last change happened
did not test what it says, and fails."""

import json
import os
from pathlib import Path

FORMAT = "nonos-link-changes/1"


def links_path(path):
    """Where a capture with link changes records them, beside `path`."""
    root, _ = os.path.splitext(path)
    return root + "-links.json"


def after_path(path, n):
    """Where the egress after the nth return of the link goes, beside `path`;
    its ingress goes beside that, as machine.ingress_path names it."""
    root, ext = os.path.splitext(path)
    return f"{root}-up{n}{ext or '.pcap'}"


def parse(specs, capture_seconds):
    """Return [(offset, up)] from "AT:DOWN" specs, or raise ValueError.

    AT counts seconds from the start of the capture, DOWN is how long the
    link stays down. Changes may not overlap, and the link is up again
    before the capture ends, so the capture holds what follows each return."""
    events, free_from = [], 0
    for spec in specs:
        at, sep, down = spec.partition(":")
        if not sep or not at.isdigit() or not down.isdigit() or int(at) <= 0 or int(down) <= 0:
            raise ValueError(f"--link-down {spec}: want AT:DOWN, two positive whole seconds")
        at, down = int(at), int(down)
        if at <= free_from:
            raise ValueError(f"--link-down {spec}: starts before the change ahead of it ends")
        if at + down >= capture_seconds:
            raise ValueError(f"--link-down {spec}: the link must be up again before the capture ends")
        events += [(at, False), (at + down, True)]
        free_from = at + down
    return events


class Schedule:
    """The changes still to make, and the record of those made."""

    def __init__(self, events, output, clock):
        self.pending = list(events)
        self.output = output
        self.path = links_path(output)
        self.clock = clock
        self.made = []

    def due(self, elapsed):
        """Pop the changes whose offset has come, in order."""
        ready = [e for e in self.pending if e[0] <= elapsed]
        self.pending = self.pending[len(ready):]
        return [up for _, up in ready]

    def outputs(self):
        """Every file the changes asked for will write, the record first."""
        ups = sum(1 for _, up in self.pending if up)
        return [self.path] + [after_path(self.output, n) for n in range(1, ups + 1)]

    def returns(self):
        """How many times the link has come back so far."""
        return sum(1 for change in self.made if change["up"])

    def note(self, up, offset, after=None):
        """Record one change QEMU accepted, and rewrite the record whole, so a
        run cut short still leaves the changes it made. `at` is host time."""
        change = {"at": round(self.clock(), 6), "offset": round(offset, 3), "up": up}
        if after:
            change["egress"] = os.path.basename(after)
        self.made.append(change)
        Path(self.path).write_text(json.dumps({"format": FORMAT, "netdev": "net0",
                                               "changes": self.made}, indent=1) + "\n")

    def complete(self):
        return not self.pending

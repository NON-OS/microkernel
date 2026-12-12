# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The juror step of the OS (userland/nonos_nox_work, jury_step.rs) against
the real NoxJury. Panels go through a draw, commits, reveals, a resolve, a
finalize, a reopen and a failure; at each point the answers of panelOf,
decisionOf and the draw queue, the head block and its timestamp, the machine
and the step the OS must take are a line of tests/fixtures/jury_step.txt.
Here each named step is taken by the jury in the next block and, where the
line waits or is done, no draw, commit, reveal, resolve or finalize is,
except the one commit or reveal a margin line holds back near the end of
its window. tests/jury.rs holds jury_step.rs to the same lines."""

import os

import boa
from eth_utils import keccak

from jury_kit import build_court, commit, mine_with_hashes, operator_of
from mix_kit import header, set_hash

FIXTURE = os.path.join(os.path.dirname(__file__), "..", "..", "..", "userland",
                       "nonos_nox_work", "tests", "fixtures", "jury_step.txt")
PANEL_OF = bytes.fromhex("b478794e")
DECISION_OF = bytes.fromhex("5c164624")
D = 3 * 7200 + 100
MARGIN = 300


def at_block(n):
    boa.env.time_travel(blocks=n - boa.env.evm.patch.block_number)
    mine_with_hashes(0)


def warp(ts):
    """Moves the clock, not the block, so the draw hashes stay."""
    boa.env.evm.patch.timestamp = ts


def salt(m):
    return keccak(b"salt" + m)


class Walk:
    def __init__(self, token):
        boa.env.set_random_seed(7)  # the juror operators, whatever ran before
        self.court = build_court(token)
        self.jury = self.court.jury
        self.rows = []

    def view(self, sel, jid):
        return boa.env.raw_call(self.jury.address, data=sel + jid).output

    def proof(self, jid):
        n = self.jury.panelOf(jid)[5]
        hd = header(n, keccak(b"mix" + jid))
        if 0 < boa.env.evm.patch.block_number - n <= 256:
            set_hash(n, keccak(hd))
        return hd

    def as_op(self, m, f):
        with boa.env.prank(operator_of(self.court, m)):
            return f()

    def tries(self, jid, m):
        j, hd = self.jury, self.proof(jid)
        return {"draw-header": lambda: j.draw(jid, hd), "draw-bare": lambda: j.draw(jid),
                "commit": lambda: self.as_op(m, lambda: j.commitVote(jid, m, commit(jid, m, 1, salt(m)))),
                "reveal": lambda: self.as_op(m, lambda: j.revealVote(jid, m, 1, salt(m))),
                "resolve": lambda: j.resolve(jid), "finalize": lambda: j.finalize(jid)}

    def taken(self, f):
        with boa.env.anchor():
            try:
                f()
                return True
            except boa.BoaError:
                return False

    def snap(self, label, jid, m):
        patch = boa.env.evm.patch
        first = self.jury.queued(self.jury.queueHead()) == jid
        row = [label, str(int(first)), str(patch.block_number - 1), str(patch.timestamp - 1),
               m.hex(), self.view(PANEL_OF, jid).hex(), self.view(DECISION_OF, jid).hex()]
        self.rows.append(" ".join(row))
        took = {k for k, f in self.tries(jid, m).items() if self.taken(f)}
        if label.startswith("wait") or label in ("behind", "done"):
            allowed = {"commit", "reveal"} if label == "wait-margin" else set()
            assert took <= allowed and (took or label != "wait-margin"), (label, took)
        else:
            assert label in took, (label, took)

    def do(self, jid, m, what):
        self.tries(jid, m)[what]()

    def jurors(self, jid):
        return list(self.jury.panelOf(jid)[10])


def walk(token):
    w = Walk(token)
    j, me0 = w.jury, w.court.machines[0][0]
    at_block(D)
    a = w.court.sink.open_panel(1, b"\x0a" * 32, [])
    b = w.court.sink.open_panel(1, b"\x0b" * 32, [])
    w.snap("wait-block", a, me0)
    w.snap("behind", b, me0)
    at_block(j.panelOf(a)[5] + 2)
    w.snap("draw-header", a, me0)
    w.do(a, me0, "draw-header")
    js = w.jurors(a)
    me, out = js[0], next(m for m, _ in w.court.machines if m not in js)
    w.snap("commit", a, me)
    w.snap("wait-time", a, out)
    for m in js[:4]:
        w.do(a, m, "commit")
    w.snap("wait-time", a, me)
    commit_end, reveal_end = j.panelOf(a)[6], j.panelOf(a)[7]
    warp(commit_end - MARGIN)
    w.snap("wait-margin", a, js[4])
    w.do(a, js[4], "commit")
    warp(commit_end)
    w.snap("reveal", a, me)
    for m in js[:3]:
        w.do(a, m, "reveal")
    w.snap("wait-time", a, me)
    warp(reveal_end - MARGIN)
    w.snap("wait-margin", a, js[3])
    warp(reveal_end)
    w.snap("resolve", a, me)
    w.do(a, me, "resolve")
    w.snap("wait-time", a, me)
    warp(j.decisionOf(a)[1])
    w.snap("finalize", a, me)
    w.do(a, me, "finalize")
    w.snap("done", a, me)
    w.snap("draw-header", b, me0)
    w.do(b, me0, "draw-header")
    js = w.jurors(b)
    for m in js:
        w.do(b, m, "commit")
    warp(j.panelOf(b)[6])
    for m in js:
        w.do(b, m, "reveal")
    w.snap("resolve", b, js[0])
    c = w.court.sink.open_panel(1, b"\x0c" * 32, [])
    at_block(j.panelOf(c)[5] + 200)
    w.snap("draw-bare", c, me0)
    w.do(c, me0, "draw-bare")
    js = w.jurors(c)
    for m in js:
        w.do(c, m, "commit")
    warp(j.panelOf(c)[6])
    w.do(c, js[0], "reveal")
    warp(j.panelOf(c)[7])
    w.do(c, js[0], "resolve")
    assert j.panelOf(c)[1] == 1 and j.panelOf(c)[2] == 1
    w.snap("wait-block", c, js[0])
    at_block(j.panelOf(c)[5] + 2)
    w.do(c, me0, "draw-header")
    warp(j.panelOf(c)[7])
    w.do(c, me0, "resolve")
    assert j.panelOf(c)[2] == 4
    w.snap("done", c, me0)
    return "\n".join(w.rows) + "\n"


def test_each_step_of_the_os_is_what_the_jury_takes(token):
    rows = walk(token)
    if os.environ.get("NONOS_WRITE_JURY_STEP"):
        with open(FIXTURE, "w") as f:
            f.write(rows)
    with open(FIXTURE) as f:
        assert f.read() == rows

# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test jury only, for the proof bounty: records each panel a client
        opens, answers panelOf and appealOf as the test sets them, names the
        clients the test gives it, and delivers the verdict the test
        chooses, as NoxJury does. Its open, panelOf, appealOf and isClient
        have the ABI of both NoxJury.vy and the Solidity NoxJury, so the
        Vyper bounty and the Solidity reference run on it alike.
        Never deployed.
"""

interface Sink:
    def onVerdict(juryId: bytes32, outcome: uint256, failed: bool, winners: DynArray[address, 5]): nonpayable

struct Panel:
    subjectKind: uint8
    round: uint8
    state: uint8
    seated: uint8
    revealed: uint8
    drawBlock: uint64
    commitEnd: uint64
    revealEnd: uint64
    subjectId: bytes32
    seat: uint256
    jurors: bytes32[5]
    commits: bytes32[5]
    votes: uint256[5]
    exclude: DynArray[bytes32, 14]

opened: public(uint256)
excluded: public(HashMap[bytes32, DynArray[bytes32, 9]])
clientOf: public(HashMap[bytes32, address])
appealOf: public(HashMap[bytes32, bytes32])
named: DynArray[address, 4]
panels: HashMap[bytes32, Panel]


@external
def name_clients(who: DynArray[address, 4]):
    self.named = who


@external
@view
def clients(i: uint256) -> address:
    assert i < 4, "past the clients"
    if i < len(self.named):
        return self.named[i]
    return empty(address)


@external
@view
def isClient(who: address) -> bool:
    return who in self.named


@external
def open(kind: uint8, subject: bytes32, exclude: DynArray[bytes32, 9]) -> bytes32:
    self.opened += 1
    jid: bytes32 = keccak256(abi_encode(kind, subject, self.opened))
    self.excluded[jid] = exclude
    self.clientOf[jid] = msg.sender
    self.panels[jid].subjectKind = kind
    self.panels[jid].subjectId = subject
    self.panels[jid].state = 1
    return jid


@external
def draw_panel(jid: bytes32, jurors: bytes32[5], commit_end: uint64):
    self.panels[jid].state = 2
    self.panels[jid].seated = 5
    self.panels[jid].jurors = jurors
    self.panels[jid].commitEnd = commit_end


@external
def set_appeal(aid: bytes32, jid: bytes32):
    self.appealOf[aid] = jid
    self.clientOf[aid] = self.clientOf[jid]


@external
@view
def panelOf(jid: bytes32) -> Panel:
    return self.panels[jid]


@external
def deliver(jid: bytes32, outcome: uint256, failed: bool, winners: DynArray[address, 5]):
    extcall Sink(self.clientOf[jid]).onVerdict(jid, outcome, failed, winners)

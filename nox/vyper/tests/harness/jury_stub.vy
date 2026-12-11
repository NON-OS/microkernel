# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test jury only: records each panel a client opens and delivers the
        verdict the test chooses, as NoxJury delivers one. As NoxJury, the
        jury id is taken from the subject and a subject opens once ("wrong
        state"), so a client that reused a subject is refused here too.
        Never deployed.
"""

interface Sink:
    def onVerdict(juryId: bytes32, outcome: uint256, failed: bool, winners: DynArray[address, 5]): nonpayable

interface Held:
    def held() -> uint256: view

opened: public(uint256)
excluded: public(HashMap[bytes32, DynArray[bytes32, 9]])
clientOf: public(HashMap[bytes32, address])
# With watching set, open() records what the client holds at the call, to
# show its effects come before the call (checks, effects, interactions).
watching: public(bool)
heldSeen: public(uint256)


@external
def watch():
    self.watching = True


@external
@view
def isClient(who: address) -> bool:
    return True


@external
def open(kind: uint8, subject: bytes32, exclude: DynArray[bytes32, 9]) -> bytes32:
    self.opened += 1
    if self.watching:
        self.heldSeen = staticcall Held(msg.sender).held()
    jid: bytes32 = keccak256(abi_encode(kind, subject))
    assert self.clientOf[jid] == empty(address), "wrong state"
    self.excluded[jid] = exclude
    self.clientOf[jid] = msg.sender
    return jid


@external
def deliver(jid: bytes32, outcome: uint256, failed: bool, winners: DynArray[address, 5]):
    extcall Sink(self.clientOf[jid]).onVerdict(jid, outcome, failed, winners)

# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title jury_state
@notice The jury panels, decisions and appeal deposits. Panels of five
        bonded machines are drawn by bond weight; the contracts that may
        open one (the settlement and up to four clients the bond also
        names) are fixed at construction. The only NOX the jury holds is
        appeal deposits and the credit they become.
        Specification: formal/Formal/Nox/Jury.lean, BondPair.lean.
"""

from . import INoxJuryBond

SIZE: constant(uint256) = 5
MAJORITY: constant(uint256) = 3
MAX_TRIES: constant(uint256) = 64
MAX_EXCLUDE: constant(uint256) = 9
MAX_CLIENTS: constant(uint256) = 4
BITS: constant(uint256) = 8
DRAW_DELAY: constant(uint256) = 5
# The bond epoch (bond_draw.vy EPOCH_BLOCKS): a panel is drawn in the epoch
# of its draw block, on the draw weights of that epoch start.
EPOCH_BLOCKS: constant(uint256) = 7200
COMMIT_WINDOW: constant(uint256) = 172800
REVEAL_WINDOW: constant(uint256) = 172800
APPEAL_WINDOW: constant(uint256) = 172800
APPEAL_SEATS: constant(uint256) = 5
ROUND_APPEAL: constant(uint8) = 2
TAG_JURY: constant(bytes32) = keccak256("NONOS.nox.jury.v1")

# PanelState: None, Open, Drawn, Resolved, Failed.
OPEN: constant(uint8) = 1
DRAWN: constant(uint8) = 2
RESOLVED: constant(uint8) = 3
FAILED: constant(uint8) = 4
# DecisionState: None, Appealable, Appealed, Final.
APPEALABLE: constant(uint8) = 1
APPEALED: constant(uint8) = 2
FINAL: constant(uint8) = 3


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


struct Decision:
    state: uint8
    appealEnd: uint64
    appellant: address
    outcome: uint256
    deposit: uint256
    appealId: bytes32
    winners: DynArray[address, 5]


# Emitted when a first panel or an appeal panel opens.
event JuryOpened:
    juryId: indexed(bytes32)
    subjectKind: uint8
    subjectId: indexed(bytes32)
    drawBlock: uint64

# Emitted when a decision becomes final.
event VerdictFinal:
    juryId: indexed(bytes32)
    outcome: uint256
    reversed: bool

bond: public(immutable(INoxJuryBond))  # paired: the bond that names this jury
# When the genesis releases of the bond stop counting: its genesis plus its
# GENESIS_PERIOD, read from the bond at construction (review J2).
genesisEnd: public(immutable(uint256))
COUNT_MAX: constant(uint256) = 2**112 - 1
settlement: public(immutable(address))  # paired: the settlement the bond names
clients: public(immutable(address[MAX_CLIENTS]))  # paired: contracts the bond names

panels: HashMap[bytes32, Panel]
clientOf: public(HashMap[bytes32, address])
decisions: HashMap[bytes32, Decision]
appealOf: public(HashMap[bytes32, bytes32])
credit: public(HashMap[address, uint256])
held: public(uint256)
totalCredit: public(uint256)
# Panels waiting for a draw, in the order they opened (review J1): only the
# oldest is drawn, so every panel sees the seats of the panels before it,
# whoever calls draw.
queued: public(HashMap[uint256, bytes32])
queueHead: public(uint256)
queueTail: public(uint256)


@deploy
def __init__(bond_: INoxJuryBond, settlement_: address, clients_: DynArray[address, MAX_CLIENTS]):
    assert staticcall bond_.jury() == self and staticcall bond_.settlement() == settlement_, "not paired"
    fixed: address[MAX_CLIENTS] = empty(address[MAX_CLIENTS])
    for i: uint256 in range(MAX_CLIENTS):
        if i == len(clients_):
            break
        # A client of the bond, or the TPM challenge the bond names, which
        # holds no lock on any bond.
        c: address = clients_[i]
        assert c != empty(address) and (staticcall bond_.isClient(c)
                                        or c == staticcall bond_.tpmChallenge()), "not paired"
        fixed[i] = c
    bond = bond_
    settlement = settlement_
    clients = fixed
    genesisEnd = staticcall bond_.genesis() + staticcall bond_.GENESIS_PERIOD()


@internal
@view
def _may_open(who: address) -> bool:
    if who == settlement:
        return True
    return who != empty(address) and who in clients


@internal
@view
def _panel(jid: bytes32) -> Panel:
    p: Panel = self.panels[jid]
    assert p.state != 0, "unknown jury"
    return p


@internal
@view
def _jury_id(kind: uint8, subject: bytes32, round: uint8) -> bytes32:
    return keccak256(abi_encode(TAG_JURY, chain.id, self, kind, subject, round))


@internal
@view
def _seat_of(p: Panel, m: bytes32) -> uint256:
    for i: uint256 in range(SIZE):
        if i < convert(p.seated, uint256) and p.jurors[i] == m:
            return i
    raise "not juror"


@internal
@pure
def _excluded(p: Panel, m: bytes32) -> bool:
    if m in p.exclude:
        return True
    for i: uint256 in range(SIZE):
        if i < convert(p.seated, uint256) and p.jurors[i] == m:
            return True
    return False


@internal
def _unseat(jid: bytes32):
    # The seated jurors and the seat, not the whole panel.
    seated: uint256 = convert(self.panels[jid].seated, uint256)
    seat: uint256 = self.panels[jid].seat
    for i: uint256 in range(SIZE):
        if i < seated:
            extcall bond.unseat(self.panels[jid].jurors[i], seat)


@internal
def _credit(to: address, amount: uint256):
    self.credit[to] += amount
    self.totalCredit += amount


@internal
def _enqueue(jid: bytes32):
    self.queued[self.queueTail] = jid
    self.queueTail += 1


@internal
@view
def _draw_block() -> uint64:
    """A draw block DRAW_DELAY ahead, inside the current epoch, or the same
    delay into the next epoch when the current one ends first."""
    b: uint256 = block.number + DRAW_DELAY
    if b // EPOCH_BLOCKS != block.number // EPOCH_BLOCKS:
        b = (block.number // EPOCH_BLOCKS + 1) * EPOCH_BLOCKS + DRAW_DELAY
    return convert(b, uint64)


@internal
@view
def _draw_count() -> uint256:
    """The machines a draw in this epoch can count on (review J2): those
    with draw weight when the epoch began, less every one that lost it
    since, the genesis class only while the genesis period lasts.
    Exact while every machine on a release that stopped counting is
    pruned."""
    cw: uint256 = 0
    gw: uint256 = 0
    dw: uint256 = 0
    cw, gw, dw = staticcall bond.drawCounts()
    # Each word is {live, base, tag} (bond_draw.vy): as the epoch began it
    # is base when its tag is this epoch, else live; the downs word counts
    # only in the epoch it records.
    tag: uint256 = block.number // EPOCH_BLOCKS + 1
    a: uint256 = cw & COUNT_MAX
    if cw >> 224 >= tag:
        a = (cw >> 112) & COUNT_MAX
    g: uint256 = gw & COUNT_MAX
    if gw >> 224 >= tag:
        g = (gw >> 112) & COUNT_MAX
    dn: uint256 = 0
    dg: uint256 = 0
    if dw >> 224 >= tag:
        dn = dw & COUNT_MAX
        dg = (dw >> 112) & COUNT_MAX
    # While the genesis releases count, every slot of the epoch start counts
    # less every loss; after, only the other class does, less its losses
    # (a slot that moved out of the genesis class and then lost its weight
    # is a loss of the other class).
    if block.timestamp < genesisEnd:
        if a > dn + dg:
            return a - dn - dg
        return 0
    if a - g > dn:
        return a - g - dn
    return 0

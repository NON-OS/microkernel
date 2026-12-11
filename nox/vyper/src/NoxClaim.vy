# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title NOX v2 for old NOX holders, by a balance snapshot
@notice Holds the whole supply of NOX v2 from its deployment. The deployer
        fixes a Merkle root of every old NOX balance at one snapshot block,
        each leaf an address and its balance; the supply of v2 is the old token
        total supply at that block. Each address claims its balance once, by
        proof; anyone may submit the claim, and the v2 goes only to the
        address in the leaf. Nothing done to the old token after the
        snapshot (a mint, a move of balances, an upgrade, a pause) reaches
        v2. What is never claimed stays here forever: there is no sweep, no
        owner, no pause and no setter. formal/Formal/Nox/Token.lean: claims
        paid plus v2 held is the supply, and each address is paid once.
"""

from ethereum.ercs import IERC20

MAX_PROOF: constant(uint256) = 40

event Claimed:
    account: indexed(address)
    amount: uint256

new: public(immutable(IERC20))
root: public(immutable(bytes32))
snapshotBlock: public(immutable(uint256))
claimed: public(HashMap[address, bool])
paid: public(uint256)


@deploy
def __init__(new_: IERC20, root_: bytes32, snapshot_block: uint256):
    assert new_.address != empty(address) and root_ != empty(bytes32), "zero"
    # Paired with the v2 whose whole supply was created to this address.
    assert staticcall new_.balanceOf(self) == staticcall new_.totalSupply(), "not the holder"
    new = new_
    root = root_
    snapshotBlock = snapshot_block


@internal
@pure
def _leaf(account: address, amount: uint256) -> bytes32:
    """OpenZeppelin StandardMerkleTree leaf of (address, uint256)."""
    return keccak256(keccak256(abi_encode(account, amount)))


@external
@nonreentrant
def claim(account: address, amount: uint256, proof: DynArray[bytes32, MAX_PROOF]):
    assert not self.claimed[account], "claimed"
    assert amount != 0, "zero amount"
    h: bytes32 = self._leaf(account, amount)
    for p: bytes32 in proof:
        if convert(h, uint256) < convert(p, uint256):
            h = keccak256(concat(h, p))
        else:
            h = keccak256(concat(p, h))
    assert h == root, "not in snapshot"
    self.claimed[account] = True
    self.paid += amount
    assert extcall new.transfer(account, amount, default_return_value=True), "transfer failed"
    log Claimed(account=account, amount=amount)

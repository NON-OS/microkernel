# pragma version 0.4.3
# pragma evm-version cancun
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The shielded pool nullifiers
@notice A nullifier is accepted once. Before the proof of a batch is accepted each
        of its nullifiers must be unspent and unclaimed, and is claimed in
        transient storage for the rest of the transaction, so a second batch
        in the same transaction naming it is refused. The batch execution
        marks it spent. On the ERC-4337 path the claim happens in
        validation and the mark in execution; on the direct path, both in
        one call.
"""

spent: public(HashMap[bytes32, bool])
claimed: transient(HashMap[bytes32, bool])


@internal
def claim(nf: bytes32):
    """Refuses a spent or already claimed nullifier, then claims it."""
    assert not self.spent[nf], "spent"
    assert not self.claimed[nf], "claimed"
    self.claimed[nf] = True


@internal
def mark(nf: bytes32):
    """Records a claimed nullifier as spent."""
    self.spent[nf] = True

# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title What a shielded pool is fixed to at deployment
@notice The EntryPoint it serves as an ERC-4337 account, the final-layer
        verifier (refused unless its code hash is the one named), and the
        one token besides ETH it holds. Nothing here can change.
"""

ENTRY: public(immutable(address))  # paired: the canonical ERC-4337 EntryPoint, fixed at deployment
VERIFIER: public(immutable(address))
TOKEN: public(immutable(address))


@deploy
def __init__(entry: address, verifier: address, verifier_codehash: bytes32, token: address):
    assert verifier.codehash == verifier_codehash, "verifier code"
    ENTRY = entry
    VERIFIER = verifier
    TOKEN = token


@internal
@view
def only_entry():
    """Refuses any caller but the EntryPoint."""
    assert msg.sender == ENTRY, "entry"

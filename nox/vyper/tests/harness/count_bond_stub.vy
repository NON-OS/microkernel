# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test harness only: a bond that pairs with the jury count harness
        and reports the draw count words, genesis and clients a test sets. Never
        deployed.
"""

jury: public(address)
settlement: public(address)
genesis: public(uint256)
GENESIS_PERIOD: public(uint256)
words: uint256[3]
client: HashMap[address, bool]


@deploy
def __init__(jury_: address, settlement_: address, genesis_: uint256, period: uint256):
    self.jury = jury_
    self.settlement = settlement_
    self.genesis = genesis_
    self.GENESIS_PERIOD = period


@external
def set_words(cw: uint256, gw: uint256, dw: uint256):
    self.words = [cw, gw, dw]


@external
@view
def drawCounts() -> (uint256, uint256, uint256):
    return self.words[0], self.words[1], self.words[2]


@external
def set_client(who: address):
    self.client[who] = True


@external
@view
def isClient(who: address) -> bool:
    return self.client[who]


@external
@view
def tpmChallenge() -> address:
    return empty(address)

# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Builds the settlement against the test bond, and signs listings the way
an operator does: ECDSA over keccak256 of the ABI-encoded statement."""

import os
from dataclasses import dataclass

import boa
import rlp
from eth_abi import encode
from eth_keys import keys
from eth_utils import keccak, to_checksum_address

from conftest import CAP_CEILING, CAP_START, HERE, nox_load

SRC = os.path.join(HERE, "..", "src")
LISTING_T = ["uint8", "uint8", "bytes32", "uint256", "address", "bytes32", "bytes32", "uint256", "bytes32"]
STATEMENT_T = ["bytes32", "uint8", "bytes32", "uint64", "bytes32", "bytes32", "uint32"]
TAG_LISTING = keccak(b"NONOS.nox.listing.v1")
SEAT = 10**18
RELEASE = keccak(b"release")


def next_address(sender, offset=0):
    nonce = boa.env.evm.vm.state.get_nonce(bytes.fromhex(sender[2:])) + offset
    return to_checksum_address(keccak(rlp.encode([bytes.fromhex(sender[2:]), nonce]))[12:])


@dataclass
class Market:
    token: object
    bond: object
    s: object
    team: str


JURY_FEE = 10**17


def build(token, team, jury_fee=JURY_FEE, seat=SEAT):
    """Bond, settlement and jury, each paired with the others at deployment."""
    eoa = str(boa.env.eoa)
    planned = next_address(eoa, 1)
    planned_jury = next_address(eoa, 2)
    bond = nox_load(os.path.join(HERE, "harness", "bond.vy"), planned, seat)
    bond.pair_jury(planned_jury, token.address)
    s = nox_load(os.path.join(SRC, "NoxWorkSettlement.vy"), token.address, bond.address,
                 planned_jury, team, CAP_START, CAP_CEILING, jury_fee)
    assert s.address == planned
    jury = nox_load(os.path.join(SRC, "NoxJury.vy"), bond.address, s.address, [])
    assert jury.address == planned_jury
    m = Market(token, bond, s, team)
    m.jury = jury
    return m


class Operator:
    def __init__(self, market, seed):
        self.key = keys.PrivateKey(keccak(seed.encode()))
        self.address = self.key.public_key.to_checksum_address()
        self.machine = keccak(b"machine" + seed.encode())
        market.bond.enrol(self.machine, self.address, RELEASE, 100 * SEAT)

    def listing(self, model, price, payout, salt=b"\x01" * 32):
        return (1, model, b"\x00" * 32, price, payout, keccak(b"content"), b"\x00" * 32, SEAT, salt)

    def sign(self, market, listing, attestation=0, key=None):
        lid = keccak(encode(["bytes32", "uint256", "address", "bytes32", "bytes32", "bytes32"],
                            [TAG_LISTING, boa.env.evm.patch.chain_id, market.s.address,
                             self.machine, listing[5], listing[8]]))
        body = keccak(encode(LISTING_T, list(listing)))
        st = (self.machine, 1, lid, 0, body, RELEASE, attestation)
        sig = (key or self.key).sign_msg_hash(keccak(encode(STATEMENT_T, list(st))))
        return st, sig.to_bytes()[:64] + bytes([sig.v + 27])

    def statement(self, kind, subject, body, attestation=0):
        """A statement of any kind signed by this operator, with its signature."""
        st = (self.machine, kind, subject, 0, body, RELEASE, attestation)
        sig = self.key.sign_msg_hash(keccak(encode(STATEMENT_T, list(st))))
        return st, sig.to_bytes()[:64] + bytes([sig.v + 27])

    def list(self, market, listing, **kw):
        st, sig = self.sign(market, listing, **kw)
        return market.s.list(listing, st, sig)

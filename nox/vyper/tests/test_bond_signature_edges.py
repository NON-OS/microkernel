# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The edges of the statement signature check in src/bond_slash.vy: the
bound on s, each half of the length and v checks, and a signature for a
machine no one registered."""

import boa
import pytest
from eth_abi import encode
from eth_keys import keys
from eth_utils import keccak

from bond_kit import STATEMENT_T, TYPEHASH, Kit

N = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141
HALF_N = N // 2
R = 0x79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798


class _Op:
    """Stands in for an operator key where only the address is known."""

    def __init__(self, address):
        self.public_key = self
        self.address = address

    def to_checksum_address(self):
        return self.address


@pytest.fixture
def k(token):
    return Kit(token)


def _digest(k, st):
    domain = keccak(encode(["bytes32", "bytes32", "bytes32", "uint256", "address"], [
        keccak(b"EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)"),
        keccak(b"NONOS Bond"), keccak(b"1"), boa.env.evm.patch.chain_id, k.b.address]))
    return keccak(b"\x19\x01" + domain + keccak(encode(["bytes32"] + STATEMENT_T, [TYPEHASH] + list(st))))


def _sig(r, s, v):
    return r.to_bytes(32, "big") + s.to_bytes(32, "big") + bytes([v])


def _at(k, s, v):
    """A machine whose operator is the signer of (R, s, v) over its statement."""
    st, _ = k.statement(0)
    who = keys.Signature(vrs=(v - 27, R, s)).recover_public_key_from_msg_hash(_digest(k, st))
    k.ops[0] = _Op(who.to_checksum_address())
    k.register(0)
    return st


@pytest.mark.parametrize("v", [27, 28])
def test_s_at_half_the_order_is_taken(k, v):
    st = _at(k, HALF_N, v)
    assert k.b.verifyStatement(st, _sig(R, HALF_N, v))


@pytest.mark.parametrize("v", [27, 28])
def test_s_one_over_half_the_order_is_refused(k, v):
    st = _at(k, HALF_N + 1, v)
    assert not k.b.verifyStatement(st, _sig(R, HALF_N + 1, v))


def test_the_high_s_twin_of_a_good_signature_is_refused(k):
    k.register(0)
    st, sig = k.statement(0)
    s = int.from_bytes(sig[32:64], "big")
    twin = sig[:32] + (N - s).to_bytes(32, "big") + bytes([55 - sig[64]])
    assert k.b.verifyStatement(st, sig) and not k.b.verifyStatement(st, twin)


def test_a_short_signature_is_refused_not_reverted(k):
    k.register(0)
    st, sig = k.statement(0)
    assert not k.b.verifyStatement(st, sig[:64])


def test_a_machine_no_one_registered_has_no_signer(k):
    st, _ = k.statement(0)
    # r = 0 recovers to no address, the operator of an unknown machine.
    assert not k.b.verifyStatement(st, _sig(0, 1, 27))


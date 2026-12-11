# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The getters the OS reads at start and before a close: the settlement
GRACE() and the settlement and bond EIP-5267 eip712Domain(). Each domain
is the one its contract checks signatures under: a voucher or a statement
signed under the returned fields is accepted. Each answer is the standard
ABI encoding the domain_answer_matches of nonos_nox_config reads."""

import boa
import pytest
from eth_abi import encode
from eth_account import Account
from eth_account.messages import encode_typed_data
from eth_hash.auto import keccak

from bond_kit import STATEMENT_T, TYPEHASH, Kit
from conftest import fund
from market import build
from vouchers import DOMAIN, VOUCHER, voucher

DAY = 86400
PAYER = Account.from_key(b"\x31" * 32)
PAYEE = boa.env.generate_address("domain_payee")
RECLAIM = boa.env.generate_address("domain_reclaim")
NONE = b"\x00" * 32
SELECTOR = keccak(b"eip712Domain()")[:4]
TYPES = ["bytes1", "string", "string", "uint256", "address", "bytes32", "uint256[]"]


@pytest.fixture
def m(token, team):
    return build(token, team)


def raw_domain(contract):
    return boa.env.raw_call(contract.address, data=SELECTOR).output


def expected(name, contract):
    return encode(TYPES, [b"\x0f", name, "1", boa.env.evm.patch.chain_id, contract.address,
                          NONE, []])


def test_the_settlements_grace_is_the_close_delay(m):
    assert m.s.GRACE() == DAY
    fund(m.token, m.s, PAYER.address, 10**18)
    expiry = boa.env.evm.patch.timestamp + 10 * DAY
    with boa.env.prank(PAYER.address):
        cid = m.s.open(PAYEE, NONE, 10**18, expiry, RECLAIM)
    boa.env.time_travel(seconds=expiry + m.s.GRACE() - 1 - boa.env.evm.patch.timestamp)
    with boa.reverts("too early"):
        m.s.close(cid)
    boa.env.time_travel(seconds=1)
    m.s.close(cid)
    assert m.s.closed(cid)


def test_the_settlements_domain_is_the_one_vouchers_are_signed_under(m):
    assert raw_domain(m.s) == expected("NONOS Settlement", m.s)
    fields, name, version, chain_id, at, salt, extensions = m.s.eip712Domain()
    assert (fields, salt, extensions) == (b"\x0f", NONE, [])
    fund(m.token, m.s, PAYER.address, 10**18)
    expiry = boa.env.evm.patch.timestamp + 10 * DAY
    with boa.env.prank(PAYER.address):
        cid = m.s.open(PAYEE, NONE, 10**18, expiry, RECLAIM)
    v = voucher(cid, PAYER.address, PAYEE, NONE, 10**17, expiry)
    msg = {
        "types": {"EIP712Domain": DOMAIN, "Voucher": VOUCHER},
        "primaryType": "Voucher",
        "domain": {"name": name, "version": version, "chainId": chain_id,
                   "verifyingContract": str(at)},
        "message": dict(zip([f["name"] for f in VOUCHER], v)),
    }
    sig = Account.sign_message(encode_typed_data(full_message=msg), PAYER.key).signature
    m.s.settle([v], [sig])
    assert m.s.settled(cid) == 10**17


def test_the_bonds_domain_is_the_one_statements_are_signed_under(token):
    k = Kit(token)
    assert raw_domain(k.b) == expected("NONOS Bond", k.b)
    fields, name, version, chain_id, at, salt, extensions = k.b.eip712Domain()
    assert (fields, salt, extensions) == (b"\x0f", NONE, [])
    k.register(0)
    st, _ = k.statement(0)
    separator = keccak(encode(["bytes32", "bytes32", "bytes32", "uint256", "address"], [
        keccak(b"EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)"),
        keccak(name.encode()), keccak(version.encode()), chain_id, str(at)]))
    sh = keccak(encode(["bytes32"] + STATEMENT_T, [TYPEHASH] + list(st)))
    signed = k.ops[0].sign_msg_hash(keccak(b"\x19\x01" + separator + sh))
    assert k.b.verifyStatement(st, signed.to_bytes()[:64] + bytes([signed.v + 27]))

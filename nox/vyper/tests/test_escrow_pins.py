# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""tools/escrow_pins.py and an escrow order on the devnet set, on the local
EVM only. The set is deployed by deploy_plan from the inputs of
tools/devnet.py, so every address is the devnet one. The hash
userland/nonos_nox_config/src/escrow_pins.rs pins is what the compiled
escrow answers to FORWARDER_INITCODE_HASH(), and the generated file is up to
date. The order of userland/nonos_nox_meter/tests/fixtures/
escrow_order_devnet.txt, its id and deposit address derived by the OS
(nonos_nox_chunks under that hash), is the order the escrow makes of the
same terms: depositAddress(orderId) is the address the OS derived, NOX sent
there funds the order through fundFrom, and the deposit address is left
empty. A hash one bit off derives another address. No transaction leaves
the test EVM."""

import os
import re
import sys

import boa
from eth_abi import decode
from eth_utils import keccak, to_checksum_address

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tools"))
import deploy_plan  # noqa: E402
import escrow_pins  # noqa: E402

FIXTURE = os.path.join(escrow_pins.REPO, "userland", "nonos_nox_meter", "tests", "fixtures",
                       "escrow_order_devnet.txt")
TERMS_T = "(bytes32,bytes32,bytes32,address,address,uint256,uint64,uint64,bytes32,uint64,bytes32,bytes32,bytes32,bytes32)"
FUNDED = 1


def fixture():
    with open(FIXTURE) as f:
        return dict(line.split(" ", 1) for line in f.read().splitlines())


def pinned_hash():
    with open(escrow_pins.OUT) as f:
        return bytes.fromhex(re.search(r'hex32\("([0-9a-f]{64})"\)', f.read()).group(1))


def create2(escrow, salt, initcode_hash):
    return to_checksum_address(keccak(b"\xff" + bytes.fromhex(escrow[2:]) + salt + initcode_hash)[12:])


def test_the_generated_pins_are_the_compiled_ones():
    with open(escrow_pins.OUT) as f:
        assert f.read() == escrow_pins.render(), "run python3 -I tools/escrow_pins.py"


def test_a_devnet_order_funds_through_the_deposit_address_the_os_derives():
    fx = fixture()
    now, amount = int(fx["now"]), int(fx["amount"])
    order, deposit = bytes.fromhex(fx["order"]), to_checksum_address("0x" + fx["deposit"])
    (terms,) = decode([TERMS_T], bytes.fromhex(fx["terms"]))
    with escrow_pins.devnet_evm():
        boa.env.evm.patch.timestamp = now - 86400
        at, nox = escrow_pins.deploy()
        e = deploy_plan._at("NoxChunkEscrow", at["NoxChunkEscrow"])
        assert at["NoxChunkEscrow"].lower() == "0x" + fx["escrow"]
        h = bytes(e.FORWARDER_INITCODE_HASH())
        assert h == pinned_hash() == bytes.fromhex(fx["forwarder_initcode_hash"])
        assert terms[4].lower() == str(nox.address).lower(), "the token of the terms is the set NOX"
        assert bytes(e.orderId(terms)) == order
        assert e.depositAddress(order) == deposit == create2(at["NoxChunkEscrow"], order, h)
        boa.env.evm.patch.timestamp = now
        buyer, caller = boa.env.generate_address("buyer"), boa.env.generate_address("caller")
        nox.mint(buyer, amount)
        with boa.env.prank(buyer):
            nox.transfer(deposit, amount)
        with boa.env.prank(caller):
            got = e.fundFrom(terms, amount)
        assert bytes(got) == order
        state, funded = e.orderOf(order)[:2]
        assert (state, funded) == (FUNDED, amount)
        assert nox.balanceOf(deposit) == 0 and nox.balanceOf(e.address) == amount
        assert len(boa.env.get_code(deposit)) > 0, "the clone stands at the deposit address"


def test_a_hash_one_bit_off_derives_another_address():
    fx = fixture()
    escrow, order = "0x" + fx["escrow"], bytes.fromhex(fx["order"])
    h = bytearray(bytes.fromhex(fx["forwarder_initcode_hash"]))
    assert create2(escrow, order, bytes(h)) == to_checksum_address("0x" + fx["deposit"])
    h[31] ^= 1
    assert create2(escrow, order, bytes(h)) != to_checksum_address("0x" + fx["deposit"])

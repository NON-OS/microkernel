# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxChunkEscrow and NoxDepositForwarder, call by call: every external
function, its effect and each of its reverts. Chunks, trees, keys, order
ids and deposit addresses come from tests/escrow_kit.py, derived from
userland/nonos_nox_chunks, not from the contract."""

import os
import re
import subprocess

import boa
import pytest
from eth_abi import encode
from eth_utils import keccak

import escrow_kit as ek
from conftest import CAP_START, EPOCH, SRC, load, nox_load

# boa casts each deposit clone to the source of the forwarder and warns that the
# the 45 bytes of the clone are not the code of the forwarder, which they are not meant to be.
pytestmark = pytest.mark.filterwarnings("ignore:casted bytecode does not match")
PRICE = 10**19 + 7
SALT = b"\x05" * 32
CONTENT = bytes(range(256)) * 9 + b"tail"          # three chunks, the last padded


@pytest.fixture
def w(token, team):
    e, fwd = ek.deploy(token, team)
    pkg = ek.Package(CONTENT, keccak(b"K"))
    payee = boa.env.generate_address("payee")
    buyer = boa.env.generate_address("buyer")
    refund_to = boa.env.generate_address("refund-to")
    return type("W", (), dict(e=e, fwd=fwd, token=token, team=team, pkg=pkg, payee=payee,
                              buyer=buyer, refund_to=refund_to))


def terms(w, **kw):
    args = dict(pkg=w.pkg, payee=w.payee, token=w.token.address, amount=PRICE,
                deadline=ek.now() + 2 * ek.DAY, refund_to=w.refund_to)
    args.update(kw)
    return ek.terms(**args)


def funded(w, t=None):
    t = t or terms(w)
    w.token.mint(w.buyer, t[5])
    with boa.env.prank(w.buyer):
        w.token.approve(w.e.address, t[5])
        oid = w.e.fund(t)
    return t, oid


def delivered(w, t=None):
    t, oid = funded(w, t)
    with boa.env.prank(w.payee):
        w.e.deliver(t, w.pkg.key)
    return t, oid


def balance_sheet(w):
    return w.token.balanceOf(w.e.address) == w.e.total_credit() + w.e.held() + w.e.pooled()


# Construction and the forwarder ------------------------------------------

def test_the_pinned_forwarder_code_is_the_compiled_one():
    rt = subprocess.run(["vyper", "-p", SRC, "-f", "bytecode_runtime",
                         os.path.join(SRC, "NoxDepositForwarder.vy")],
                        capture_output=True, text=True, check=True).stdout.strip()
    code = bytes.fromhex(rt[2:])
    with open(os.path.join(SRC, "NoxChunkEscrow.vy")) as f:
        src = f.read()
    pinned = re.search(r"FORWARDER_CODEHASH: constant\(bytes32\) = 0x([0-9a-f]{64})", src).group(1)
    size = int(re.search(r"FORWARDER_RUNTIME: constant\(uint256\) = (\d+)", src).group(1))
    assert keccak(code).hex() == pinned and len(code) == size


def test_the_escrow_takes_only_the_forwarder_that_names_it(token, team):
    with boa.reverts("forwarder code"):
        nox_load(os.path.join(SRC, "NoxChunkEscrow.vy"), token.address, token.address, team,
                 CAP_START, CAP_START)
    other = nox_load(os.path.join(SRC, "NoxDepositForwarder.vy"), team)
    with boa.reverts("not paired"):
        nox_load(os.path.join(SRC, "NoxChunkEscrow.vy"), token.address, other.address, team,
                 CAP_START, CAP_START)
    with boa.reverts("zero address"):
        nox_load(os.path.join(SRC, "NoxDepositForwarder.vy"), "0x" + "00" * 20)


def test_the_escrow_refuses_a_zero_team_or_a_bad_cap(token, team):
    with boa.reverts("zero address"):
        ek.deploy(token, "0x" + "00" * 20)
    with boa.reverts("bad cap"):
        ek.deploy(token, team, 0, 1)
    with boa.reverts("bad cap"):
        ek.deploy(token, team, 2, 1)


def test_constants_and_views(w):
    assert w.e.MAX_DELIVERY() == ek.MAX_DELIVERY == 604800
    assert w.e.DISPUTE_WINDOW() == ek.DISPUTE_WINDOW == 259200
    assert w.e.feeBps() == 1000
    assert w.e.forwarder() == w.fwd.address and w.fwd.escrow() == w.e.address
    assert w.e.FORWARDER_INITCODE_HASH() == ek.initcode_hash(w.fwd.address)
    assert w.e.nox() == w.token.address and w.e.team() == w.team
    t = terms(w)
    oid = ek.order_id(w.e.address, t)
    assert w.e.orderId(t) == oid
    assert w.e.depositAddress(oid) == ek.deposit_address(w.e.address, oid, w.fwd.address)
    assert tuple(w.e.orderOf(oid)) == (0, 0, 0, 0, 0) and w.e.keyOf(oid) == b"\x00" * 32


def test_the_domain_is_what_the_os_checks(w):
    d = w.e.eip712Domain()
    assert d == (b"\x0f", "NONOS Escrow", "1", boa.env.evm.patch.chain_id, w.e.address,
                 b"\x00" * 32, [])
    assert keccak(b"NONOS Escrow").hex() == \
        "c100a8842b6497af2bf20fe8f9b9fc96d9bdf2b4cb4f4765ab31a68630f8dbf4"


def test_only_the_escrow_moves_a_deposit(w):
    with boa.reverts("not escrow"):
        w.fwd.allow(w.token.address, 1)


# fund ----------------------------------------------------------------------

def test_fund_holds_the_whole_amount(w):
    t, oid = funded(w)
    assert tuple(w.e.orderOf(oid)) == (1, PRICE, 0, ek.now(), 0)
    assert w.e.held() == PRICE and w.token.balanceOf(w.e.address) == PRICE
    assert balance_sheet(w)


@pytest.mark.parametrize("change, why", [
    (dict(token="0x" + "11" * 20), "wrong token"),
    (dict(amount=0), "zero amount"),
    (dict(payee="0x" + "00" * 20), "zero address"),
    (dict(window=ek.DISPUTE_WINDOW - 1), "wrong window"),
    (dict(deadline=1), "bad deadline"),
    (dict(deadline=None), "bad deadline"),
])
def test_fund_refuses_bad_terms(w, change, why):
    if change.get("deadline", 0) is None:
        change["deadline"] = ek.now() + ek.MAX_DELIVERY + 1
    t = terms(w, **change)
    w.token.mint(w.buyer, 10**20)
    with boa.env.prank(w.buyer):
        w.token.approve(w.e.address, 10**20)
        with boa.reverts(why):
            w.e.fund(t)


def test_fund_takes_a_deadline_from_now_to_max_delivery(w):
    for d in (ek.now(), ek.now() + ek.MAX_DELIVERY):
        funded(w, terms(w, deadline=d))


def test_an_order_is_funded_once(w):
    t, _ = funded(w)
    w.token.mint(w.buyer, PRICE)
    with boa.env.prank(w.buyer):
        w.token.approve(w.e.address, PRICE)
        with boa.reverts("order exists"):
            w.e.fund(t)


def test_fund_respects_the_cap(token, team):
    e, _ = ek.deploy(token, team, 10, 10)
    pkg = ek.Package(CONTENT, keccak(b"K"))
    buyer = boa.env.generate_address("b")
    t = ek.terms(pkg, team, token.address, 11, ek.now() + ek.DAY, buyer)
    token.mint(buyer, 11)
    with boa.env.prank(buyer):
        token.approve(e.address, 11)
        with boa.reverts("over cap"):
            e.fund(t)


def test_fund_refuses_a_payment_that_arrives_short(team):
    taxed = load("token.vy", 100)
    e, _ = ek.deploy(taxed, team)
    pkg = ek.Package(CONTENT, keccak(b"K"))
    buyer = boa.env.generate_address("b")
    t = ek.terms(pkg, team, taxed.address, PRICE, ek.now() + ek.DAY, buyer)
    taxed.mint(buyer, PRICE)
    with boa.env.prank(buyer):
        taxed.approve(e.address, PRICE)
        with boa.reverts("fee charged"):
            e.fund(t)


# fundFrom and the deposit address -------------------------------------------

def test_fund_from_takes_exactly_the_amount_from_the_deposit_address(w):
    t = terms(w)
    oid = ek.order_id(w.e.address, t)
    dep = w.e.depositAddress(oid)
    w.token.mint(dep, PRICE + 5)
    assert boa.env.evm.get_code(boa.util.abi.Address(dep)) == b""
    stranger = boa.env.generate_address("stranger")
    with boa.env.prank(stranger):
        assert w.e.fundFrom(t, PRICE) == oid
    code = boa.env.evm.get_code(boa.util.abi.Address(dep))
    assert code == ek.EIP1167_RUNTIME[0] + bytes.fromhex(w.fwd.address[2:]) + ek.EIP1167_RUNTIME[1]
    assert w.token.balanceOf(dep) == 5 and w.token.allowance(dep, w.e.address) == 0
    assert tuple(w.e.orderOf(oid))[:3] == (1, PRICE, 0) and w.e.held() == PRICE
    assert balance_sheet(w)


def test_fund_from_refuses_another_amount_or_a_short_deposit(w):
    t = terms(w)
    dep = w.e.depositAddress(ek.order_id(w.e.address, t))
    w.token.mint(dep, PRICE - 1)
    with boa.reverts("wrong amount"):
        w.e.fundFrom(t, PRICE - 1)
    with boa.reverts():
        w.e.fundFrom(t, PRICE)
    w.token.mint(dep, 1)
    w.e.fundFrom(t, PRICE)
    with boa.reverts("order exists"):
        w.e.fundFrom(t, PRICE)


def test_fund_from_checks_the_terms_as_fund_does(w):
    t = terms(w, amount=0)
    with boa.reverts("zero amount"):
        w.e.fundFrom(t, 0)


# deliver -----------------------------------------------------------------

def test_deliver_reveals_the_key_and_starts_the_window(w):
    t, oid = funded(w)
    with boa.env.prank(w.payee):
        w.e.deliver(t, w.pkg.key)
    logs = w.e.get_logs()
    assert len(logs) == 1 and type(logs[0]).__name__ == "Delivered"
    assert (logs[0].orderId, logs[0].key) == (oid, w.pkg.key)
    assert keccak(b"Delivered(bytes32,bytes32)").hex() == \
        "872024bb4356ecd19dc9cbc3cf9c28c766da9ea9e1276f6e463216e81acd3c92"
    assert tuple(w.e.orderOf(oid)) == (2, PRICE, 0, ek.now(), ek.now())
    assert w.e.keyOf(oid) == w.pkg.key


def test_deliver_refusals(w):
    t, oid = funded(w)
    with boa.reverts("not payee"):
        w.e.deliver(t, w.pkg.key)
    with boa.env.prank(w.payee), boa.reverts("wrong key"):
        w.e.deliver(t, keccak(b"other"))
    other = terms(w, salt=b"\x09" * 32)
    with boa.env.prank(w.payee), boa.reverts("wrong state"):
        w.e.deliver(other, w.pkg.key)
    boa.env.time_travel(seconds=2 * ek.DAY + 1)
    with boa.env.prank(w.payee), boa.reverts("too late"):
        w.e.deliver(t, w.pkg.key)


def test_deliver_at_the_deadline_is_in_time_and_once(w):
    t, _ = funded(w)
    boa.env.time_travel(seconds=2 * ek.DAY)
    with boa.env.prank(w.payee):
        w.e.deliver(t, w.pkg.key)
        with boa.reverts("wrong state"):
            w.e.deliver(t, w.pkg.key)


# dispute -----------------------------------------------------------------

def bad_world(w, index=1):
    """A seller whose cipher chunk `index` is not the listed plain chunk."""
    pkg = w.pkg
    forged = bytearray(pkg.plain[index])
    forged[0] ^= 0xFF
    pkg.cipher[index] = ek.xor_chunk(pkg.key, index, bytes(forged))
    pkg.cipher_leaves = [ek.leaf(1, i, keccak(c)) for i, c in enumerate(pkg.cipher)]
    pkg.cipher_root = ek.root(pkg.cipher_leaves)
    return pkg


def test_a_bad_chunk_is_disputed_inside_the_window(w):
    bad_world(w)
    t, oid = delivered(w)
    boa.env.time_travel(seconds=ek.DISPUTE_WINDOW)
    w.e.dispute(t, *w.pkg.dispute(1))
    assert w.e.orderOf(oid)[0] == 3 and w.e.held() == PRICE
    with boa.reverts("wrong state"):
        w.e.dispute(t, *w.pkg.dispute(1))


def test_a_good_chunk_cannot_be_disputed(w):
    t, _ = delivered(w)
    for i in range(3):
        with boa.reverts("chunk is good"):
            w.e.dispute(t, *w.pkg.dispute(i))


def test_dispute_refusals(w):
    bad_world(w)
    t, oid = funded(w)
    args = w.pkg.dispute(1)
    with boa.reverts("wrong state"):
        w.e.dispute(t, *args)
    with boa.env.prank(w.payee):
        w.e.deliver(t, w.pkg.key)
    i, c, h, cp, lp = args
    with boa.reverts("not a chunk"):
        w.e.dispute(t, i, c[:-1], h, cp, lp)
    with boa.reverts("no such chunk"):
        w.e.dispute(t, 3, c, h, cp, lp)
    with boa.reverts("not the cipher"):
        w.e.dispute(t, i, c, h, cp[:-1], lp)
    with boa.reverts("not the listing"):
        w.e.dispute(t, i, c, keccak(b"x"), cp, lp)
    boa.env.time_travel(seconds=ek.DISPUTE_WINDOW + 1)
    with boa.reverts("too late"):
        w.e.dispute(t, *args)


def test_a_one_chunk_package_and_the_last_padded_chunk(token, team):
    e, _ = ek.deploy(token, team)
    for content, i in ((b"x" * 10, 0), (b"y" * 5000, 4)):
        pkg = ek.Package(content, keccak(content))
        bad = bytearray(pkg.plain[i])
        bad[-1] ^= 1
        pkg.cipher[i] = ek.xor_chunk(pkg.key, i, bytes(bad))
        pkg.cipher_leaves = [ek.leaf(1, j, keccak(c)) for j, c in enumerate(pkg.cipher)]
        pkg.cipher_root = ek.root(pkg.cipher_leaves)
        payee, buyer = boa.env.generate_address("p"), boa.env.generate_address("b")
        t = ek.terms(pkg, payee, token.address, PRICE, ek.now() + ek.DAY, buyer)
        token.mint(buyer, PRICE)
        with boa.env.prank(buyer):
            token.approve(e.address, PRICE)
            oid = e.fund(t)
        with boa.env.prank(payee):
            e.deliver(t, pkg.key)
        e.dispute(t, *pkg.dispute(i))
        assert e.orderOf(oid)[0] == 3


# release -------------------------------------------------------------------

def test_release_pays_the_payee_less_the_fee_split(w):
    t, oid = delivered(w)
    with boa.reverts("too early"):
        w.e.release(t)
    boa.env.time_travel(seconds=ek.DISPUTE_WINDOW + 1)
    w.e.release(t)
    fee = PRICE // 10
    team, creators = fee * 3 // 10, fee // 5
    assert w.e.orderOf(oid)[0] == 4 and w.e.held() == 0
    assert w.e.credit(w.payee) == PRICE - fee and w.e.credit(w.team) == team
    assert w.e.pooled() == fee - team and balance_sheet(w)
    assert w.e.weight_of(0, 1, w.payee) == fee and w.e.weight_of(0, 2, w.payee) == fee
    with boa.reverts("wrong state"):
        w.e.release(t)


def test_release_needs_a_delivery(w):
    t, _ = funded(w)
    boa.env.time_travel(seconds=10 * ek.DAY)
    with boa.reverts("wrong state"):
        w.e.release(t)


def test_the_payee_claims_both_pools_after_the_epoch(w):
    t, _ = delivered(w)
    boa.env.time_travel(seconds=ek.DISPUTE_WINDOW + 1)
    w.e.release(t)
    with boa.env.prank(w.payee), boa.reverts("epoch not over"):
        w.e.claim_pool(1, 0, w.payee)
    boa.env.time_travel(seconds=EPOCH)
    with boa.env.prank(w.payee):
        w.e.claim_pool(1, 0, w.payee)
        w.e.claim_pool(2, 0, w.payee)
    fee = PRICE // 10
    assert w.token.balanceOf(w.payee) == fee - fee * 3 // 10
    assert w.e.pooled() == 0 and balance_sheet(w)


# refund --------------------------------------------------------------------

def test_a_disputed_order_refunds_the_whole_amount(w):
    bad_world(w)
    t, oid = delivered(w)
    w.e.dispute(t, *w.pkg.dispute(1))
    w.e.refund(t, w.refund_to, SALT)
    assert w.e.orderOf(oid)[0] == 5 and w.e.credit(w.refund_to) == PRICE
    assert w.e.held() == 0 and w.e.pooled() == 0 and w.e.credit(w.team) == 0
    with boa.reverts("nothing to refund"):
        w.e.refund(t, w.refund_to, SALT)


def test_an_undelivered_order_refunds_after_its_deadline(w):
    t, oid = funded(w)
    boa.env.time_travel(seconds=2 * ek.DAY)
    with boa.reverts("too early"):
        w.e.refund(t, w.refund_to, SALT)
    boa.env.time_travel(seconds=1)
    w.e.refund(t, w.refund_to, SALT)
    assert w.e.orderOf(oid)[0] == 5 and w.e.credit(w.refund_to) == PRICE and balance_sheet(w)
    with boa.env.prank(w.payee), boa.reverts("wrong state"):
        w.e.deliver(t, w.pkg.key)


def test_refund_refusals(w):
    t, _ = delivered(w)
    with boa.reverts("zero address"):
        w.e.refund(t, "0x" + "00" * 20, SALT)
    with boa.reverts("not refundTo"):
        w.e.refund(t, w.buyer, SALT)
    with boa.reverts("not refundTo"):
        w.e.refund(t, w.refund_to, b"\x06" * 32)
    with boa.reverts("wrong state"):
        w.e.refund(t, w.refund_to, SALT)
    boa.env.time_travel(seconds=ek.DISPUTE_WINDOW + 1)
    w.e.release(t)
    with boa.reverts("nothing to refund"):
        w.e.refund(t, w.refund_to, SALT)


def test_refund_sweeps_the_deposit_address_after_release(w):
    t = terms(w)
    oid = ek.order_id(w.e.address, t)
    dep = w.e.depositAddress(oid)
    w.token.mint(dep, PRICE + 9)
    w.e.fundFrom(t, PRICE)
    with boa.env.prank(w.payee):
        w.e.deliver(t, w.pkg.key)
    boa.env.time_travel(seconds=ek.DISPUTE_WINDOW + 1)
    w.e.release(t)
    w.e.refund(t, w.refund_to, SALT)
    assert w.e.credit(w.refund_to) == 9 and w.token.balanceOf(dep) == 0 and balance_sheet(w)
    w.token.mint(dep, 4)                      # sent again, after the clone exists
    w.e.refund(t, w.refund_to, SALT)
    assert w.e.credit(w.refund_to) == 13 and w.e.orderOf(oid)[0] == 4


def test_refund_sweeps_an_order_never_funded_after_its_deadline(w):
    t = terms(w)
    oid = ek.order_id(w.e.address, t)
    dep = w.e.depositAddress(oid)
    w.token.mint(dep, PRICE - 1)
    with boa.reverts("too early"):
        w.e.refund(t, w.refund_to, SALT)
    boa.env.time_travel(seconds=2 * ek.DAY + 1)
    with boa.reverts("bad deadline"):
        w.e.fundFrom(t, PRICE)
    w.e.refund(t, w.refund_to, SALT)
    assert w.e.credit(w.refund_to) == PRICE - 1 and w.e.orderOf(oid)[0] == 0
    with boa.reverts("nothing to refund"):
        w.e.refund(t, w.refund_to, SALT)


def test_a_refund_pays_the_amount_and_the_sweep_together(w):
    t = terms(w)
    dep = w.e.depositAddress(ek.order_id(w.e.address, t))
    w.token.mint(dep, PRICE + 3)
    w.e.fundFrom(t, PRICE)
    boa.env.time_travel(seconds=2 * ek.DAY + 1)
    w.e.refund(t, w.refund_to, SALT)
    assert w.e.credit(w.refund_to) == PRICE + 3 and balance_sheet(w)


# withdrawCredit ------------------------------------------------------------

def test_withdraw_credit(w):
    t, _ = funded(w)
    boa.env.time_travel(seconds=2 * ek.DAY + 1)
    w.e.refund(t, w.refund_to, SALT)
    dst = boa.env.generate_address("dst")
    with boa.env.prank(w.refund_to):
        with boa.reverts("zero address"):
            w.e.withdrawCredit("0x" + "00" * 20)
        w.e.withdrawCredit(dst)
        with boa.reverts("nothing to withdraw"):
            w.e.withdrawCredit(dst)
    assert w.token.balanceOf(dst) == PRICE and w.e.total_credit() == 0 and balance_sheet(w)


def test_the_abi_has_no_setter_owner_or_pause(w):
    import json
    abi = json.loads(subprocess.run(["vyper", "-p", SRC, "-f", "abi",
                                     os.path.join(SRC, "NoxChunkEscrow.vy")],
                                    capture_output=True, text=True, check=True).stdout)
    names = {f["name"] for f in abi if f["type"] == "function"}
    assert not {n for n in names if re.search(r"(?i)owner|admin|pause|^set|upgrade", n)}
    changing = {f["name"] for f in abi if f["type"] == "function"
                and f["stateMutability"] == "nonpayable"}
    assert changing == {"fund", "fundFrom", "deliver", "dispute", "release", "refund",
                        "withdrawCredit", "claim_pool", "roll_pool"}


def test_terms_encode_as_the_os_tuple(w):
    t = terms(w)
    assert len(encode([ek.TERMS], [t])) == 14 * 32


def _bad_one_chunk_order(token, team, depth, content=b"z" * 10, i=0):
    """A delivered order of a package whose chunk i is bad, with both roots
    folded from `depth` sibling hashes, so its proofs are `depth` long."""
    e, _ = ek.deploy(token, team)
    pkg = ek.Package(content, keccak(content + bytes([depth])))
    bad = bytearray(pkg.plain[i])
    bad[-1] ^= 1
    pkg.cipher[i] = ek.xor_chunk(pkg.key, i, bytes(bad))
    sibs = [keccak(b"sibling" + bytes([k])) for k in range(depth)]
    cipher_leaf = ek.leaf(1, i, keccak(pkg.cipher[i]))
    plain_leaf = ek.leaf(0, i, pkg.hashes[i])
    for s in sibs:
        cipher_leaf, plain_leaf = ek.pair(cipher_leaf, s), ek.pair(plain_leaf, s)
    pkg.cipher_root, pkg.chunk_root = cipher_leaf, plain_leaf
    payee, buyer = boa.env.generate_address("p"), boa.env.generate_address("b")
    t = ek.terms(pkg, payee, token.address, PRICE, ek.now() + ek.DAY, buyer)
    token.mint(buyer, PRICE)
    with boa.env.prank(buyer):
        token.approve(e.address, PRICE)
        oid = e.fund(t)
    with boa.env.prank(payee):
        e.deliver(t, pkg.key)
    return e, t, oid, (i, pkg.cipher[i], pkg.hashes[i], sibs, sibs)


def test_a_proof_of_forty_levels_is_taken_and_of_forty_one_refused(token, team):
    e, t, oid, args = _bad_one_chunk_order(token, team, 40)
    e.dispute(t, *args)
    assert e.orderOf(oid)[0] == 3
    e, t, oid, args = _bad_one_chunk_order(token, team, 41)
    with boa.reverts():
        e.dispute(t, *args)
    assert e.orderOf(oid)[0] != 3


def test_the_chunk_index_ends_at_a_whole_chunk(token, team):
    # 2048 bytes are chunks 0 and 1 exactly: index 2 is past the end.
    e, t, _, args = _bad_one_chunk_order(token, team, 0, content=b"q" * 2048, i=1)
    i, c, h, cp, lp = args
    with boa.reverts("no such chunk"):
        e.dispute(t, 2, c, h, cp, lp)
    e.dispute(t, *args)

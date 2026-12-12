# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""What NOX unlocks, each path end to end on the four contracts as
deployed (bond, settlement, jury, registry), on the local test EVM; a
mainnet fork run needs an RPC this environment does not have. Each path
ends in tokens withdrawn:
- a bonded machine earns its share of the slash of another;
- a paid install settles with the fee split, and the seller is paid;
- an escrowed purchase pays the seller on the confirmation of the buyer;
- a bounty with a sealed test vault, claimed by two machines and judged
  by the real jury, pays its winner;
- jurors withdraw what the jury paid them.
Release attestation, the fifth path, is tests/test_nox_deploy.py."""

import boa
from eth_abi import encode
from eth_hash.auto import keccak

from bond_kit import MIN_BOND
from jury_kit import mine_with_hashes
from market import LISTING_T
from test_nox_deploy import JN, deploy, op
from mix_kit import draw as mix_draw

ZERO = b"\x00" * 32
DAY = 86400
TAG_LISTING = keccak(b"NONOS.nox.listing.v1")
TAG_BOUNTY = keccak(b"NONOS.nox.bounty.v1")
TAG_VAULT = keccak(b"NONOS.nox.vault.v1")


def world():
    # 25 machines, the jury minimum new jury work needs (review J2); their
    # warmed weight counts from the next epoch.
    k = deploy(JN)
    mids = [k.register(i, 10 * MIN_BOND, anchor=ZERO) for i in range(JN)]
    boa.env.time_travel(seconds=7 * DAY)
    for m in mids:
        k.b.warm(m)
    mine_with_hashes(7200)
    return k, mids


def pay(k, who, spender, amount):
    k.token.mint(who, amount)
    with boa.env.prank(who):
        k.token.approve(spender, amount)


def withdrawn(k, contract, who, fn="withdrawCredit"):
    before = k.token.balanceOf(who)
    with boa.env.prank(who):
        getattr(contract, fn)(who)
    return k.token.balanceOf(who) - before


def listed(k, i, model, price, payout, salt=b"\x01" * 32):
    listing = (1, model, ZERO, price, payout, keccak(b"content%d" % i), ZERO, MIN_BOND // 10, salt)
    lid = keccak(encode(["bytes32", "uint256", "address", "bytes32", "bytes32", "bytes32"],
                        [TAG_LISTING, boa.env.evm.patch.chain_id, k.s.address, k.mid(i),
                         listing[5], listing[8]]))
    st, sig = k.statement(i, kind=1, subject=lid, body=keccak(encode(LISTING_T, list(listing))))
    with boa.env.prank(op(k, i)):
        k.s.list(listing, st, sig)
    return lid


PAID, ESCROWED = 1, 3


def test_a_bonded_machine_earns_its_share_of_a_slash():
    k, mids = world()
    a, sa = k.statement(0, body=b"\x01" * 32)
    b, sb = k.statement(0, body=b"\x02" * 32)
    prover = boa.env.generate_address("prover")
    with boa.env.prank(prover):
        k.b.proveEquivocation(a, sa, b, sb)
    assert withdrawn(k, k.b, prover) == 5 * MIN_BOND
    k.b.claimRewards(mids[1])
    got = withdrawn(k, k.b, op(k, 1))
    assert 0 < got <= 5 * MIN_BOND // (JN - 1)


def test_a_paid_install_and_an_escrowed_purchase_pay_the_seller():
    k, mids = world()
    seller = boa.env.generate_address("seller")
    buyer = boa.env.generate_address("buyer")
    price = 7 * 10**18 + 3
    lid = listed(k, 2, PAID, price, seller)
    pay(k, buyer, k.s.address, 2 * price)
    with boa.env.prank(buyer):
        k.s.buy(lid, price)
    fee = price // 10
    assert withdrawn(k, k.s, seller, "withdraw_credit") == price - fee
    eid = listed(k, 3, ESCROWED, price, seller, salt=b"\x02" * 32)
    with boa.env.prank(buyer):
        oid = k.s.buyEscrowed(eid, price)
    assert k.s.credit(seller) == 0
    with boa.env.prank(buyer):
        k.s.confirm(oid)
    assert withdrawn(k, k.s, seller, "withdraw_credit") == price - fee
    assert k.token.balanceOf(k.s.address) >= k.s.held() + k.s.total_credit()


def test_a_bounty_is_judged_by_the_jury_and_paid_and_jurors_are_paid():
    k, mids = world()
    poster = boa.env.generate_address("poster")
    reward = 10**20 + 7
    vh, vk = keccak(b"hidden tests"), keccak(b"vault key")
    bid = keccak(encode(["bytes32", "uint256", "address", "address", "uint256"],
                        [TAG_BOUNTY, boa.env.evm.patch.chain_id, k.s.address, poster, 0]))
    pay(k, poster, k.s.address, reward + k.s.juryFee())
    now = boa.env.evm.patch.timestamp
    with boa.env.prank(poster):
        k.s.post(keccak(encode(["bytes32"] * 4, [TAG_VAULT, bid, vh, vk])), reward,
                 now + DAY, now + 3 * DAY)
    for i in (0, 1):
        st, sig = k.statement(i, kind=4, subject=bid, body=keccak(op(k, i).encode()))
        k.s.claimBounty(bid, st, sig)
    boa.env.time_travel(seconds=DAY)
    with boa.env.prank(poster):
        k.s.openVault(bid, vh, vk)
    jid = keccak(encode(["bytes32", "uint256", "address", "uint8", "bytes32", "uint8"],
                        [keccak(b"NONOS.nox.jury.v1"), boa.env.evm.patch.chain_id,
                         k.jury.address, 1, bid, 0]))
    mine_with_hashes(6)
    mix_draw(k.jury, jid)
    jurors = list(k.jury.panelOf(jid)[10])
    assert not set(jurors) & {mids[0], mids[1]}
    who = {m: op(k, mids.index(m)) for m in jurors}
    salt = b"\x07" * 32
    for m in jurors:  # every juror finds the first claimant passes
        with boa.env.prank(who[m]):
            k.jury.commitVote(jid, m, keccak(encode(["bytes32", "bytes32", "uint256", "bytes32"],
                                                    [jid, m, 1, salt])))
    boa.env.time_travel(seconds=2 * DAY)
    for m in jurors:
        with boa.env.prank(who[m]):
            k.jury.revealVote(jid, m, 1, salt)
    k.jury.resolve(jid)
    boa.env.time_travel(seconds=2 * DAY)
    k.jury.finalize(jid)
    assert withdrawn(k, k.s, op(k, 0), "withdraw_credit") == reward - reward // 10
    paid = [withdrawn(k, k.s, who[m], "withdraw_credit") for m in jurors]
    assert sum(paid) > 0 and all(p > 0 for p in paid)

"""A machine counts once against the jury count of an epoch (review B-1).

The jury count of an epoch is the machines with draw weight as the epoch
began less the losses of weight the bond records in it. A machine can lose
its weight and take it back for gas alone: its operator lists with a stake
that leaves less than a seat lock free, then delists. The bond records the
first loss of a machine in an epoch and no later one (bond_state.downAt),
so cycles of one machine lower drawCount() by one, never by one a cycle.
Before that rule each cycle counted as one more machine gone, and one
operator could close juryReady() and turn every draw of the epoch SHORT.

Each test here runs the cycles that emptied the count and holds what the
count, the minimum and the draws do now."""

import boa
import pytest
from eth_abi import encode
from eth_utils import keccak

from bond_kit import MIN_BOND, drawn
from conftest import fund
from count_cycle_kit import listing, toggle, vote, world
from jury_kit import mine_with_hashes
from market import JURY_FEE, TAG_LISTING
from test_jury_epoch import into_fresh_epoch
from test_nox_deploy import FEE, STAKE, op
from mix_kit import draw as mix_draw

N = 30
DRAWN, FAILED = 2, 4
CYCLER = 0  # the machine whose operator runs the cycles


@pytest.fixture(scope="module")
def w():
    with boa.env.anchor():
        yield world(N)


def order_jury(k, oid):
    return keccak(encode(["bytes32", "uint256", "address", "uint8", "bytes32", "uint8"],
                         [keccak(b"NONOS.nox.jury.v1"), boa.env.evm.patch.chain_id,
                          k.jury.address, 2, oid, 0]))


def weighted(k, mids):
    return sum(1 for m in mids if drawn(k.b, m) != 0)


def test_cycles_of_one_machine_lower_the_count_by_one(w):
    k, mids = w
    with boa.env.anchor():
        assert k.jury.drawCount() == N and k.jury.juryReady()
        toggle(k, CYCLER, mids[CYCLER], 1)
        assert k.jury.drawCount() == N - 1
        toggle(k, CYCLER, mids[CYCLER], 2 * N, tag=b"u")
        assert k.jury.drawCount() == N - 1, "one machine is one loss however often it cycles"
        assert k.jury.juryReady() and k.b.juryReady()
        assert weighted(k, mids) == N and drawn(k.b, mids[CYCLER]) == MIN_BOND
        # The next epoch starts from the machines with weight and holds the same rule.
        into_fresh_epoch()
        assert k.jury.drawCount() == N
        toggle(k, CYCLER, mids[CYCLER], N, tag=b"v")
        assert k.jury.drawCount() == N - 1 and k.jury.juryReady()


def test_the_count_never_exceeds_the_machines_with_weight(w):
    """With the weight gone (listed) the count is exact; with it back the
    count stays one under the machines with weight until the next epoch."""
    k, mids = w
    with boa.env.anchor():
        seat = k.b.seatLock()
        for j, i in enumerate((1, 2, 3)):
            mid = mids[i]
            l, lid, st, sig = listing(k, i, mid, k.b.freeBond(mid) - seat + 1, keccak(b"c%d" % j))
            with boa.env.prank(op(k, i)):
                k.s.list(l, st, sig)
            assert drawn(k.b, mid) == 0
            assert k.jury.drawCount() == weighted(k, mids) == N - 1 - j
        with boa.env.prank(op(k, 1)):
            k.s.delist(keccak(encode(["bytes32", "uint256", "address", "bytes32", "bytes32", "bytes32"],
                                     [TAG_LISTING, boa.env.evm.patch.chain_id, k.s.address, mids[1],
                                      keccak(b"content"), keccak(b"c0")])))
        assert weighted(k, mids) == N - 2 and k.jury.drawCount() == N - 3
        toggle(k, 1, mids[1], 3, tag=b"w")
        assert weighted(k, mids) == N - 2 and k.jury.drawCount() == N - 3


def test_k_machines_lower_the_count_by_k_and_no_more(w):
    k, mids = w
    with boa.env.anchor():
        for i in range(5):
            toggle(k, i, mids[i], 4, tag=b"k%d" % i)
        assert k.jury.drawCount() == N - 5
        assert k.jury.juryReady(), "five of thirty cycling leave the minimum of 25"
        toggle(k, 5, mids[5], 1, tag=b"k5")
        assert k.jury.drawCount() == N - 6 and not k.jury.juryReady()


def test_a_contested_order_is_judged_whatever_the_buyer_cycles(w):
    """The buyer of an escrowed order operates one machine and runs the
    cycles inside the delivery window, then contests. The panel is drawn."""
    k, mids = w
    price = 50 * 10**18
    seller, seller_i = mids[5], 5
    buyer = op(k, CYCLER)
    with boa.env.anchor():
        l, lid, st, sig = listing(k, seller_i, seller, k.b.seatLock(), b"\x09" * 32, model=3, price=price)
        k.s.list(l, st, sig)
        fund(k.token, k.s, buyer, price + JURY_FEE)
        with boa.env.prank(buyer):
            oid = k.s.buyEscrowed(lid, price)
            toggle(k, CYCLER, mids[CYCLER], N - 11)
            assert k.jury.drawCount() == N - 1
            k.s.contest(oid)
        jid = order_jury(k, oid)
        mine_with_hashes(6)
        mix_draw(k.jury, jid)
        p = k.jury.panelOf(jid)
        assert p[2] == DRAWN and len(set(p[10])) == 5
        assert k.s.credit(buyer) == 0, "nothing is refunded before a verdict"


def false_release(k, mids, attesters):
    r = k.release_of(b"\x66" * 32)
    with boa.env.prank(op(k, attesters[0])):
        a = k.reg.publish(b"\x67" * 32, b"\x68" * 32, r)
    for i in attesters:
        with boa.env.prank(op(k, i)):
            k.reg.attest(a, mids[i], r)
    return a, r


def challenge(k, a, r, who="cc-challenger"):
    challenger = boa.env.generate_address(who)
    k.token.mint(challenger, FEE + STAKE)
    with boa.env.prank(challenger):
        k.token.approve(k.reg.address, FEE + STAKE)
        return challenger, k.reg.challenge(a, r)


def test_a_release_challenge_seats_after_the_cycles(w):
    """Three machines of one party attest a digest and a fourth cycles. A
    challenge is taken in the same epoch and in the next, and its panel
    is drawn."""
    k, mids = w
    cycler = 3
    with boa.env.anchor():
        a, r = false_release(k, mids, [0, 1, 2])
        toggle(k, cycler, mids[cycler], N - 13)
        challenger, jid = challenge(k, a, r)
        mine_with_hashes(6)
        mix_draw(k.jury, jid)
        assert k.jury.panelOf(jid)[2] == DRAWN
    with boa.env.anchor():
        a, r = false_release(k, mids, [0, 1, 2])
        into_fresh_epoch(at=1)
        toggle(k, cycler, mids[cycler], N - 24, tag=b"d")
        assert k.jury.drawCount() == N - 1
        challenger, jid = challenge(k, a, r, who="cc-challenger-2")
        mine_with_hashes(6)
        mix_draw(k.jury, jid)
        assert k.jury.panelOf(jid)[2] == DRAWN


def test_an_appeal_seats_after_the_cycles(w):
    k, mids = w
    cycler = 3
    with boa.env.anchor():
        a, r = false_release(k, mids, [0, 1, 2])
        challenger, jid = challenge(k, a, r)
        mine_with_hashes(6)
        mix_draw(k.jury, jid)
        assert k.jury.panelOf(jid)[2] == DRAWN
        vote(k, mids, jid, [1] * 5)
        k.jury.resolve(jid)
        deposit = 5 * k.b.seatLock()
        k.token.mint(challenger, deposit)
        with boa.env.prank(challenger):
            k.token.approve(k.jury.address, deposit)
            aid = k.jury.appeal(jid)
        toggle(k, cycler, mids[cycler], N - 18, tag=b"a")
        mine_with_hashes(6)
        mix_draw(k.jury, aid)
        assert k.jury.panelOf(aid)[2] == DRAWN, "the appeal panel is seated"

"""Helpers of test_jury_count_cycles.py: the real bond, settlement, jury and
registry (test_nox_deploy.deploy), a listing made and removed by the
operator of one machine, and votes by the real operators."""

import boa
from eth_abi import encode
from eth_utils import keccak

from bond_kit import MIN_BOND
from jury_kit import commit
from market import LISTING_T, TAG_LISTING
from test_jury_epoch import DAY, ZERO, into_fresh_epoch
from test_nox_deploy import deploy, op

PAYOUT = boa.env.generate_address("cc-payout")


def world(n, bonds=None, owners=None):
    """n machines on the genesis release, warmed, at the start of an epoch."""
    k = deploy(n + 1)
    bonds = bonds or [MIN_BOND] * n
    mids = [k.register(i, bonds[i], who=(owners or {}).get(i), anchor=ZERO) for i in range(n)]
    boa.env.time_travel(seconds=7 * DAY)
    for m in mids:
        k.b.warm(m)
    into_fresh_epoch()
    return k, mids


def listing(k, i, mid, stake, salt, model=1, price=10**18):
    """A listing of machine i signed by its operator, and its id."""
    l = (1, model, ZERO, price, PAYOUT, keccak(b"content"), ZERO, stake, salt)
    lid = keccak(encode(["bytes32", "uint256", "address", "bytes32", "bytes32", "bytes32"],
                        [TAG_LISTING, boa.env.evm.patch.chain_id, k.s.address, mid, l[5], l[8]]))
    st, sig = k.statement(i, kind=1, subject=lid, body=keccak(encode(LISTING_T, list(l))),
                          release=k.release, attestation=0)
    return l, lid, st, sig


def toggle(k, i, mid, times, tag=b"t"):
    """The operator of machine i lists with a stake that leaves less than a
    seat lock free, then delists: its draw weight goes to zero and comes
    back, `times` times. Nothing is paid but gas."""
    seat = k.b.seatLock()
    for j in range(times):
        stake = k.b.freeBond(mid) - seat + 1
        l, lid, st, sig = listing(k, i, mid, stake, keccak(tag + b"%d" % j))
        with boa.env.prank(op(k, i)):
            k.s.list(l, st, sig)
            k.s.delist(lid)


def vote(k, mids, jid, votes, reveal=None):
    """Each juror commits votes[seat]; those in `reveal` (default all) reveal."""
    jurors = list(k.jury.panelOf(jid)[10])
    salts = [keccak(b"ccsalt%d" % i) for i in range(5)]
    for s, m in enumerate(jurors):
        with boa.env.prank(op(k, mids.index(m))):
            k.jury.commitVote(jid, m, commit(jid, m, votes[s], salts[s]))
    boa.env.time_travel(seconds=2 * DAY)
    for s, m in enumerate(jurors):
        if reveal is None or s in reveal:
            with boa.env.prank(op(k, mids.index(m))):
                k.jury.revealVote(jid, m, votes[s], salts[s])
    return jurors

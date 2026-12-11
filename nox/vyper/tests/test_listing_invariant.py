# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxListingRegistry under random sequences of publish, update, withdraw and
machines turning inactive and active again, by four machines with their
operators and a stranger, over two listings of three releases each. Every
call is also applied to a Python model; a call succeeds exactly when the
model says it may, and after every step:

- each row reads back as the model holds it (hash, machine, block of the
  latest publish, withdrawn);
- a row is bound to the machine that first published it, for good;
- a withdrawn row never changes again;
- the rows the reader of settle_proto (registry_current.rs current()) builds
  from every log so far are exactly the rows of the model not withdrawn, each
  with its latest hash and URI;
- the registry holds no ether.
NOX_DEEP raises the number of sequences (conftest.runs)."""

import os

import boa
from eth_utils import keccak
from hypothesis import event, settings, strategies as st
from hypothesis.stateful import RuleBasedStateMachine, invariant, rule

from conftest import SRC, load, runs
from test_listing_registry import listing_id, raw_logs, read_published, release_id

KEYS = [b"\x01" * 32, b"\x02" * 32]
APP = "org.nonos.app"
LIDS = [listing_id(k, APP) for k in KEYS]
VERSIONS = ["1.0", "1.1", "2.0"]
WITHDRAWN_TOPIC = keccak(b"Withdrawn(bytes32,bytes32)")
M = 4
# Most calls are the honest one; the rest each break one rule.
FAULTS = st.sampled_from(["none"] * 6 + ["zero hash", "empty uri", "stranger", "other operator",
                                        "unknown"])


class Registry(RuleBasedStateMachine):
    def __init__(self):
        super().__init__()
        self.bond = load("bond.vy", boa.env.generate_address("inv-settlement"), 10**17)
        self.mids = [keccak(b"inv-machine%d" % i) for i in range(M)]
        self.ops = [boa.env.generate_address(f"inv-op{i}") for i in range(M)]
        for mid, op in zip(self.mids, self.ops):
            self.bond.enrol(mid, op, b"\x01" * 32, 10**18)
        self.stranger = boa.env.generate_address("inv-stranger")
        self.r = boa.load(os.path.join(SRC, "NoxListingRegistry.vy"), self.bond.address)
        self.active = [True] * M
        # (lid, rid) -> [hash, machine, block of the latest publish, withdrawn, uri]
        self.rows = {}
        self.bound = {}       # (lid, rid) -> the machine of its first publish
        self.pairs = []       # ((key, version), machine) of each row, in publish order
        self.closed = {}      # (lid, rid) -> releaseOf when it was withdrawn
        self.published, self.withdrawn = [], []   # what a log reader saw
        self.n = 0

    def _who(self, caller):
        return self.stranger if caller == M else self.ops[caller]

    @rule(machine=st.integers(0, M - 1), key=st.integers(0, 1), version=st.integers(0, 2),
          again=st.booleans(), fault=FAULTS)
    def publish(self, machine, key, version, again, fault):
        """Machine `machine` operator publishes, or, with `again`, the
        machine of a published row publishes it again; under a fault, a zero
        hash, an empty URI, a stranger or the operator of another machine."""
        if again and self.rows:
            (key, version), mid = self.pairs[version % len(self.pairs)]
            machine = self.mids.index(mid)
        caller = {"stranger": M, "other operator": (machine + 1) % M}.get(fault, machine)
        zero_hash, empty_uri = fault == "zero hash", fault == "empty uri"
        lid = LIDS[key]
        rid = release_id(lid, VERSIONS[version])
        self.n += 1
        h = b"\x00" * 32 if zero_hash else keccak(b"hash%d" % self.n)
        uri = "" if empty_uri else f"https://example.org/{self.n}"
        row = self.rows.get((lid, rid))
        ok = (not zero_hash and not empty_uri and caller == machine and self.active[machine]
              and (row is None or (not row[3] and row[1] == self.mids[machine])))
        boa.env.time_travel(blocks=1)
        try:
            with boa.env.prank(self._who(caller)):
                got = self.r.publish(KEYS[key], keccak(APP.encode()), rid, h, self.mids[machine], uri)
            [(topics, data)] = raw_logs(self.r)
        except boa.BoaError:
            assert not ok
            event("publish refused")
            return
        assert ok and got == lid
        event("update" if row else "publish")
        if (lid, rid) not in self.bound:
            self.bound[(lid, rid)] = self.mids[machine]
            self.pairs.append(((key, version), self.mids[machine]))
        self.rows[(lid, rid)] = [h, self.mids[machine], boa.env.evm.patch.block_number, False, uri]
        l_, r_, h_, b_, u_ = read_published(topics, data)
        self.published.append((l_, r_, h_, b_, boa.env.evm.patch.block_number, u_))

    @rule(pick=st.integers(0, 5), fault=FAULTS)
    def withdraw(self, pick, fault):
        """The operator of the machine of the row withdraws a published row, or,
        under a fault, a stranger, another machine operator, or machine
        0 operator a release never published."""
        rows = sorted(self.rows)
        if rows and fault != "unknown":
            lid, rid = rows[pick % len(rows)]
        else:
            lid = LIDS[pick % 2]
            rid = release_id(lid, "9.9")
        row = self.rows.get((lid, rid))
        own = self.mids.index(row[1]) if row else 0
        caller = {"stranger": M, "other operator": (own + 1) % M}.get(fault, own)
        ok = (row is not None and not row[3] and caller < M
              and row[1] == self.mids[caller] and self.active[caller])
        try:
            with boa.env.prank(self._who(caller)):
                self.r.withdraw(lid, rid)
            [(topics, data)] = raw_logs(self.r)
        except boa.BoaError:
            assert not ok
            event("withdraw refused")
            return
        assert ok and topics == [WITHDRAWN_TOPIC, lid, rid] and data == b""
        event("withdraw")
        row[3] = True
        self.withdrawn.append((lid, rid))
        self.closed[(lid, rid)] = tuple(self.r.releaseOf(lid, rid))

    @rule(machine=st.integers(0, M - 1), status=st.sampled_from([1, 1, 2, 3, 4]))
    def set_status(self, machine, status):
        """Active (1), or not: exiting, exited, slashed."""
        self.bond.set_status(self.mids[machine], status)
        self.active[machine] = status == 1

    @invariant()
    def rows_read_back(self):
        for lid in LIDS:
            for v in VERSIONS:
                rid = release_id(lid, v)
                row = self.rows.get((lid, rid))
                want = (b"\x00" * 32, b"\x00" * 32, 0, False) if row is None else tuple(row[:4])
                assert tuple(self.r.releaseOf(lid, rid)) == want

    @invariant()
    def bound_for_good_and_withdrawn_final(self):
        for (lid, rid), mid in self.bound.items():
            assert self.r.releaseOf(lid, rid)[1] == mid
        for (lid, rid), seen in self.closed.items():
            assert tuple(self.r.releaseOf(lid, rid)) == seen

    @invariant()
    def the_reader_shows_the_live_rows(self):
        """registry_current.rs current(), over every log so far."""
        for lid in LIDS:
            gone = {r for l, r in self.withdrawn if l == lid}
            out = {}
            for l, r, h, b, block, uri in self.published:
                if l == lid and r not in gone and (r not in out or block >= out[r][3]):
                    out[r] = (h, b, uri, block)
            want = {rid: (row[0], row[1], row[4].encode(), row[2])
                    for (l, rid), row in self.rows.items() if l == lid and not row[3]}
            assert out == want

    @invariant()
    def no_ether(self):
        assert boa.env.get_balance(self.r.address) == 0


TestRegistry = Registry.TestCase
TestRegistry.settings = settings(max_examples=runs(60), stateful_step_count=40, deadline=None)

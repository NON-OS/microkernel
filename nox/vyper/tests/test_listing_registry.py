# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxListingRegistry, call by call: every external function, its effect and
each of its reverts, against the test bond (tests/harness/bond.vy) and, for
the operator and activity rules, against NoxMachineBond with a machine
registered from a TPM quote. The listing id is derived as marketplace_abi
derives it (ids/derive.rs); the logs are read byte for byte as
settle_proto/src/registry_log.rs reads them; the answer of releaseOf is read as
capsule_wallet_nonos intent/landed.rs reads it."""

import os

import boa
import pytest
from eth_abi import encode
from eth_utils import keccak

from conftest import SRC, load, nox_load

LISTING_TAG = keccak(b"NONOS.nox.listing.v1")
RELEASE_TAG = keccak(b"NONOS.nox.release.v1")
PUBLISHED_TOPIC = keccak(b"Published(bytes32,bytes32,bytes32,bytes32,string)")
WITHDRAWN_TOPIC = keccak(b"Withdrawn(bytes32,bytes32)")
KEY = b"\x7e" * 32
APP = "org.nonos.example"
URI = "https://releases.example.org/app/1.0.0.json"
MACHINE, OTHER = keccak(b"machine-a"), keccak(b"machine-b")
HASH = keccak(b"release document v3 signing bytes")


def listing_id(key, app_id):
    return keccak(encode(["bytes32"] * 3, [LISTING_TAG, key, keccak(app_id.encode())]))


def release_id(lid, version):
    return keccak(encode(["bytes32"] * 3, [RELEASE_TAG, lid, keccak(version.encode())]))


LID = listing_id(KEY, APP)
RID = release_id(LID, "1.0.0")


@pytest.fixture
def w():
    bond = load("bond.vy", boa.env.generate_address("settlement"), 10**17)
    op, op2 = boa.env.generate_address("operator"), boa.env.generate_address("operator2")
    bond.enrol(MACHINE, op, b"\x01" * 32, 10**18)
    bond.enrol(OTHER, op2, b"\x01" * 32, 10**18)
    r = nox_load(os.path.join(SRC, "NoxListingRegistry.vy"), bond.address)
    return type("W", (), dict(r=r, bond=bond, op=op, op2=op2))


def publish(w, who=None, rid=RID, h=HASH, bond_id=MACHINE, uri=URI, key=KEY, app=APP):
    with boa.env.prank(who or w.op):
        return w.r.publish(key, keccak(app.encode()), rid, h, bond_id, uri)


def raw_logs(c):
    """(topics as 32-byte words, data) of each log of the last call."""
    out = []
    for _, topics, data in c._computation.get_log_entries():
        out.append(([t.to_bytes(32, "big") for t in topics], bytes(data)))
    return out


def read_published(topics, data):
    """registry_log.rs Listed::from_log, line for line."""
    t0, lid, rid, bid = topics
    assert t0 == PUBLISHED_TOPIC
    assert int.from_bytes(data[32:64], "big") == 64
    n = int.from_bytes(data[64:96], "big")
    assert 0 < n <= 256 and len(data) == 96 + (n + 31) // 32 * 32
    uri, pad = data[96:96 + n], data[96 + n:]
    assert pad == bytes(len(pad))
    return lid, rid, data[:32], bid, uri


def test_the_constructor_fixes_the_bond_and_refuses_zero(w):
    assert w.r.bond() == w.bond.address
    assert w.r.MAX_URI() == 256
    with boa.reverts("zero bond"):
        nox_load(os.path.join(SRC, "NoxListingRegistry.vy"), "0x" + "00" * 20)


def test_the_listing_id_is_marketplace_abis():
    r = nox_load(os.path.join(SRC, "NoxListingRegistry.vy"), boa.env.generate_address("b"))
    assert r.listingIdOf(KEY, keccak(APP.encode())) == LID
    assert LISTING_TAG.hex() == "fc28c341928084c4d621b5d5ca20ad5fe5f9626b525ba55ca86203e2b12545b4"


def test_publish_records_the_row_and_logs_what_settle_reads(w):
    boa.env.time_travel(blocks=5)
    assert publish(w) == LID
    [(topics, data)] = raw_logs(w.r)
    assert read_published(topics, data) == (LID, RID, HASH, MACHINE, URI.encode())
    h, b, at, gone = w.r.releaseOf(LID, RID)
    assert (h, b, at, gone) == (HASH, MACHINE, boa.env.evm.patch.block_number, False)


def test_release_of_is_the_four_words_the_wallet_reads(w):
    publish(w)
    data = boa.env.raw_call(w.r.address, data=keccak(b"releaseOf(bytes32,bytes32)")[:4]
                            + LID + RID).output
    words = [data[i:i + 32] for i in range(0, len(data), 32)]
    assert len(words) == 4
    assert words[0] == HASH and words[1] == MACHINE
    assert int.from_bytes(words[2], "big") != 0 and words[3] == bytes(32)


def test_an_unknown_release_reads_all_zero(w):
    assert w.r.releaseOf(LID, RID) == (b"\x00" * 32, b"\x00" * 32, 0, False)


@pytest.mark.parametrize("n", [1, 31, 32, 33, 64, 255, 256])
def test_every_uri_length_up_to_max_url_reads_back(w, n):
    uri = "https://" + "a" * (n - 8) if n > 8 else "h" * n
    publish(w, uri=uri)
    [(topics, data)] = raw_logs(w.r)
    assert read_published(topics, data)[4] == uri.encode()


def test_a_uri_past_max_url_is_refused(w):
    with boa.reverts():
        publish(w, uri="h" * 257)


def test_an_empty_uri_is_refused(w):
    with boa.reverts("empty uri"):
        publish(w, uri="")


def test_a_zero_release_hash_is_refused(w):
    with boa.reverts("zero release hash"):
        publish(w, h=b"\x00" * 32)


def test_only_the_machines_operator_publishes(w):
    with boa.reverts("not operator"):
        publish(w, who=w.op2)
    with boa.reverts("not operator"):
        publish(w, bond_id=keccak(b"unknown machine"))


def test_an_inactive_machine_does_not_publish(w):
    w.bond.set_status(MACHINE, 2)
    with boa.reverts("machine not active"):
        publish(w)


def test_a_publish_again_updates_the_row_and_logs_again(w):
    publish(w)
    first = w.r.releaseOf(LID, RID)[2]
    boa.env.time_travel(blocks=3)
    h2, uri2 = keccak(b"second"), "https://mirror.example.org/1.0.0.json"
    publish(w, h=h2, uri=uri2)
    [(topics, data)] = raw_logs(w.r)
    assert read_published(topics, data) == (LID, RID, h2, MACHINE, uri2.encode())
    h, b, at, gone = w.r.releaseOf(LID, RID)
    assert (h, b, gone) == (h2, MACHINE, False) and at == first + 3


def test_a_row_bound_to_one_machine_refuses_another(w):
    publish(w)
    with boa.reverts("other bond"):
        publish(w, who=w.op2, bond_id=OTHER)


def test_another_release_of_the_listing_may_name_another_machine(w):
    publish(w)
    rid2 = release_id(LID, "2.0.0")
    publish(w, who=w.op2, bond_id=OTHER, rid=rid2)
    assert w.r.releaseOf(LID, rid2)[1] == OTHER and w.r.releaseOf(LID, RID)[1] == MACHINE


def test_withdraw_marks_the_row_and_logs_what_settle_reads(w):
    publish(w)
    with boa.env.prank(w.op):
        w.r.withdraw(LID, RID)
    [(topics, data)] = raw_logs(w.r)
    assert topics == [WITHDRAWN_TOPIC, LID, RID] and data == b""
    h, b, at, gone = w.r.releaseOf(LID, RID)
    assert (h, b, gone) == (HASH, MACHINE, True) and at != 0


def test_withdraw_refuses_an_unknown_release(w):
    with boa.env.prank(w.op), boa.reverts("unknown release"):
        w.r.withdraw(LID, RID)


def test_withdraw_refuses_a_second_withdrawal(w):
    publish(w)
    with boa.env.prank(w.op):
        w.r.withdraw(LID, RID)
    with boa.env.prank(w.op), boa.reverts("withdrawn"):
        w.r.withdraw(LID, RID)


def test_only_the_publishing_machines_operator_withdraws(w):
    publish(w)
    for who in (w.op2, boa.env.generate_address("stranger")):
        with boa.env.prank(who), boa.reverts("not operator"):
            w.r.withdraw(LID, RID)


def test_an_inactive_machine_does_not_withdraw(w):
    publish(w)
    w.bond.set_status(MACHINE, 2)
    with boa.env.prank(w.op), boa.reverts("machine not active"):
        w.r.withdraw(LID, RID)
    w.bond.set_status(MACHINE, 1)
    with boa.env.prank(w.op):
        w.r.withdraw(LID, RID)


def test_a_withdrawn_release_is_never_published_again(w):
    """settle_proto registry_current.rs hides a (listing, release) pair once
    any Withdrawn names it, so a later publish would be a row no reader shows."""
    publish(w)
    with boa.env.prank(w.op):
        w.r.withdraw(LID, RID)
    with boa.reverts("withdrawn"):
        publish(w)


def test_eip712_domain_is_the_one_the_os_checks(w):
    """nonos_nox_config domain/answer.rs: fields 0x0f, "NONOS Listing", "1",
    this chain, this contract, no salt, no extensions."""
    fields, name, version, chain_id, at, salt, ext = w.r.eip712Domain()
    assert (fields, name, version) == (b"\x0f", "NONOS Listing", "1")
    assert chain_id == boa.env.evm.patch.chain_id and at == w.r.address
    assert salt == b"\x00" * 32 and ext == []
    assert keccak(name.encode()).hex() == \
        "a81009eb2257b4890b00597fd1ab29e72f614e8ef38d95d969b5d41ddc971669"


def test_no_call_takes_value(w):
    publish(w)
    boa.env.set_balance(w.op, 10)
    for data in (keccak(b"withdraw(bytes32,bytes32)")[:4] + LID + RID, b""):
        with pytest.raises(Exception):
            boa.env.raw_call(w.r.address, sender=w.op, value=1, data=data)
    assert w.r.releaseOf(LID, RID)[3] is False


def test_on_the_machine_bond_an_exiting_machine_stops_publishing(token):
    """Against NoxMachineBond itself: a registered machine operator
    publishes and withdraws, its owner (here another account) cannot, and
    once the owner requests exit the machine is not active and its operator
    can neither publish nor withdraw."""
    from bond_kit import Kit
    k = Kit(token, n=2)
    owner = boa.env.generate_address("owner")
    mid = k.register(0, who=owner)
    op = k.ops[0].public_key.to_checksum_address()
    r = nox_load(os.path.join(SRC, "NoxListingRegistry.vy"), k.b.address)
    assert k.b.isActive(mid)
    with boa.env.prank(owner), boa.reverts("not operator"):
        r.publish(KEY, keccak(APP.encode()), RID, HASH, mid, URI)
    with boa.env.prank(op):
        r.publish(KEY, keccak(APP.encode()), RID, HASH, mid, URI)
        rid2 = release_id(LID, "2.0.0")
        r.publish(KEY, keccak(APP.encode()), rid2, HASH, mid, URI)
        r.withdraw(LID, rid2)
    assert r.releaseOf(LID, rid2)[3] is True
    with boa.env.prank(owner):
        k.b.requestExit(mid)
    assert not k.b.isActive(mid)
    with boa.env.prank(op), boa.reverts("machine not active"):
        r.publish(KEY, keccak(APP.encode()), release_id(LID, "3.0.0"), HASH, mid, URI)
    with boa.env.prank(op), boa.reverts("machine not active"):
        r.withdraw(LID, RID)
    assert r.releaseOf(LID, RID)[3] is False

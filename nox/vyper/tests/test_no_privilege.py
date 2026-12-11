# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""E10: the privilege check passes every source in src/ and refuses each
privileged or upgrade pattern, including with fuzzed identifiers."""

import glob
import keyword
import os
import sys

import pytest
from hypothesis import given, settings, strategies as st

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tools"))
from check_no_privilege import findings  # noqa: E402

HEAD = "# pragma version 0.4.3\n"
REFUSED = {
    "owner gate": "keeper: address\n@external\ndef f():\n    assert msg.sender == self.keeper\n",
    "unannotated immutable": "k: immutable(address)  # paired\n@deploy\ndef __init__():\n"
                             "    k = msg.sender\n@external\ndef f():\n    assert msg.sender == k\n",
    "paired storage": "k: address  # paired: not immutable\n@external\ndef f():\n"
                      "    assert msg.sender == self.k\n",
    "immutable gate": "k: immutable(address)\n@deploy\ndef __init__():\n    k = msg.sender\n"
                      "@external\ndef f():\n    assert k == msg.sender\n",
    "module gate": "import m\n@external\ndef f():\n    assert msg.sender != m.boss\n",
    "member gate": "ks: DynArray[address, 3]\n@external\ndef f():\n    assert msg.sender in self.ks\n",
    "selfdestruct": "@external\ndef f():\n    selfdestruct(msg.sender)\n",
    "delegate": "@external\ndef f(t: address):\n    raw_call(t, b'', is_delegate_call=True)\n",
    "plain raw call": "@external\ndef f(t: address):\n    raw_call(t, b'')\n",
    "static by variable": "@external\ndef f(t: address, k: bool):\n"
                          "    raw_call(t, b'', is_static_call=k)\n",
    "static false": "@external\ndef f(t: address):\n    raw_call(t, b'', is_static_call=False)\n",
    "unbounded payout": "@external\ndef f(t: address):\n    raw_call(t, b'', value=1, revert_on_failure=False)\n",
    "bounded by variable": "@external\ndef f(t: address, k: bool):\n"
                           "    raw_call(t, b'', gas=2300, revert_on_failure=k)\n",
    "bounded delegate": "@external\ndef f(t: address):\n"
                        "    raw_call(t, b'', gas=2300, revert_on_failure=False, is_delegate_call=False)\n",
    "bound by argument": "@external\ndef f(t: address, g: uint256):\n"
                         "    raw_call(t, b'', gas=g, revert_on_failure=False)\n",
    "bound by local": "@external\ndef f(t: address):\n    g: uint256 = msg.gas\n"
                      "    raw_call(t, b'', gas=g, revert_on_failure=False)\n",
    "bound by storage": "g: uint256\n@external\ndef f(t: address):\n"
                        "    raw_call(t, b'', gas=self.g, revert_on_failure=False)\n",
    "bound by immutable": "G: immutable(uint256)\n@deploy\ndef __init__(g: uint256):\n    G = g\n"
                          "@external\ndef f(t: address):\n    raw_call(t, b'', gas=G, revert_on_failure=False)\n",
    "constant over the cap": "G: constant(uint256) = 100001\n@external\ndef f(t: address):\n"
                             "    raw_call(t, b'', gas=G, revert_on_failure=False)\n",
    "literal over the cap": "@external\ndef f(t: address):\n"
                            "    raw_call(t, b'', gas=100001, revert_on_failure=False)\n",
    "bounded static false": "@external\ndef f(t: address):\n"
                            "    raw_call(t, b'', gas=2300, revert_on_failure=False, is_static_call=False)\n",
    "proxy": "@external\ndef f(t: address):\n    x: address = create_minimal_proxy_to(t)\n",
    "blueprint": "@external\ndef f(t: address):\n    x: address = create_from_blueprint(t)\n",
    "origin": "@external\ndef f() -> address:\n    return tx.origin\n",
    "setter": "x: uint256\n@external\ndef set_fee(v: uint256):\n    self.x = v\n",
    "camel setter": "x: uint256\n@external\ndef setFee(v: uint256):\n    self.x = v\n",
    "pause var": "paused: public(bool)\n",
    "upgrade": "@external\ndef upgrade_to(v: address):\n    pass\n",
    "admins": "admins: HashMap[address, bool]\n",
    "clone of an argument": "k: immutable(address)  # paired: the code\n@deploy\ndef __init__(a: address):\n"
                            "    k = a\n@external\ndef f(t: address, s: bytes32):\n"
                            "    x: address = create_minimal_proxy_to(t, salt=s)\n",
    "clone of an unpaired immutable": "k: immutable(address)\n@deploy\ndef __init__(a: address):\n"
                                      "    k = a\n@external\ndef f(s: bytes32):\n"
                                      "    x: address = create_minimal_proxy_to(k, salt=s)\n",
    "clone with value": "k: immutable(address)  # paired: the code\n@deploy\ndef __init__(a: address):\n"
                        "    k = a\n@external\n@payable\ndef f(s: bytes32):\n"
                        "    x: address = create_minimal_proxy_to(k, value=1, salt=s)\n",
    "clone without salt": "k: immutable(address)  # paired: the code\n@deploy\ndef __init__(a: address):\n"
                          "    k = a\n@external\ndef f():\n    x: address = create_minimal_proxy_to(k)\n",
    "own record without a role": "keys: HashMap[bytes32, bytes32]\n@external\n"
                                 "def setKey(m: bytes32, v: bytes32):  # own record: a key\n"
                                 "    self.keys[m] = v\n",
    "own record gated by storage": "boss: address\nkeys: HashMap[bytes32, bytes32]\n@external\n"
                                   "def setKey(m: bytes32, v: bytes32):  # own record: a key\n"
                                   "    assert msg.sender == self.boss\n    self.keys[m] = v\n",
    "own record with a governance word": "o: HashMap[bytes32, address]\n@external\n"
                                         "def set_owner(m: bytes32, v: address):  # own record: x\n"
                                         "    assert msg.sender == self.o[m]\n    self.o[m] = v\n",
    "setter role without the mark": "o: HashMap[bytes32, address]\nkeys: HashMap[bytes32, bytes32]\n"
                                    "@external\ndef setKey(m: bytes32, v: bytes32):\n"
                                    "    assert msg.sender == self.o[m]\n    self.keys[m] = v\n",
}
ALLOWED = {
    "object role": "struct O:\n    buyer: address\nos: HashMap[uint256, O]\n"
                   "@external\ndef f(i: uint256):\n    assert msg.sender == self.os[i].buyer\n",
    "own credit": "credit: HashMap[address, uint256]\n@external\ndef f():\n"
                  "    self.credit[msg.sender] = 0\n",
    "local": "@external\ndef f(who: address):\n    assert msg.sender == who\n",
    "paired contract": "settlement: immutable(address)  # paired: the settlement it serves\n"
                       "@deploy\ndef __init__(s: address):\n    settlement = s\n"
                       "@external\ndef f():\n    assert msg.sender == settlement\n",
    "static call": "@external\n@view\ndef f(t: address) -> bool:\n"
                   "    ok: bool = False\n    out: Bytes[32] = b''\n"
                   "    ok, out = raw_call(t, b'', max_outsize=32, is_static_call=True,"
                   " revert_on_failure=False)\n    return ok\n",
    "bounded payout": "G: constant(uint256) = 60000\n@external\ndef f(t: address) -> bool:\n"
                      "    a: bool = raw_call(t, b'', value=1, gas=2300, revert_on_failure=False)\n"
                      "    b: bool = raw_call(t, b'', gas=G, revert_on_failure=False)\n    return a and b\n",
    "clone of paired code": "k: immutable(address)  # paired: the code every clone runs\n"
                            "@deploy\ndef __init__(a: address):\n    k = a\n"
                            "@external\ndef f(s: bytes32) -> address:\n"
                            "    return create_minimal_proxy_to(k, salt=s)\n",
    "own record": "o: HashMap[bytes32, address]\nkeys: HashMap[bytes32, bytes32]\n@external\n"
                  "def setKey(m: bytes32, v: bytes32):  # own record: the caller's machine's key\n"
                  "    assert msg.sender == self.o[m]\n    self.keys[m] = v\n",
    "settle names": "@external\ndef settle():\n    pass\n@external\ndef settled() -> bool:\n"
                    "    return True\n",
}


def test_sources_clean():
    paths = sorted(glob.glob(os.path.join(HERE, "..", "src", "*.vy")))
    assert paths
    for p in paths:
        with open(p) as f:
            assert findings(f.read(), p) == []


@pytest.mark.parametrize("case", sorted(REFUSED))
def test_refused(case):
    assert findings(HEAD + REFUSED[case]), case


@pytest.mark.parametrize("case", sorted(ALLOWED))
def test_allowed(case):
    assert findings(HEAD + ALLOWED[case]) == [], case


# A stem the tests suffix with x or y: neither may be a Python keyword
# ("tr" makes "try"), which the grammar of Vyper would refuse as a name.
IDENT = st.from_regex(r"\A[a-z][a-z0-9]{0,11}\Z", fullmatch=True).filter(
    lambda s: not any(keyword.iskeyword(s + e) for e in ("x", "y")))


@settings(max_examples=500, deadline=None)
@given(var=IDENT, fn=IDENT)
def test_any_stored_gate_refused(var, fn):
    src = f"{HEAD}{var}x: address\n@external\ndef {fn}y():\n    assert msg.sender == self.{var}x\n"
    assert any("msg.sender" in f for f in findings(src))


@settings(max_examples=500, deadline=None)
@given(var=IDENT, fn=IDENT)
def test_any_object_role_allowed(var, fn):
    src = (f"{HEAD}struct Q:\n    who: address\n{var}x: HashMap[uint256, Q]\n"
           f"@external\ndef {fn}y(i: uint256):\n    assert msg.sender == self.{var}x[i].who\n")
    assert not any("msg.sender" in f for f in findings(src))

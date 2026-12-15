# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The header parse of block_mix.vy on each RLP form a field may take: a
string of 56 to 255 bytes, a list short, empty or long, a whole header
under 256 bytes, the mix as the last field, a mix cut short, three
length bytes, and a header one byte past MAX_HEADER."""

import os
import sys

import boa
import pytest
from eth.exceptions import Revert
from eth_abi import encode
from eth_utils import keccak

from conftest import load
from mix_kit import header

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tools"))
from block_header import _prefix, rlp  # noqa: E402

MIX = keccak(b"the mix")


@pytest.fixture
def h():
    return load("block_mix_harness.vy")


def fields(extra=b""):
    """The 13 fields before the mix: small, with an empty difficulty."""
    return [b"\x11" * 32, b"", b"", b"", b"", b"", b"", 0, 5, 7, 9, 11, extra]


def whole(body):
    return _prefix(len(body), 192) + body


@pytest.mark.parametrize("extra", [b"\x01" * 60, [], [b"\x01" * 3], [b"\x01" * 60]],
                         ids=["string of 60", "empty list", "short list", "long list"])
def test_each_form_of_a_field_before_the_mix_is_stepped_over(h, extra):
    hd = rlp(fields(extra) + [MIX] + [b"\x22" * 32] * 6)
    assert hd[0] == 249 and h.parse(hd) == MIX


def test_a_whole_header_under_256_bytes_is_taken(h):
    hd = rlp(fields() + [MIX])
    assert hd[0] == 248 and h.parse(hd) == MIX


def test_the_mix_may_be_the_last_field(h):
    hd = header(5, MIX, fields=14)
    assert hd.endswith(MIX) and h.parse(hd) == MIX


def test_a_mix_cut_short_is_refused_as_a_header(h):
    body = b"".join(rlp(f) for f in fields()) + b"\xa0" + MIX[:10]
    with boa.reverts("header"):
        h.parse(whole(body))


def test_three_length_bytes_are_refused(h):
    body = b"".join(rlp(f) for f in fields()) + rlp(MIX)
    with boa.reverts("header"):
        h.parse(b"\xfa" + len(body).to_bytes(2, "big") + b"\x00" + body)


def test_a_header_of_1024_bytes_is_taken_and_of_1025_refused(h):
    sel = keccak(b"parse(bytes)")[:4]

    def sized(n):
        k = 0
        while len(rlp(fields(b"\x01" * k) + [MIX])) < n:
            k += 1
        hd = rlp(fields(b"\x01" * k) + [MIX])
        assert len(hd) == n
        return hd

    assert h.parse(sized(1024)) == MIX
    with pytest.raises(Revert):
        boa.env.raw_call(h.address, data=sel + encode(["bytes"], [sized(1025)]))

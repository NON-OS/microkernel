# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# Test harness: the batch digest a pool computes, from packed records read in place.

import shield_record as sr


@external
@view
def digest(records: Bytes[1762 * 32], gasbind: bytes32, payee: address) -> bytes32:
    n: uint256 = sr.count(len(records))
    h: bytes32 = empty(bytes32)
    for i: uint256 in range(sr.NMAX):
        if i == n:
            break
        o: uint256 = i * sr.RECORD
        sr.value_ok(extract32(records, o + sr.FEE, output_type=uint256))
        sr.value_ok(extract32(records, o + sr.TIP, output_type=uint256))
        a_in: uint256 = sr.value_ok(extract32(records, o + sr.AMOUNT_IN, output_type=uint256))
        a_out: uint256 = sr.value_ok(extract32(records, o + sr.AMOUNT_OUT, output_type=uint256))
        sr.one_way(a_in, a_out)
        sr.address_ok(extract32(records, o + sr.ASSET))
        sr.address_ok(extract32(records, o + sr.COUNTERPARTY))
        h = sr.link(h, keccak256(slice(records, o, sr.RECORD)))
    return sr.batch(h, gasbind, payee)


@external
@pure
def gasbind(agl: bytes32, pvg: uint256, fees: bytes32) -> bytes32:
    return sr.gasbind(agl, pvg, fees)

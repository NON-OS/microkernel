# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# Test harness: the record checks and the public words, as the pool applies them.

import shield_record as sr
import shield_statement as st


@external
@view
def words(record: Bytes[1506], payee: address, r_old: bytes32, r_mem: bytes32) -> uint256[66]:
    assert len(record) == sr.RECORD, "record shape"
    w: bytes32[14] = empty(bytes32[14])
    # The packed header (sr.OFFSET, sr.SIZE), unrolled: a loop over the
    # constant tables costs about 5,000 gas more.
    w[0] = convert(convert(extract32(record, 0), uint256) >> 224, bytes32)
    w[1] = convert(convert(extract32(record, 4), uint256) >> 224, bytes32)
    w[2] = extract32(record, 8)
    w[3] = extract32(record, 40)
    w[4] = extract32(record, 72)
    w[5] = extract32(record, 104)
    w[6] = extract32(record, 136)
    w[7] = extract32(record, 168)
    w[8] = convert(convert(extract32(record, 200), uint256) >> 192, bytes32)
    w[9] = convert(convert(extract32(record, 208), uint256) >> 192, bytes32)
    w[10] = convert(convert(extract32(record, 216), uint256) >> 96, bytes32)
    w[11] = convert(convert(extract32(record, 236), uint256) >> 192, bytes32)
    w[12] = convert(convert(extract32(record, 244), uint256) >> 192, bytes32)
    w[13] = convert(convert(extract32(record, 252), uint256) >> 96, bytes32)
    sr.index_ok(w[sr.INSERT_INDEX])
    sr.index_ok(w[sr.ROOT_INDEX])
    for k: uint256 in range(sr.NEW_ROOT, sr.CM2 + 1):
        sr.field_ok(w[k])
    sr.one_way(sr.value_ok(w[sr.AMOUNT_IN]), sr.value_ok(w[sr.AMOUNT_OUT]))
    sr.value_ok(w[sr.FEE])
    sr.value_ok(w[sr.TIP])
    return st.words(payee, r_old, r_mem, w, keccak256(slice(record, sr.CIPHER, sr.NOTES)))

# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# Test harness: the record checks and the public words, as the pool applies them.

import shield_record as sr
import shield_statement as st


@external
@view
def words(record: Bytes[1826], payee: address, r_old: bytes32, r_mem: bytes32) -> uint256[66]:
    assert len(record) == sr.RECORD, "record shape"
    w: bytes32[14] = empty(bytes32[14])
    for k: uint256 in range(14):
        w[k] = extract32(record, 32 * k)
    sr.index_ok(w[sr.INSERT_INDEX])
    sr.index_ok(w[sr.ROOT_INDEX])
    for k: uint256 in range(sr.NEW_ROOT, sr.CM2 + 1):
        sr.field_ok(w[k])
    sr.one_way(sr.value_ok(w[sr.AMOUNT_IN]), sr.value_ok(w[sr.AMOUNT_OUT]))
    sr.value_ok(w[sr.FEE])
    sr.value_ok(w[sr.TIP])
    sr.address_ok(w[sr.ASSET])
    sr.address_ok(w[sr.COUNTERPARTY])
    return st.words(payee, r_old, r_mem, w, keccak256(slice(record, sr.CIPHER, sr.NOTES)))

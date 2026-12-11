# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""@notice Test harness only: the TPM quote parser and check. Never deployed."""

import bond_tpm


@external
@pure
def parse(q: Bytes[256]) -> (bytes32, bytes32, bytes32):
    return bond_tpm._parse(q)


@external
@pure
def image(selection: bytes32, digest: bytes32) -> bytes32:
    return bond_tpm._image(selection, digest)


@external
@view
def check(ak_x: bytes32, ak_y: bytes32, release: bytes32, challenge: bytes32,
          q: Bytes[256], r: bytes32, s: bytes32) -> bool:
    bond_tpm._check(ak_x, ak_y, release, challenge, q, r, s)
    return True

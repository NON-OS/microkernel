# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test harness only: the typed-data signer recovery of eip712_sig,
        callable on any struct hash and signature, so tests can reach the
        bounds of s and v that no key signs on demand. Never deployed.
"""

import eip712_sig


@external
@view
def domain_separator() -> bytes32:
    return eip712_sig.domain_separator()


@external
@view
def recover(struct_hash: bytes32, sig: Bytes[65]) -> address:
    return eip712_sig.recover(struct_hash, sig)

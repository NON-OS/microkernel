# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The refusal cases, each with the check that must refuse it.

A made case is cut from the signed kernel of the image under test
(footer.py). A given case needs a kernel this machine cannot make without a
key, built and sealed elsewhere: an older rollback index, or a proof made for
another boot epoch. With none given, the case is blocked and the lane fails:
a case that never ran proves nothing."""

import collections

Case = collections.namedtuple("Case", "name refused what given")

CASES = (
    Case("wrong-signature", "signature", "the last byte of the signature changed", None),
    Case("changed-byte", "signature", "a byte of the kernel changed after it was signed", None),
    Case("wrong-proof", "attestation", "a byte of the self-attestation proof changed", None),
    Case("cut-image", "unsigned", "kernel.bin cut to half its length, its footer gone", None),
    Case("older-index", "rollback", "a signed kernel of a lower rollback index than the one the control booted", "older"),
    Case("wrong-epoch", "attestation", "a signed kernel whose proof was made for another boot epoch", "epoch"),
)


def named(name):
    for c in CASES:
        if c.name == name:
            return c
    raise KeyError(name)

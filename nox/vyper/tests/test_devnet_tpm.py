# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""tools/devnet_tpm.py against a TPM, run only when swtpm and tpm2-tools are
on PATH. A quote the TPM made passes the compiled NoxQuoteCheck (the P-256
check on the stand-in of tests/p256.py) and is refused for another challenge or
with a byte of its signature changed. The juror check clears the TPM on a
credential it activates, and votes not genuine for each thing a juror
refuses: a software key under the key hash of the TPM, a wrong answer, a
certificate under another root, a key hash the bond does not hold for the
machine, and an attestation key the bond does not hold."""

import hashlib
import os
import sys

import blake3
import boa
import pytest
from eth_abi import encode
from eth_utils import keccak

import p256
from bond_kit import POSTURE, TAG, bound
from conftest import SRC, nox_load
from test_bond_tpm import selection

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tools"))
import devnet_tpm as dt  # noqa: E402

pytestmark = pytest.mark.skipif(bool(dt.missing()), reason="not on PATH: " + ", ".join(dt.missing()))
SECRET = b"\x5a" * 16


@pytest.fixture(scope="module")
def tpm(tmp_path_factory):
    t = dt.Tpm(str(tmp_path_factory.mktemp("tpm")), "tpm")
    yield t
    t.close()


def shown(t, **other):
    return dict({"ek_area": t.ek_area, "ek_pem": t.ek_pem, "ek_cert": t.ek_cert, "issuer": t.issuer,
                 "ak_area": t.ak_area}, **other)


def vote(t, tmp_path, what=None, registered=lambda h: True, held=None, answer=None, root=None):
    return dt.juror_vote(str(tmp_path), root or t.root, what or shown(t), registered,
                         held or (t.x, t.y), answer or t.activate, SECRET)


def test_a_quote_the_tpm_made_passes_the_compiled_quote_check(tpm):
    p256.install()
    qc = nox_load(os.path.join(SRC, "NoxQuoteCheck.vy"))
    challenge = keccak(b"challenge")
    q, r, s = tpm.quote(bound(challenge, POSTURE))
    image = keccak(encode(["bytes32"] * 3, [TAG["image"], hashlib.sha256(selection(q)).digest(), q[-32:]]))
    assert qc.check(tpm.x, tpm.y, image, challenge, POSTURE, q, r, s)
    with boa.reverts("quote"):
        qc.check(tpm.x, tpm.y, image, keccak(b"another"), POSTURE, q, r, s)
    with boa.reverts("quote signature"):
        qc.check(tpm.x, tpm.y, image, challenge, POSTURE, q, r, bytes([s[0] ^ 1]) + s[1:])


def test_the_key_hash_and_names_are_those_of_the_public_areas(tpm):
    assert tpm.ek_hash == blake3.blake3(tpm.ek_area).digest()
    assert dt.name(tpm.ak_area) == tpm.read("ak.name")
    assert dt.ak_area(tpm.x, tpm.y) == tpm.ak_area


def test_the_tpm_is_cleared_on_a_credential_it_activates(tpm, tmp_path):
    assert vote(tpm, tmp_path) == (dt.GENUINE, "answered")


def test_a_software_key_under_the_key_of_the_tpm_gets_no_answer(tpm, tmp_path):
    x, y = b"\x11" * 32, b"\x22" * 32
    fake = shown(tpm, ak_area=dt.ak_area(x, y))
    # Handed the credential, the TPM refuses it: the name is not its key.
    assert vote(tpm, tmp_path, fake, held=(x, y)) == (dt.NOT_GENUINE, "silent")


def test_a_wrong_answer_is_not_genuine(tpm, tmp_path):
    assert vote(tpm, tmp_path, answer=lambda c: b"\x00" * 16) == (dt.NOT_GENUINE, "wrong answer")


def test_a_certificate_under_another_root_is_refused(tpm, tmp_path):
    assert vote(tpm, tmp_path, root=tpm.issuer) == (dt.NOT_GENUINE, "certificate")


def test_a_key_the_bond_does_not_hold_for_the_machine_is_refused(tpm, tmp_path):
    assert vote(tpm, tmp_path, registered=lambda h: False) == (dt.NOT_GENUINE, "not the key")
    assert vote(tpm, tmp_path, held=(tpm.y, tpm.x)) == (dt.NOT_GENUINE, "not the attestation key")

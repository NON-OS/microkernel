# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""Every P-256 signature the policy tools make: ECDSA over a SHA-256 digest
given as is (the TPM and the kernel verify it prehashed), with the nonce
derived from the key and the digest by RFC 6979 rather than drawn, so one key
and one digest always sign to the same r and s and a sealed image is a
function of its inputs and keys (docs/security/signing-determinism.md). The
signature is checked under the public key before it is returned."""


def sign_prehashed(key, digest):
    """(r, s) as two 32-byte big-endian strings, for the 32-byte `digest`."""
    from cryptography.hazmat.primitives import hashes
    from cryptography.hazmat.primitives.asymmetric import ec, utils

    sign = ec.ECDSA(utils.Prehashed(hashes.SHA256()), deterministic_signing=True)
    der = key.sign(digest, sign)
    key.public_key().verify(der, digest, ec.ECDSA(utils.Prehashed(hashes.SHA256())))
    r, s = utils.decode_dss_signature(der)
    return r.to_bytes(32, "big"), s.to_bytes(32, "big")

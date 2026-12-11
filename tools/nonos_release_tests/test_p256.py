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
"""Every P-256 signature the policy tools make is RFC 6979 deterministic: one
key and one digest give one (r, s), which verifies; another digest or another
key gives another; and the boot-root record signs to the same bytes twice."""

import hashlib
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))

from cryptography.hazmat.primitives import hashes  # noqa: E402
from cryptography.hazmat.primitives.asymmetric import ec, utils  # noqa: E402

from nonos_policy import boot_root  # noqa: E402
from nonos_policy.p256 import sign_prehashed  # noqa: E402


class P256(unittest.TestCase):
    def setUp(self):
        self.key = ec.derive_private_key(0x1234_5678_9ABC, ec.SECP256R1())
        self.other = ec.derive_private_key(0x4242, ec.SECP256R1())
        self.digest = bytes(range(32))

    def test_one_key_and_digest_sign_alike_and_verify(self):
        r, s = sign_prehashed(self.key, self.digest)
        self.assertEqual((r, s), sign_prehashed(self.key, self.digest))
        der = utils.encode_dss_signature(int.from_bytes(r, "big"), int.from_bytes(s, "big"))
        self.key.public_key().verify(der, self.digest, ec.ECDSA(utils.Prehashed(hashes.SHA256())))

    def test_another_digest_or_key_signs_otherwise(self):
        base = sign_prehashed(self.key, self.digest)
        self.assertNotEqual(base, sign_prehashed(self.key, bytes(32)))
        self.assertNotEqual(base, sign_prehashed(self.other, self.digest))

    def test_the_boot_root_record_signs_to_the_same_bytes_twice(self):
        root = bytes(8) * 4
        self.assertEqual(boot_root.sign(self.key, root, 7), boot_root.sign(self.key, root, 7))


# RFC 6979 appendix A.2.5, P-256 with SHA-256: the private key, its public
# point, and (r, s) for the messages "sample" and "test".
RFC_X = 0xC9AFA9D845BA75166B5C215767B1D6934E50C3DB36E89B127B8A622B120F6721
RFC_U = (0x60FED4BA255A9D31C961EB74C6356D68C049B8923B61FA6CE669622E60F29FB6,
         0x7903FE1008B8BC99A41AE9E95628BC64F2F1B20C2D7E9F5177A3C294D4462299)
RFC_SIGS = {
    b"sample": ("EFD48B2AACB6A8FD1140DD9CD45E81D69D2C877B56AAF991C34D0EA84EAF3716",
                "F7CB1C942D657C41D436C7A1B6E29F65F3E900DBB9AFF4064DC4AB2F843ACDA8"),
    b"test": ("F1ABB023518351CD71D881567B1EA663ED3EFCF6C5132B354F28D3B0B7D38367",
              "019F4113742A2B14BD25926B49C649155F267E60D3814B4C0CC84250E46F0083"),
}


class Rfc6979(unittest.TestCase):
    """The nonce is that of RFC 6979, not only a repeatable one: the published
    known answers come back byte for byte."""

    def test_the_rfc_known_answers_for_p256_sha256(self):
        key = ec.derive_private_key(RFC_X, ec.SECP256R1())
        pub = key.public_key().public_numbers()
        self.assertEqual((pub.x, pub.y), RFC_U)
        for msg, (r, s) in RFC_SIGS.items():
            got = sign_prehashed(key, hashlib.sha256(msg).digest())
            self.assertEqual(got, (bytes.fromhex(r), bytes.fromhex(s)), msg)


if __name__ == "__main__":
    unittest.main()

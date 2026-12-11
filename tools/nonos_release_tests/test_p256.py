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


if __name__ == "__main__":
    unittest.main()

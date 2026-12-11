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
"""A boot whose base system lost a service fails the suite, whatever the
attacks did (base.py)."""

import unittest

from .base import base_failures
from .judge import judge
from .sample import passing


class Base(unittest.TestCase):
    def test_a_collided_endpoint_fails_a_passing_boot(self):
        attest, capsule, linux, lab = passing()
        self.assertEqual(judge([attest, capsule, linux, lab]).bad, [])
        broken = capsule + "[BENCH] 1022 capsule_endpoint_collision:crypto_pool\n"
        self.assertIn("the base system did not come up: [BENCH] 1022 capsule_endpoint_collision:crypto_pool",
                      judge([attest, broken, linux, lab]).bad)

    def test_a_failed_registration_is_named(self):
        self.assertEqual(base_failures("x\n[ERROR] CRYPTO: service endpoint registration failed\ny\n"),
                         ["[ERROR] CRYPTO: service endpoint registration failed"])

    def test_a_boot_with_every_service_has_none(self):
        self.assertEqual(base_failures("[CRYPTO] BLAKE3: bcf8\n[ERROR] security: Platform Key missing\n"), [])


if __name__ == "__main__":
    unittest.main()

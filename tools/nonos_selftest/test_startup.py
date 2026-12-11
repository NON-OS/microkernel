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


"""The start-up gate over serial logs; nothing here boots. Run with
python3 -m unittest discover -s tools/nonos_selftest -p 'test_*.py'."""

import os
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_selftest import boots, startup  # noqa: E402

# The two lines a boot of 12ace9519 wrote when the endpoint of the crypto_pool was
# refused; the image then went dark after the splash.
CRYPTO_REFUSED = (
    "[BENCH] 4210 capsule_endpoint_collision:crypto_pool\n"
    "[BRINGUP] t=4211 dev=CRYPTO ev=failed\n"
    "[ERROR] CRYPTO: service endpoint registration failed\n"
)
HEALTHY = (
    "[CRYPTO] capsule spawned\n"
    "[ERROR] DRIVER-BT-USB: not built into this kernel\n"
    "[ERROR] APP-HELLO: not started under this boot profile\n"
    "[ERROR] APP-LINUX: the developer workbench it runs in is stopped\n"
)


class Startup(unittest.TestCase):
    def test_the_refused_crypto_endpoint_fails_the_boot(self):
        self.assertEqual(startup.failed(CRYPTO_REFUSED), [
            ("CRYPTO", "service endpoint registration failed"),
            ("crypto_pool", "endpoint refused at spawn"),
        ])
        self.assertIn("CRYPTO: service endpoint registration failed", startup.refusal(CRYPTO_REFUSED))

    def test_the_mark_alone_is_enough(self):
        self.assertIsNotNone(startup.refusal("[BENCH] 9 capsule_endpoint_collision:keyring\n"))

    def test_a_capsule_left_out_or_not_started_by_design_is_not_a_failure(self):
        self.assertEqual(startup.failed(HEALTHY), [])
        self.assertIsNone(startup.refusal(HEALTHY))

    def test_every_broken_reason_fails_the_boot(self):
        for why in startup.BROKEN:
            body = f"[ERROR] AUDIO: {why} (detail)\n"
            self.assertEqual(startup.failed(body), [("AUDIO", f"{why} (detail)")], why)

    def test_a_restart_that_fails_again_is_listed_once(self):
        line = "[ERROR] VFS: process creation failed\n"
        self.assertEqual(len(startup.failed(line * 3)), 1)

    def test_an_error_inside_a_longer_line_is_not_read(self):
        self.assertIsNone(startup.refusal("[APP] echo [ERROR] X: capsule ELF load failed\n"))

    def test_the_capsule_lane_stops_on_a_service_that_did_not_start(self):
        (c,) = boots.plan(["capsule"], "/r", "/o")
        why = c.fail(CRYPTO_REFUSED)
        self.assertIsNotNone(why)
        self.assertIn("did not start", why)
        self.assertIsNone(c.fail(HEALTHY))


if __name__ == "__main__":
    unittest.main()

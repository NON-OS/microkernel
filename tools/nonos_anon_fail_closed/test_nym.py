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

"""net.nym failing closed, shown against the real net.sockets source: each
place a failed mixnet open is answered passes as it is, and a direct connect
planted there is named. Run with
`python3 -m unittest nonos_anon_fail_closed.test_nym` from tools/."""

import unittest

from .nym_rules import nym_failure_stays_closed
from .rust import cut
from . import test_fail_closed as base

CONNECT = "userland/capsule_net_sockets/src/server/handlers/connect/"
DIRECT = "return pending::start(pid, OP_CONNECT_HOST, req, key, ip, port, tx)"


class PlantedNym(unittest.TestCase):
    planted = base.Planted.planted

    def test_a_failed_open_answered_with_a_direct_connect_is_caught(self):
        self.planted(CONNECT + "finish_host.rs", "Err(_) => E_NO_TRANSPORT,",
                     f"Err(_) => {DIRECT},",
                     "a failed net.nym open answers pending::start")

    def test_a_failed_reroute_answered_with_a_direct_connect_is_caught(self):
        self.planted(CONNECT + "update_mixnet.rs",
                     "Err(_) => return status::status(pid, req, E_NO_TRANSPORT, tx),",
                     f"Err(_) => {DIRECT},",
                     "a failed net.nym open answers pending::start")

    def test_a_failed_open_that_falls_back_to_a_stream_is_caught(self):
        self.planted(CONNECT + "connect_nym.rs", "nym::open(port)",
                     "nym::open(port).or_else(|_| { let _ = Kind::Stream; Err(E_NO_TRANSPORT) })",
                     "a failed net.nym open falls back to Kind::Stream")

    def test_an_if_let_whose_else_goes_direct_is_caught(self):
        code = cut("fn f() { if let Ok(h) = connect_nym() { use_it(h) } else { Route::Direct } }")
        self.assertTrue(any("falls to Route::Direct" in w for _, w in nym_failure_stays_closed(code)))

    def test_a_stream_kind_that_is_only_tested_builds_nothing(self):
        code = cut("fn f() { match nym::open(p) { Err(_) if kind == Kind::Stream => E, _ => E } }")
        self.assertEqual(nym_failure_stays_closed(code), [])

    def test_the_sockets_connect_files_name_their_open(self):
        for name in ("finish_host.rs", "update_mixnet.rs", "connect_nym.rs"):
            self.assertIn("nym", base.source(CONNECT + name), name)


if __name__ == "__main__":
    unittest.main()

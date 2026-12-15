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

"""pool_fork: a node is funded only once it is chain 31337, forked at or
past the pool block and holding code at the pool; the pin is read from
mainnet.rs; only a loopback node is asked."""

import unittest

from nonos_qemu import pool_fork

POOL = "0xafd32f7b0e40844257853473602f8cb6570e21e2"
WALLET = "0x" + "ab" * 20


def node(chain="0x7a69", forked=26_627_896, code="0x6080"):
    asked = []

    def ask(method, params):
        asked.append((method, params))
        return {"eth_chainId": chain, "eth_getCode": code, "anvil_setBalance": None,
                "anvil_nodeInfo": {"forkConfig": {"forkBlockNumber": forked}}}[method]
    return ask, asked


class PoolFork(unittest.TestCase):
    def test_the_pin_is_read_from_mainnet_rs(self):
        with open(pool_fork.MAINNET_RS, encoding="utf-8") as f:
            self.assertEqual(pool_fork.pin(f.read()), (POOL, 26_627_829))

    def test_a_node_that_holds_the_pool_is_funded(self):
        ask, asked = node()
        pool_fork.prepare(ask, POOL, 26_627_829, WALLET)
        self.assertEqual(asked[-1], ("anvil_setBalance", [WALLET, hex(10 * 10**18)]))

    def test_a_node_short_of_the_pool_is_refused_before_any_funds(self):
        for bad in (node(chain="0x1"), node(forked=26_578_595), node(forked=None),
                    node(code="0x"), node(code=None)):
            ask, asked = bad
            with self.assertRaises(SystemExit):
                pool_fork.prepare(ask, POOL, 26_627_829, WALLET)
            self.assertNotIn("anvil_setBalance", [m for m, _ in asked])

    def test_only_a_loopback_node_and_a_whole_account_are_taken(self):
        self.assertEqual(pool_fork.loopback("http://localhost:8545"), "http://localhost:8545")
        for url in ("http://example.com:8545", "https://rpc.devnet.nonos.test", "http://:8545"):
            with self.assertRaises(SystemExit):
                pool_fork.loopback(url)
        for text in ("0x12", "ab" * 20, "0x" + "g" * 40):
            with self.assertRaises(SystemExit):
                pool_fork.account(text)


if __name__ == "__main__":
    unittest.main()

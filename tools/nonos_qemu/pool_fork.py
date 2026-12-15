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

"""The local fork the depth 26 pool runs on, for a development image.

The devnet of nox/vyper/tools/devnet.py forks mainnet at block 26,578,595,
before the pool was deployed, so the pool is not there. A pool run takes a
fork of its own, at or past the block the pin names, as chain 31337 on the
host loopback, which --dev-chain carries the guest to:

  anvil --port 8545 --chain-id 31337 --hardfork osaka \\
      --fork-url URL --fork-block-number 26627896
  python3 -I tools/nonos_qemu/pool_fork.py http://localhost:8545 0xADDRESS

It asks the node its chain, the block it forked at and the code at the pool
address, refuses a node that fails any of them, then sets ADDRESS, the
account of the wallet in the guest, to 10 ETH on that node alone. The pool
address and block are read from userland/nonos_nox_config/src/deploy/
mainnet.rs; the shield in the guest checks the code against its pin. Only
a loopback URL is asked."""

import ipaddress
import json
import os
import re
import sys
import urllib.parse
import urllib.request

CHAIN = 31337
FUNDS_WEI = 10 * 10**18
MAINNET_RS = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))),
                          "userland", "nonos_nox_config", "src", "deploy", "mainnet.rs")


def pin(text):
    """The address and block of MAINNET_SHIELD_POOL in mainnet.rs."""
    m = re.search(r'MAINNET_SHIELD_POOL: Pin = Pin \{\s*address: hex20\("([0-9a-f]{40})"\),\s*'
                  r'block: ([0-9_]+),', text)
    if not m:
        raise SystemExit("mainnet.rs names no MAINNET_SHIELD_POOL pin")
    return "0x" + m.group(1), int(m.group(2).replace("_", ""))


def loopback(url):
    """The URL, if it names the host loopback and nothing else."""
    host = urllib.parse.urlsplit(url).hostname or ""
    try:
        held = host == "localhost" or ipaddress.ip_address(host).is_loopback
    except ValueError:
        held = False
    if not held:
        raise SystemExit(f"{url}: only a node on the host loopback is asked")
    return url


def node_of(url):
    """One JSON-RPC call to the node at url, its result or a refusal."""
    def ask(method, params):
        body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).encode()
        req = urllib.request.Request(url, body, {"Content-Type": "application/json"})
        with urllib.request.urlopen(req, timeout=30) as reply:
            answer = json.load(reply)
        if "error" in answer:
            raise SystemExit(f"{method}: {answer['error']}")
        return answer.get("result")
    return ask


def account(text):
    if not re.fullmatch(r"0x[0-9a-fA-F]{40}", text):
        raise SystemExit(f"{text}: not an account, 0x and forty hex digits")
    return text


def prepare(ask, pool, block, address):
    """Check the node holds the pool, then fund address. The lines said."""
    if int(ask("eth_chainId", []), 16) != CHAIN:
        raise SystemExit(f"the node is not chain {CHAIN}")
    forked = (ask("anvil_nodeInfo", []).get("forkConfig") or {}).get("forkBlockNumber")
    if not isinstance(forked, int) or forked < block:
        raise SystemExit(f"the node forks at {forked}, before the pool block {block}")
    if ask("eth_getCode", [pool, "latest"]) in (None, "0x"):
        raise SystemExit(f"no code at the pool {pool}")
    ask("anvil_setBalance", [address, hex(FUNDS_WEI)])
    return [f"chain {CHAIN}, forked at {forked}, pool {pool} holds code",
            f"{address} set to 10 ETH on this node"]


def main(argv):
    if len(argv) != 2:
        raise SystemExit("usage: pool_fork.py http://localhost:PORT 0xADDRESS")
    with open(MAINNET_RS, encoding="utf-8") as f:
        pool, block = pin(f.read())
    for line in prepare(node_of(loopback(argv[0])), pool, block, account(argv[1])):
        print(line)


if __name__ == "__main__":
    main(sys.argv[1:])

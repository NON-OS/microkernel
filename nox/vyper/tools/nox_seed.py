#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""$NOX as mainnet held it at the devnet fork block, for a plain devnet node.

A forked anvil node writes a zero state root into every block it mines, so
no storage proof verifies against it and the proven reads of nox_settle
fail closed there. tools/devnet.py therefore also runs on a plain node
whose genesis is the fork block at its time, with only the token copied
in at its own address; this records what it copies, read at the fork block
from a fork node on this host, as tools/devnet.py describes it:

  python3 -I nox/vyper/tools/nox_seed.py http://localhost:8545 [--check]

The token is an ERC-1967 proxy over NONOS_NOX_FINAL, built on OpenZeppelin
5.0.0, whose storage sits at the ERC-7201 locations below. The seed holds
the code of the proxy and of the implementation and the slots the devnet
reads: the implementation, the initializer version, the name, the symbol,
the supply and the balance of the holder tools/devnet.py pays from. Every
other slot is zero on the plain node. --check compares a fresh read with
tools/nox_seed.json instead of writing it."""

import argparse
import ipaddress
import json
import os
import socket
import sys
import urllib.parse

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import devnet as d  # noqa: E402

SEED = os.path.join(os.path.dirname(os.path.abspath(__file__)), "nox_seed.json")
# ERC-1967: keccak256("eip1967.proxy.implementation") - 1.
IMPLEMENTATION = 0x360894A13BA1A3210667C828492DB98DCA3E2076CC3735A920A3CA505D382BBC
# ERC-7201 locations of OpenZeppelin 5.0.0: Initializable, then ERC20, whose
# struct holds balances, allowances, the supply, the name and the symbol.
INITIALIZABLE = 0xF0C57E16840DF040F15088DC2F81FE391C3923BEC73E23A9662EFC9C229C6A00
ERC20 = 0x52C63247E1F47DB19D5CE0460030C497F067CA4CEBF71BA98EEADABE20BACE00


def word(value):
    return "0x" + format(value, "064x")


def balance_slot(holder):
    return int.from_bytes(d.keccak(bytes.fromhex(holder[2:].rjust(64, "0")) + ERC20.to_bytes(32, "big")), "big")


def read(node):
    at = hex(d.FORK_BLOCK)
    proxy = d.NOX.lower()
    slots = [IMPLEMENTATION, INITIALIZABLE, ERC20 + 2, ERC20 + 3, ERC20 + 4, balance_slot(d.PAIR)]
    storage = {word(s): word(int(node("eth_getStorageAt", proxy, word(s), at), 16)) for s in slots}
    impl = "0x" + storage[word(IMPLEMENTATION)][-40:]
    accounts = {}
    for addr, held in ((proxy, storage), (impl, {})):
        code = node("eth_getCode", addr, at)
        if len(code) <= 2:
            raise SystemExit(f"{addr} has no code at block {d.FORK_BLOCK}")
        accounts[addr] = {"code": code, "storage": dict(sorted(held.items()))}
    return {"block": d.FORK_BLOCK, "proxy": proxy, "implementation": impl, "accounts": accounts}


def on_this_host(url):
    """Whether `url` is plain HTTP to a loopback address, so the reads never
    leave the host."""
    parts = urllib.parse.urlsplit(url)
    if parts.scheme != "http" or not parts.hostname:
        return False
    try:
        return all(ipaddress.ip_address(a[4][0]).is_loopback
                   for a in socket.getaddrinfo(parts.hostname, parts.port or 80))
    except (OSError, ValueError):
        return False


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("url", help="a fork node on this host, http://localhost:PORT")
    ap.add_argument("--check", action="store_true", help=f"compare with {SEED}, write nothing")
    a = ap.parse_args()
    if not on_this_host(a.url):
        raise SystemExit("only a node on this host")
    node = d.Node(a.url)
    fork = (node("anvil_nodeInfo").get("forkConfig") or {}).get("forkBlockNumber")
    if fork != d.FORK_BLOCK:
        raise SystemExit(f"not a fork of mainnet block {d.FORK_BLOCK}: {fork}")
    text = json.dumps(read(node), indent=1, sort_keys=True) + "\n"
    if a.check:
        with open(SEED) as f:
            if f.read() != text:
                raise SystemExit(f"{SEED} is not what the fork block holds")
        print(f"{SEED} holds")
        return
    with open(SEED, "w") as f:
        f.write(text)
    print(f"{SEED} written")


if __name__ == "__main__":
    main()

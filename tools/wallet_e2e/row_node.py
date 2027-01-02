# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The node side of the wallet-fork row (row.py), with no person asked.

A fork of mainnet is read through the public nodes of row_public.NODES,
each request by any of them that answers it; when none does, NoNode names
each one and why, and the row is red by that name. What the wallet asks through the
relay the image dials (image.Relay) is heard here: the accounts whose
balance or nonce it reads, each raw transaction it sends, and how many
reviews it asked for have had their answers carried back. What a case
did is then read back from the fork itself: the balances, the
transactions of an account and their receipts, and the code at an
address. Every call goes through fork.post, so only 127.0.0.1 is asked."""

import json
import re
import threading
import time
from pathlib import Path

import fork

NOX = "0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA"
USDC = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"
BALANCE_OF = "70a08231"
POOL_PIN = Path(__file__).resolve().parents[2] / "userland/nonos_nox_config/src/deploy/mainnet.rs"
# A node that is slow to hand over the first state of the fork is given
# this long for it.
FIRST_READ_S = 120
# anvil reads its own accounts at the fork block before it answers.
START_S = 180
# The methods whose first parameter is the account the wallet holds.
ACCOUNT_READS = ("eth_getBalance", "eth_getTransactionCount")
ACCOUNT = re.compile(r"^0x[0-9a-fA-F]{40}$")
# The one read of a review that nothing else asks (act/review.rs): the
# review is on screen once the answer to its batch is back.
REVIEW = "eth_estimateGas"


class NoNode(RuntimeError):
    """No public node served the fork."""


def started(url, port):
    return fork.anvil_up(url, port, wait_s=START_S)


def fork_from(public, port, start=started, ask=fork.post, unfit=lambda port: None):
    """anvil on `port`, a fork read through `public` (row_public.Public). It
    counts only once it has read the NOX contract and the first logs of the
    pool, as anvil answers its chain id before it has read any state and
    asks for the logs of the blocks before the fork, and once `unfit` has
    nothing to say of it; else NoNode says why, and what each node said."""
    node, why = start(public.url, port)
    if node is not None:
        try:
            code = ask(fork.local(port), "eth_getCode", NOX, "latest", timeout=FIRST_READ_S)
            if not isinstance(code, str) or len(code) <= 2:
                why = "it read no code for the NOX contract"
            elif not logs_of_pool(port, ask):
                why = "it read no logs of the pool"
            elif not (why := unfit(port)):
                return node
        except fork.Down as e:
            why = str(e)
        fork.stop(node)
    raise NoNode(f"no public mainnet node served the fork: {why} ({public.said()})")


def logs_of_pool(port, ask=fork.post):
    """Whether the fork gives the logs of the pool from its first block, as
    the wallet asks for them."""
    address, first = pool_pin()
    span = {"address": address, "fromBlock": hex(first), "toBlock": fork.FORK_BLOCK_HEX}
    try:
        return isinstance(ask(fork.local(port), "eth_getLogs", span, timeout=FIRST_READ_S), list)
    except fork.Down:
        return False


def mined(port, sent, wait_s=FIRST_READ_S, rest=time.sleep):
    """The receipt of `sent` once the fork has mined it, or {} when it has
    not in `wait_s`: a transaction that reads state for the first time waits
    on the node behind the fork, which every question about a receipt not
    there yet reaches too, so each is asked later than the last."""
    waited, step = 0, 1
    while True:
        receipt = rpc(port, "eth_getTransactionReceipt", sent)
        if receipt or waited >= wait_s:
            return receipt or {}
        rest(step)
        waited, step = waited + step, min(step * 2, 15)


class Heard:
    """What the wallet asked through the relay, in the order it asked."""

    def __init__(self):
        self.lock = threading.Lock()
        self.accounts = []
        self.reads = []
        self.sent = []
        self.methods = {}
        self.reviews = 0
        self.owed = 0

    def call(self, body):
        """One JSON-RPC request or batch, as the relay carried it; whether
        it asks for a review."""
        review = False
        for one in body if isinstance(body, list) else [body]:
            if not isinstance(one, dict) or not isinstance(one.get("method"), str):
                continue
            method, params = one["method"], one.get("params")
            params = params if isinstance(params, list) else []
            with self.lock:
                self.methods[method] = self.methods.get(method, 0) + 1
                first = params[0] if params else None
                if method in ACCOUNT_READS and isinstance(first, str) and ACCOUNT.match(first):
                    self.reads.append(first.lower())
                    if first.lower() not in self.accounts:
                        self.accounts.append(first.lower())
                if method == "eth_sendRawTransaction" and isinstance(first, str):
                    self.sent.append(first)
                review = review or method == REVIEW
        return review

    def answered(self):
        """The answer to a review's batch went back to the image."""
        with self.lock:
            self.reviews += 1

    def owes(self, more):
        """The node was asked `more` requests, or answered or was let off
        that many when below zero."""
        with self.lock:
            self.owed += more

    def waits(self):
        """Whether the wallet waits for an answer of the node."""
        with self.lock:
            return self.owed > 0

    def known(self, since):
        """How many accounts the wallet read past the first `since` reads,
        each counted once."""
        with self.lock:
            return len(set(self.reads[since:]))

    def mark(self):
        """Where the lists stand now, to read what came after."""
        with self.lock:
            return len(self.reads), len(self.sent), self.reviews


class Framed:
    """HTTP/1.1 messages one after another, each with a Content-Length, cut
    from the bytes of one side of a connection."""

    LIMIT = 1 << 22

    def __init__(self):
        self.held = b""

    def bodies(self, chunk):
        """The body of each message `chunk` makes whole."""
        self.held += chunk
        out = []
        while True:
            head, gap, rest = self.held.partition(b"\r\n\r\n")
            if not gap:
                if len(self.held) > self.LIMIT:
                    self.held = b""
                return out
            length = 0
            for line in head.split(b"\r\n")[1:]:
                name, _, value = line.partition(b":")
                if name.strip().lower() == b"content-length" and value.strip().isdigit():
                    length = int(value.strip())
            if length > self.LIMIT:
                self.held = b""
                return out
            if len(rest) < length:
                return out
            body, self.held = rest[:length], rest[length:]
            out.append(body)


class Stream(Framed):
    """The requests of one connection to the node, each heard, and in order
    whether each asked for a review."""

    def __init__(self, heard):
        super().__init__()
        self.heard, self.asked = heard, []

    def feed(self, chunk):
        for body in self.bodies(chunk):
            try:
                self.asked.append(self.heard.call(json.loads(body)))
            except ValueError:
                self.asked.append(False)
            self.heard.owes(1)

    def over(self):
        """The connection ended: what was not answered on it never will be."""
        with self.heard.lock:
            self.heard.owed -= len(self.asked)
            self.asked.clear()


class Answers(Framed):
    """The node's answers on the connection of `stream`, one to each of its
    requests in turn: the answer to a review's is heard."""

    def __init__(self, stream):
        super().__init__()
        self.stream = stream

    def feed(self, chunk):
        for _ in self.bodies(chunk):
            try:
                review = self.stream.asked.pop(0)
            except IndexError:
                continue
            self.stream.heard.owes(-1)
            if review:
                self.stream.heard.answered()


def rpc(port, method, *params):
    return fork.post(fork.local(port), method, *params)


def balance(port, account):
    """The ETH of `account` on the fork, in wei."""
    return int(rpc(port, "eth_getBalance", account, "latest"), 16)


def token_balance(port, token, account):
    """The units of `token` that `account` holds on the fork."""
    data = "0x" + BALANCE_OF + account[2:].lower().rjust(64, "0")
    answer = rpc(port, "eth_call", {"to": token, "data": data}, "latest")
    return int(answer, 16) if isinstance(answer, str) and len(answer) > 2 else 0


def head(port):
    return int(rpc(port, "eth_blockNumber"), 16)


def sent_from(port, account, since):
    """Each transaction `account` sent in the blocks after `since`, with
    whether its receipt says it ran: [(to, value, data, ran, nonce)]."""
    out, account = [], account.lower()
    for n in range(since + 1, head(port) + 1):
        block = rpc(port, "eth_getBlockByNumber", hex(n), True) or {}
        for tx in block.get("transactions") or []:
            if not isinstance(tx, dict) or str(tx.get("from", "")).lower() != account:
                continue
            receipt = rpc(port, "eth_getTransactionReceipt", tx.get("hash")) or {}
            out.append((str(tx.get("to") or "").lower(), int(tx.get("value") or "0x0", 16),
                        str(tx.get("input") or tx.get("data") or "0x"), receipt.get("status") == "0x1",
                        int(tx.get("nonce") or "0x0", 16)))
    return out


def _item(data, at):
    """(start, end) of the RLP item at `at`, and where the next begins."""
    b = data[at]
    if b < 0x80:
        return at, at + 1
    if b < 0xb8:
        return at + 1, at + 1 + b - 0x80
    if b < 0xc0:
        n = b - 0xb7
        return at + 1 + n, at + 1 + n + int.from_bytes(data[at + 1:at + 1 + n], "big")
    if b < 0xf8:
        return at + 1, at + 1 + b - 0xc0
    n = b - 0xf7
    return at + 1 + n, at + 1 + n + int.from_bytes(data[at + 1:at + 1 + n], "big")


def nonce_of(raw):
    """The nonce of a raw transaction as sent, typed or legacy, or None when
    it does not read as one."""
    try:
        data = bytes.fromhex(raw[2:] if raw.startswith("0x") else raw)
        typed = data[0] < 0x7f
        start, _ = _item(data, 1 if typed else 0)
        _, after_first = _item(data, start)
        if typed:
            start, end = _item(data, after_first)
        else:
            start, end = _item(data, start)
        return int.from_bytes(data[start:end], "big")
    except (ValueError, IndexError):
        return None


def pool_pin(text=None):
    """(address, first block) of the depth 26 pool as nonos_nox_config pins
    it (MAINNET_SHIELD_POOL), the one the wallet's Local dev chain opens."""
    text = POOL_PIN.read_text() if text is None else text
    pin = text.split("pub const MAINNET_SHIELD_POOL", 1)[1]
    address = "0x" + pin.split('hex20("', 1)[1].split('"', 1)[0]
    return address, int(pin.split("block:", 1)[1].split(",", 1)[0].strip().replace("_", ""))


def code_at(port, address):
    """Whether the fork holds code at `address`."""
    code = rpc(port, "eth_getCode", address, "latest")
    return isinstance(code, str) and len(code) > 2

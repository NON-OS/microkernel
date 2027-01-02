# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The node side of the wallet-fork row without a node or an image: the
public nodes tried in turn and the row red by name when none serves the
fork, the requests cut from the bytes the relay carries, whatever way
they are split, and what the wallet asked heard through a relay.

    python3 -I tools/wallet_e2e/test_row_node.py"""

import json
import os
import socket
import sys
import threading
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fork  # noqa: E402
import image  # noqa: E402
import row_node  # noqa: E402

ME = "0x" + "ab" * 20


class Node:
    stopped = False

    def poll(self):
        return None


def request(body):
    raw = json.dumps(body).encode()
    return b"POST / HTTP/1.1\r\nHost: x\r\nContent-Length: " + str(len(raw)).encode() + b"\r\n\r\n" + raw


class Behind:
    """What stands for the public nodes in the tests of fork_from."""
    url = "http://127.0.0.1:1"

    def said(self):
        return "a.example: too many requests"


class ForkFrom(unittest.TestCase):
    def setUp(self):
        self.stopped = []
        self.real_stop, fork.stop = fork.stop, self.stopped.append

    def tearDown(self):
        fork.stop = self.real_stop

    def refused(self, start=lambda url, port: (Node(), None), code="0x6080", logs=(), unfit=None):
        def ask(to, method, *a, **k):
            got = list(logs) if method == "eth_getLogs" and logs is not None else code
            if isinstance(got, Exception):
                raise got
            return got
        try:
            row_node.fork_from(Behind(), 8555, start, ask, unfit or (lambda port: None))
        except row_node.NoNode as e:
            return str(e)
        return None

    def test_a_fork_counts_once_all_the_cases_read_is_there(self):
        self.assertIsNone(self.refused())
        self.assertEqual(self.stopped, [])

    def test_each_thing_missing_stops_it_and_is_said_with_the_nodes(self):
        def down(port):
            raise fork.Down("eth_call: pruned history unavailable")
        for say, how in (("no code for the NOX contract", {"code": "0x"}),
                         ("no logs of the pool", {"logs": None}),
                         ("eth_getCode: no answer", {"code": fork.Down("eth_getCode: no answer")}),
                         ("the holder is short", {"unfit": lambda port: "the holder is short"}),
                         ("pruned history", {"unfit": down})):
            self.stopped.clear()
            why = self.refused(**how)
            self.assertIn("no public mainnet node served the fork", why)
            self.assertIn(say, why)
            self.assertIn("a.example: too many requests", why)
            self.assertEqual(len(self.stopped), 1, say)

    def test_anvil_not_up_is_said(self):
        why = self.refused(start=lambda url, port: (None, "anvil not found"))
        self.assertIn("anvil not found", why)
        self.assertEqual(self.stopped, [])


class Mined(unittest.TestCase):
    def test_a_receipt_is_waited_for_and_none_in_time_is_none(self):
        answers = [None, None, {"status": "0x1"}]
        rested = []
        real, row_node.rpc = row_node.rpc, lambda *a: answers.pop(0) if answers else None
        try:
            self.assertEqual(row_node.mined(1, "0xab", 5, rested.append), {"status": "0x1"})
            self.assertEqual(row_node.mined(1, "0xab", 3, rested.append), {})
        finally:
            row_node.rpc = real
        self.assertEqual(rested, [1, 2] * 2)


class Streams(unittest.TestCase):
    def test_requests_split_anyhow_are_each_heard_once(self):
        calls = [{"method": "eth_getBalance", "params": [ME.upper().replace("0X", "0x"), "latest"]},
                 [{"method": "eth_chainId"}, {"method": "eth_getTransactionCount", "params": [ME, "pending"]}],
                 {"method": "eth_sendRawTransaction", "params": ["0x02f8"]}]
        raw = b"".join(request(c) for c in calls)
        for size in (1, 7, 64, len(raw)):
            heard = row_node.Heard()
            s = row_node.Stream(heard)
            for i in range(0, len(raw), size):
                s.feed(raw[i:i + size])
            self.assertEqual(heard.accounts, [ME])
            self.assertEqual(heard.sent, ["0x02f8"])
            self.assertEqual(heard.methods["eth_chainId"], 1)

    def test_what_is_not_a_request_is_passed_over(self):
        heard = row_node.Heard()
        s = row_node.Stream(heard)
        s.feed(b"POST / HTTP/1.1\r\nContent-Length: 5\r\n\r\n\x00nope")
        s.feed(request({"method": "eth_getBalance", "params": ["0x12", "latest"]}))
        s.feed(request(["x", {"params": 3}]))
        self.assertEqual((heard.accounts, heard.sent), ([], []))
        self.assertEqual(heard.methods, {"eth_getBalance": 1})


def rlp_int(n):
    if n == 0:
        return b"\x80"
    b = n.to_bytes((n.bit_length() + 7) // 8, "big")
    return b if len(b) == 1 and b[0] < 0x80 else bytes([0x80 + len(b)]) + b


def rlp_list(items):
    payload = b"".join(items)
    if len(payload) < 56:
        return bytes([0xc0 + len(payload)]) + payload
    size = len(payload).to_bytes((len(payload).bit_length() + 7) // 8, "big")
    return bytes([0xf7 + len(size)]) + size + payload


class Nonces(unittest.TestCase):
    def test_the_nonce_of_a_raw_payment_typed_or_legacy(self):
        to, sig = b"\x94" + b"\x11" * 20, [b"\xa0" + b"\x22" * 32, b"\xa0" + b"\x33" * 32]
        typed = b"\x02" + rlp_list([rlp_int(31337), rlp_int(3), rlp_int(10**9), rlp_int(2 * 10**9),
                                     rlp_int(21000), to, rlp_int(10**15), b"\x80", b"\xc0",
                                     rlp_int(1), *sig])
        self.assertEqual(row_node.nonce_of("0x" + typed.hex()), 3, "past the chain id")
        legacy = rlp_list([rlp_int(300), rlp_int(10**9), rlp_int(21000), to, rlp_int(1), b"\x80",
                           rlp_int(27), *sig])
        self.assertEqual(row_node.nonce_of("0x" + legacy.hex()), 300)
        self.assertEqual(row_node.nonce_of("0x" + rlp_list([rlp_int(0), b"\x80"]).hex()), 0)
        self.assertIsNone(row_node.nonce_of("0x02f8"))
        self.assertIsNone(row_node.nonce_of("not hex"))


class Reviews(unittest.TestCase):
    def test_an_answer_counts_for_a_review_only_when_it_answers_one(self):
        heard = row_node.Heard()
        asked = row_node.Stream(heard)
        answers = row_node.Answers(asked)
        asked.feed(request({"method": "eth_getBalance", "params": [ME, "latest"]}))
        asked.feed(request([{"method": "eth_chainId"}, {"method": row_node.REVIEW}]))
        answer = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n[]"
        answers.feed(answer)
        self.assertEqual(heard.mark()[2], 0, "the balance's answer is no review's")
        answers.feed(answer[:9])
        self.assertEqual(heard.mark()[2], 0, "not yet whole")
        answers.feed(answer[9:])
        self.assertEqual(heard.mark()[2], 1)
        answers.feed(answer)
        self.assertEqual(heard.mark()[2], 1, "an answer to nothing asked counts for nothing")

    def test_the_node_owes_an_answer_until_it_came_or_the_connection_ended(self):
        heard = row_node.Heard()
        asked = row_node.Stream(heard)
        answers = row_node.Answers(asked)
        ask = request({"method": "eth_getBalance", "params": [ME, "latest"]})
        asked.feed(ask + ask)
        answers.feed(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n[]")
        self.assertTrue(heard.waits(), "one of the two came")
        asked.over()
        asked.over()
        self.assertEqual(heard.owed, 0, "let off once")


class ThroughTheRelay(unittest.TestCase):
    def test_the_relay_hears_what_the_image_asks_and_carries_it(self):
        with socket.socket() as s:
            s.bind(("127.0.0.1", 0))
            front = s.getsockname()[1]
        back = socket.create_server(("127.0.0.1", 0))
        got = []

        def serve():
            peer, _ = back.accept()
            with peer:
                while data := peer.recv(4096):
                    got.append(data)
                    if b"latest" in b"".join(got):
                        peer.sendall(b"ok")

        threading.Thread(target=serve, daemon=True).start()
        heard = row_node.Heard()
        relay = image.Relay(front, back.getsockname()[1], heard)
        try:
            body = request({"method": "eth_getBalance", "params": [ME, "latest"]})
            with socket.create_connection(("127.0.0.1", front), timeout=5) as c:
                c.sendall(body)
                self.assertEqual(c.recv(16), b"ok")
            self.assertEqual(b"".join(got), body)
            self.assertEqual(heard.accounts, [ME])
            self.assertEqual(heard.mark()[2], 0, "no review was asked")
        finally:
            relay.close()
            back.close()


if __name__ == "__main__":
    unittest.main()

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


class ForkFrom(unittest.TestCase):
    def setUp(self):
        self.stopped = []
        self.real_stop, fork.stop = fork.stop, self.stopped.append

    def tearDown(self):
        fork.stop = self.real_stop

    def test_the_first_node_that_serves_the_fork_is_taken(self):
        nodes = {"https://a.example": (None, "anvil exited (1) before it answered"),
                 "https://b.example": (Node(), None), "https://c.example": (Node(), None)}
        answers = {"https://b.example": "0x", "https://c.example": "0x6080"}
        tried = []

        def start(url, port):
            tried.append(url)
            self.url = url
            return nodes[url]

        node, url = row_node.fork_from(list(nodes), 8555, start, 
                                       lambda to, method, *a, **k: [] if method == "eth_getLogs"
                                       else answers[self.url])
        self.assertEqual(url, "https://c.example")
        self.assertEqual(tried, list(nodes))
        self.assertEqual(len(self.stopped), 1, "the node that served no code is stopped")

    def test_none_answering_is_red_with_each_node_and_why(self):
        def ask(*a, **k):
            raise fork.Down("eth_getCode: the node did not answer (TimeoutError)")

        with self.assertRaises(row_node.NoNode) as e:
            row_node.fork_from(["https://a.example/k", "https://b.example"], 8555,
                               lambda url, port: (Node(), None), ask)
        said = str(e.exception)
        self.assertIn("no public mainnet node served the fork", said)
        self.assertIn("a.example: eth_getCode", said)
        self.assertIn("b.example: eth_getCode", said)
        self.assertNotIn("/k", said, "a node is named by its host")

    def test_no_nodes_is_red_too(self):
        with self.assertRaises(row_node.NoNode):
            row_node.fork_from([], 8555, lambda *a: (Node(), None), lambda *a, **k: "0x60")


    def test_a_node_that_serves_no_logs_of_the_pool_is_passed_over(self):
        def ask(to, method, *a, **k):
            if method != "eth_getLogs":
                return "0x6080"
            if self.url == "https://a.example":
                raise fork.Down("eth_getLogs: up to a 10 block range")
            self.assertEqual(int(a[0]["fromBlock"], 16), row_node.pool_pin()[1])
            return []

        def start(url, port):
            self.url = url
            return Node(), None

        urls = ["https://a.example", "https://b.example"]
        self.assertEqual(row_node.fork_from(urls, 8555, start, ask)[1], urls[1])
        with self.assertRaisesRegex(row_node.NoNode, "a.example: it serves no logs of the pool"):
            row_node.fork_from(urls[:1], 8555, start, ask)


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
        finally:
            relay.close()
            back.close()


if __name__ == "__main__":
    unittest.main()

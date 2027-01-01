# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The parts of image.py that run without an image or anvil: the relay the
image dials (passing, slowed, down), the screendump asked of a monitor
that answers as QEMU's does, and a step for every case.

    python3 -I tools/wallet_e2e/test_image.py"""

import json
import os
import socket
import sys
import tempfile
import threading
import time
import re
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cases  # noqa: E402
import image  # noqa: E402
import image_steps  # noqa: E402


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def echo_server(port):
    server = socket.create_server(("127.0.0.1", port))

    def serve():
        while True:
            try:
                peer, _ = server.accept()
            except OSError:
                return
            with peer:
                while data := peer.recv(1024):
                    peer.sendall(data)

    threading.Thread(target=serve, daemon=True).start()
    return server


def ask(port, data=b"ping"):
    with socket.create_connection(("127.0.0.1", port), timeout=5) as s:
        s.sendall(data)
        return s.recv(1024)


class Relay(unittest.TestCase):
    def setUp(self):
        self.front, back = free_port(), free_port()
        self.node = echo_server(back)
        self.relay = image.Relay(self.front, back)

    def tearDown(self):
        self.relay.close()
        self.node.close()

    def test_passes_what_the_node_says(self):
        self.assertEqual(ask(self.front), b"ping")

    def test_slowed_it_holds_each_chunk(self):
        self.relay.delay = 0.3
        began = time.monotonic()
        self.assertEqual(ask(self.front), b"ping")
        self.assertGreaterEqual(time.monotonic() - began, 0.6, "both ways held")

    def test_a_node_that_ends_its_answer_ends_it_at_the_image_too(self):
        back = free_port()
        node = socket.create_server((socket.gethostbyname("localhost"), back))
        threading.Thread(target=lambda: _answer_and_close(node), daemon=True).start()
        relay = image.Relay(free_port(), back)
        try:
            with socket.create_connection(relay.server.getsockname()[:2], timeout=5) as s:
                s.sendall(b"ping")
                got = b""
                while chunk := s.recv(1024):
                    got += chunk
                self.assertEqual(got, b"pong", "the answer, then the end, within the timeout")
        finally:
            relay.close()
            node.close()

    def test_down_it_answers_nothing(self):
        self.relay.up = False
        with socket.create_connection(("127.0.0.1", self.front), timeout=5) as s:
            s.sendall(b"ping")
            try:
                got = s.recv(1024)
            except ConnectionResetError:
                got = b""
            self.assertEqual(got, b"", "closed or reset, without an answer")


class Screendump(unittest.TestCase):
    def test_asks_qemu_for_a_png_of_the_window(self):
        with tempfile.TemporaryDirectory() as d:
            path, asked = os.path.join(d, "qmp.sock"), []
            server = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            server.bind(path)
            server.listen(1)

            def monitor():
                peer, _ = server.accept()
                with peer, peer.makefile("rwb") as stream:
                    stream.write(b'{"QMP": {"version": {}}}\n')
                    stream.flush()
                    for _ in range(2):
                        asked.append(json.loads(stream.readline()))
                        stream.write(b'{"event": "X"}\n{"return": {}}\n')
                        stream.flush()

            threading.Thread(target=monitor, daemon=True).start()
            image.screendump(path, "/out/01.png")
            server.close()
        self.assertEqual(asked[0], {"execute": "qmp_capabilities"})
        self.assertEqual(asked[1], {"execute": "screendump",
                                    "arguments": {"filename": "/out/01.png", "format": "png"}})


class Steps(unittest.TestCase):
    def test_every_case_has_its_steps_and_no_step_is_left_over(self):
        named = {c["case"] for c in cases.CASES}
        self.assertEqual(named, set(image_steps.STEPS))
        for step in image_steps.STEPS.values():
            self.assertTrue(step["do"] and step["expect"])

    def test_every_label_a_step_names_is_one_the_wallet_draws(self):
        # A label in “ ” is what a person looks for on the screen: each
        # one is a string of the wallet's own source, word for word.
        root = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../userland/capsule_wallet_nonos/src")
        drawn = "".join(open(os.path.join(d, f)).read() for d, _, fs in os.walk(root) for f in fs if f.endswith(".rs"))
        named = [m for step in image_steps.STEPS.values() for m in re.findall("\u201c([^\u201d]+)\u201d", step["do"])]
        self.assertGreaterEqual(len(named), 4)
        for label in named:
            self.assertIn(f'"{label}"', drawn, label)


def _answer_and_close(server):
    peer, _ = server.accept()
    with peer:
        peer.recv(16)
        peer.sendall(b"pong")


if __name__ == "__main__":
    unittest.main()

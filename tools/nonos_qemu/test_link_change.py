# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The link changes of a timed capture: what the options take, the QMP
commands sent and when, the record written, and a run that ends early."""

from contextlib import redirect_stderr
from io import StringIO
import json
import os
import socket
import sys
import tempfile
import threading
import unittest
from unittest.mock import patch

from nonos_qemu.capture import Capture
from nonos_qemu.link_change import after_path, links_path, parse
from nonos_qemu.machine import ingress_path
from nonos_qemu.options import parse as parse_options


class FakeMonitor:
    """A QMP socket that greets each client, answers every command, and keeps
    them, refusing set_link when told to."""

    def __init__(self, path, refuse_link=False):
        self.commands, self.refuse_link = [], refuse_link
        self.server = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.server.bind(path)
        self.server.listen()
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        while True:
            try:
                conn, _ = self.server.accept()
            except OSError:
                return
            with conn, conn.makefile("rwb") as stream:
                stream.write(b'{"QMP": {"version": {}}}\n')
                stream.flush()
                for line in stream:
                    command = json.loads(line)
                    self.commands.append(command)
                    refused = self.refuse_link and command["execute"] == "set_link"
                    stream.write(b'{"error": {"class": "DeviceNotFound"}}\n' if refused
                                 else b'{"event": "NIC_RX_FILTER_CHANGED"}\n{"return": {}}\n')
                    stream.flush()


class Parse(unittest.TestCase):
    def test_changes_in_order(self):
        self.assertEqual(parse(["10:5", "30:1"], 60), [(10, False), (15, True), (30, False), (31, True)])

    def test_refused(self):
        for specs in (["10"], ["0:5"], ["10:0"], ["x:5"], ["-1:5"], ["10:5", "12:1"], ["10:5", "15:1"],
                      ["50:10"], ["55:10"]):
            with self.subTest(specs=specs), self.assertRaises(ValueError):
                parse(specs, 60)


class Options(unittest.TestCase):
    base = ["qemu", "--headless", "--timeout", "600", "--expect", "ready", "--capture", "egress.pcap"]

    def test_needs_a_timed_capture(self):
        for extra in (["--link-down", "10:5"], ["--capture-seconds", "20", "--link-down", "15:5"]):
            with self.subTest(extra=extra), patch.object(sys, "argv", self.base + extra), \
                    redirect_stderr(StringIO()), self.assertRaises(SystemExit) as refused:
                parse_options("boot", "target")
            self.assertEqual(refused.exception.code, 2)

    def test_taken(self):
        argv = self.base + ["--capture-seconds", "60", "--link-down", "10:5"]
        with patch.object(sys, "argv", argv):
            self.assertEqual(parse_options("boot", "target").link_events, [(10, False), (15, True)])


class Ticks(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.qmp = os.path.join(self.dir.name, "qmp.sock")
        self.pcap = os.path.join(self.dir.name, "egress.pcap")
        self.now = [100.0]

    def capture(self, events):
        return Capture(self.qmp, self.pcap, 60, events, clock=lambda: self.now[0])

    def links(self, monitor):
        return [c["arguments"]["up"] for c in monitor.commands if c["execute"] == "set_link"]

    def test_changes_made_when_due_and_recorded(self):
        monitor = FakeMonitor(self.qmp)
        capture = self.capture(parse(["10:5"], 60))
        capture.start()
        for at, made in ((9, []), (11, [False]), (14, [False]), (16, [False, True])):
            self.now[0] = 100.0 + at
            capture.tick()
            self.assertEqual(self.links(monitor), made)
        self.assertTrue(capture.complete())
        record = json.loads(open(links_path(self.pcap)).read())
        self.assertEqual(record["format"], "nonos-link-changes/1")
        self.assertEqual([(c["offset"], c["up"]) for c in record["changes"]], [(11, False), (16, True)])
        self.assertEqual(record["changes"][1]["egress"], "egress-up1.pcap")
        self.assertTrue(all(c["execute"] != "set_link" or c["arguments"]["name"] == "net0"
                            for c in monitor.commands))

    def test_return_captured_while_down(self):
        monitor = FakeMonitor(self.qmp)
        capture = self.capture(parse(["10:5"], 60))
        capture.start()
        self.now[0] = 116.0
        capture.tick()
        steps = [(c["execute"], c.get("arguments", {}).get("file"), c.get("arguments", {}).get("up"))
                 for c in monitor.commands if c["execute"] != "qmp_capabilities"][2:]
        after = after_path(self.pcap, 1)
        self.assertEqual(steps, [("set_link", None, False), ("object-add", after, None),
                                 ("object-add", ingress_path(after), None), ("set_link", None, True)])

    def test_unmade_change_leaves_it_incomplete(self):
        FakeMonitor(self.qmp)
        capture = self.capture(parse(["10:40"], 60))
        capture.start()
        self.now[0] = 120.0
        capture.tick()
        self.assertFalse(capture.complete())

    def test_refused_change_raises(self):
        FakeMonitor(self.qmp, refuse_link=True)
        capture = self.capture(parse(["10:5"], 60))
        capture.start()
        self.now[0] = 111.0
        with self.assertRaises(ValueError):
            capture.tick()

    def test_old_outputs_refused(self):
        FakeMonitor(self.qmp)
        for old in (links_path(self.pcap), after_path(self.pcap, 2), ingress_path(after_path(self.pcap, 1))):
            with self.subTest(old=old):
                open(old, "w").close()
                with self.assertRaises(ValueError):
                    self.capture(parse(["10:5", "20:5"], 60)).start()
                os.remove(old)

    def test_no_changes_no_record(self):
        monitor = FakeMonitor(self.qmp)
        capture = Capture(self.qmp, self.pcap, 60, clock=lambda: self.now[0])
        capture.start()
        capture.tick()
        self.assertTrue(capture.complete())
        self.assertFalse(os.path.exists(links_path(self.pcap)))
        self.assertEqual(self.links(monitor), [])


if __name__ == "__main__":
    unittest.main()

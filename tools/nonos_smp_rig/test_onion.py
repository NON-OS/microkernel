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
"""The rig behind an onion service (onion.py): the pin is the one of
fetch_pins.sh and the bundle is held to it; the onion key is made new by
Tor and never handed back or written; the descriptor is published once
every upload is answered, or once a minute has gone by since one was
taken, and none taken says what the directories did; a bootstrap that stops says Tor cannot be
reached; and the address a guest is given names the whole 56-letter
service id."""

import hashlib
import io
import socket
import sys
import tarfile
import tempfile
import threading
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_smp_rig import onion  # noqa: E402

SID = "wunmuwx3t6v4x4ktqzuecvwp2gm5blk3exvtqmcqvsw6ombltyr2baid"
FP = "FXlPZhKdq5dy3Wu7anf7ukF1AQSytwePHt8tby8Cyzw="


class Clock:
    def __init__(self):
        self.t = 0.0

    def time(self):
        return self.t

    def sleep(self, s):
        self.t += s


class Ctl:
    """A control port that answers from a script."""

    def __init__(self, replies=None, events=(), clock=None):
        self.replies, self.events, self.sent, self.clock = dict(replies or {}), list(events), [], clock

    def call(self, cmd):
        self.sent.append(cmd)
        for head, reply in self.replies.items():
            if cmd.startswith(head):
                return reply() if callable(reply) else reply
        return ["250 OK"]

    def event(self, secs):
        if self.events:
            return self.events.pop(0)
        if self.clock:
            self.clock.sleep(secs)
        return None


class Tor:
    returncode = None

    def poll(self):
        return None


def bundle(files):
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w:gz") as t:
        for name, body in files.items():
            info = tarfile.TarInfo(name)
            info.size = len(body)
            t.addfile(info, io.BytesIO(body))
    return raw.getvalue()


class Pin(unittest.TestCase):
    def test_the_pin_is_that_of_fetch_pins(self):
        name, sha, url = onion.pin()
        script = onion.PINS.read_text()
        self.assertIn(f"tor={name}\n", script)
        self.assertIn(f"tor_sha={sha}\n", script)
        self.assertTrue(url.startswith("https://dist.torproject.org/") and url.endswith("/" + name), url)

    def test_a_script_that_no_longer_names_it_is_refused(self):
        with self.assertRaisesRegex(ValueError, "no longer names the Tor bundle"):
            onion.pin("tor=x.tar.gz\n")


class Fetch(unittest.TestCase):
    def pinned(self, body):
        return mock.patch.object(onion, "pin", return_value=("b.tar.gz", hashlib.sha256(body).hexdigest(),
                                                             "https://dist.torproject.org/x/b.tar.gz"))

    def test_the_bundle_held_to_its_pin_gives_its_tor_alone(self):
        body = bundle({"tor/tor": b"#!tor", "tor/libssl.so.3": b"lib", "docs/README": b"no"})
        cache, asked = Path(tempfile.mkdtemp()), []
        with self.pinned(body):
            at = onion.fetched(cache, lambda url: asked.append(url) or body)
            again = onion.fetched(cache, lambda url: self.fail("asked again"))
        self.assertEqual((at.read_bytes(), at, len(asked)), (b"#!tor", again, 1))
        self.assertFalse(list(cache.rglob("docs")), "only the tor folder of the bundle is kept")
        self.assertFalse(list(cache.rglob("*.tar.gz")), "the bundle itself is not kept")

    def test_other_bytes_are_refused_and_nothing_is_kept(self):
        cache = Path(tempfile.mkdtemp())
        with self.pinned(b"the pinned bytes"):
            with self.assertRaisesRegex(ValueError, "nothing kept"):
                onion.fetched(cache, lambda url: b"other bytes")
        self.assertEqual(list(cache.iterdir()), [])


class Key(unittest.TestCase):
    def test_tor_is_run_with_no_onion_service_of_its_own_and_on_127_0_0_1_alone(self):
        rc = onion.torrc("/r/tor")
        self.assertNotIn("HiddenService", rc)
        for line in rc.splitlines():
            if line.split(" ")[0] in ("SocksPort", "ControlPort"):
                self.assertTrue(line.split(" ")[1].startswith("127.0.0.1:"), line)

    def test_the_service_is_made_new_and_its_key_kept_by_tor_alone(self):
        ctl = Ctl({"ADD_ONION": [f"250-ServiceID={SID}", "250 OK"]})
        self.assertEqual(onion.add_onion(ctl, 15223), SID)
        self.assertEqual(ctl.sent, ["SETEVENTS HS_DESC",
                                    "ADD_ONION NEW:ED25519-V3 Flags=DiscardPK,Detach Port=5223,127.0.0.1:15223"])

    def test_a_key_handed_back_is_refused(self):
        ctl = Ctl({"ADD_ONION": [f"250-ServiceID={SID}", "250-PrivateKey=ED25519-V3:abc", "250 OK"]})
        with self.assertRaisesRegex(ValueError, "never to leave Tor"):
            onion.add_onion(ctl, 15223)

    def test_a_service_id_that_is_not_v3_is_refused(self):
        ctl = Ctl({"ADD_ONION": ["250-ServiceID=abc", "250 OK"]})
        with self.assertRaisesRegex(onion.Unreachable, "no v3 service id"):
            onion.add_onion(ctl, 15223)


class Bootstrap(unittest.TestCase):
    def test_seconds_until_done(self):
        clock, n = Clock(), iter([10, 50, 100])
        ctl = Ctl({"GETINFO status/bootstrap-phase":
                   lambda: [f'250-status/bootstrap-phase=NOTICE BOOTSTRAP PROGRESS={next(n)} TAG=x SUMMARY="s"',
                            "250 OK"]})
        self.assertEqual(onion.bootstrapped(ctl, Tor(), clock=clock), 4)

    def test_a_bootstrap_that_stops_says_tor_cannot_be_reached(self):
        ctl = Ctl({"GETINFO status/bootstrap-phase":
                   ['250-status/bootstrap-phase=NOTICE BOOTSTRAP PROGRESS=14 TAG=handshake '
                    'SUMMARY="Handshaking with a relay"', "250 OK"]})
        with self.assertRaisesRegex(onion.Unreachable, r"^Tor cannot be reached from this machine: its bootstrap "
                                    r"stopped at 14% \(Handshaking with a relay\) in 300 s$"):
            onion.bootstrapped(ctl, Tor(), clock=Clock())

    def test_tor_that_ends_is_said(self):
        tor = Tor()
        tor.poll, tor.returncode = (lambda: 1), 1
        with self.assertRaisesRegex(onion.Unreachable, "Tor ended with 1"):
            onion.bootstrapped(Ctl(), tor, clock=Clock())


def ev(what, sid, hsdir, more=""):
    return f"650 HS_DESC {what} {sid} UNKNOWN ${hsdir}{more}"


class Descriptor(unittest.TestCase):
    def test_published_once_every_upload_is_answered(self):
        clock = Clock()
        ctl = Ctl(events=[ev("UPLOAD", SID, "A", " ID HSDIR_INDEX=1"), ev("UPLOAD", SID, "B", " ID HSDIR_INDEX=2"),
                          ev("UPLOADED", SID, "A"), ev("UPLOADED", "x" * 56, "B")], clock=clock)
        # One taken, the other asked and answered only for another service:
        # done once SETTLE_S has gone by since the first was taken.
        self.assertEqual(onion.published(ctl, SID, clock=clock), onion.SETTLE_S)
        ctl = Ctl(events=[ev("UPLOAD", SID, "A"), ev("UPLOAD", SID, "B"), ev("UPLOADED", SID, "A"),
                          ev("UPLOADED", "y" * 56, "B"), ev("FAILED", SID, "B", " REASON=UPLOAD_REJECTED")])
        self.assertEqual(onion.published(ctl, SID, clock=Clock()), 0)

    def test_none_taken_says_why(self):
        clock = Clock()
        ctl = Ctl(events=[ev("UPLOAD", SID, "A"), ev("FAILED", SID, "A", " REASON=UPLOAD_REJECTED")], clock=clock)
        with self.assertRaisesRegex(onion.Unreachable, r"^no hidden-service directory took the descriptor of the "
                                    r"rig in 300 s; 1 uploads to 1 directories, 1 refused, 0 never answered "
                                    r"\(REASON=UPLOAD_REJECTED\)$"):
            onion.published(ctl, SID, clock=clock)

    def test_uploads_never_answered_are_counted_not_called_refused(self):
        clock = Clock()
        ctl = Ctl(events=[ev("UPLOAD", SID, "A"), ev("UPLOAD", SID, "B"), ev("UPLOAD", SID, "A"),
                          ev("FAILED", SID, "B", " REASON=UPLOAD_REJECTED")], clock=clock)
        with self.assertRaisesRegex(onion.Unreachable, r"; 3 uploads to 2 directories, 1 refused, 2 never "
                                    r"answered \(REASON=UPLOAD_REJECTED\)$"):
            onion.published(ctl, SID, clock=clock)
        self.assertEqual(clock.t, 300)

    def test_no_upload_at_all_is_said(self):
        clock = Clock()
        with self.assertRaisesRegex(onion.Unreachable, "in 300 s; Tor asked no directory to take it$"):
            onion.published(Ctl(clock=clock), SID, clock=clock)

    def test_one_taken_with_others_silent_is_published_after_the_settle(self):
        clock = Clock()
        ctl = Ctl(events=[ev("UPLOAD", SID, "A"), ev("UPLOAD", SID, "B"), ev("UPLOADED", SID, "A")], clock=clock)
        self.assertEqual(onion.published(ctl, SID, clock=clock), onion.SETTLE_S)

    def test_the_settle_runs_from_the_first_taken_not_the_last(self):
        clock = Clock()
        timed = [(0, ev("UPLOAD", SID, "A")), (0, ev("UPLOAD", SID, "B")), (0, ev("UPLOAD", SID, "C")),
                 (10, ev("UPLOADED", SID, "A")), (40, ev("UPLOADED", SID, "B"))]

        class Late(Ctl):
            def event(self, secs):
                if timed and timed[0][0] <= secs:
                    wait, line = timed.pop(0)
                    clock.sleep(wait)
                    return line
                clock.sleep(secs)
                return None
        self.assertEqual(onion.published(Late(clock=clock), SID, clock=clock), 10 + onion.SETTLE_S)

    def test_every_answer_in_ends_at_once(self):
        clock = Clock()
        ctl = Ctl(events=[ev("UPLOAD", SID, "A"), ev("UPLOAD", SID, "B"), ev("UPLOADED", SID, "A"),
                          ev("UPLOADED", SID, "B")], clock=clock)
        self.assertEqual(onion.published(ctl, SID, clock=clock), 0)


class Warnings(unittest.TestCase):
    def test_the_last_warnings_of_the_log_are_said_and_notices_are_not(self):
        folder = Path(tempfile.mkdtemp())
        (folder / "tor.log").write_text("".join(
            f"Dec 30 09:00:0{i}.000 [{'warn' if i % 2 else 'notice'}] line {i}\n" for i in range(9)))
        self.assertEqual(onion.warnings(folder, 2), "; Tor warned: line 5 | line 7")
        self.assertEqual(onion.warnings(Path(tempfile.mkdtemp())), "")

    def test_a_set_up_that_does_not_come_up_carries_them(self):
        folder = Path(tempfile.mkdtemp())
        r = onion.Rig("smp-server", "tor", folder, 15223, clock=Clock())
        ctl = Ctl({"GETINFO status/bootstrap-phase": ['250-x PROGRESS=3 SUMMARY="Connecting"', "250 OK"]})
        (folder / "tor").mkdir()
        (folder / "tor/tor.log").write_text("Dec 30 [warn] Our clock is 2 hours behind the time published\n")
        with mock.patch.object(onion, "start_tor", return_value=Tor()), \
                mock.patch.object(onion, "Control", return_value=ctl):
            with self.assertRaisesRegex(onion.Unreachable, r"stopped at 3% \(Connecting\) in 300 s; Tor warned: "
                                        r"Our clock is 2 hours behind"):
                r.up(None, None)


class Socks(unittest.TestCase):
    def serve(self, codes):
        lsn = socket.socket()
        lsn.bind(("127.0.0.1", 0))
        lsn.listen()
        asked = []

        def run():
            for code in codes:
                c, _ = lsn.accept()
                c.recv(3)
                c.sendall(b"\x05\x00")
                head = c.recv(5)
                asked.append(c.recv(head[4] + 2))
                c.sendall(bytes([5, code, 0, 1, 0, 0, 0, 0, 0, 0]))
                c.close()
        threading.Thread(target=run, daemon=True).start()
        return lsn.getsockname()[1], asked

    def test_the_first_stream_is_retried_until_it_opens_and_names_the_whole_onion(self):
        port, asked = self.serve([4, 0])
        took = onion.first_connection(port, SID + ".onion", clock=Clock())
        self.assertEqual(took, 3)
        self.assertEqual(asked[-1], (SID + ".onion").encode() + b"\x14\x67")

    def test_a_service_never_reached_says_its_last_reply(self):
        port, _ = self.serve([4] * 200)
        with self.assertRaisesRegex(onion.Unreachable, r"published but not reached through Tor in 300 s "
                                    r"\(last SOCKS reply 4\)"):
            onion.first_connection(port, SID + ".onion", clock=Clock())


class Control(unittest.TestCase):
    def test_the_cookie_authenticates_and_events_wait_for_event(self):
        folder = Path(tempfile.mkdtemp())
        lsn = socket.socket()
        lsn.bind(("127.0.0.1", 0))
        lsn.listen()
        (folder / "cookie").write_bytes(b"\x01\xab")
        (folder / "control").write_text(f"PORT=127.0.0.1:{lsn.getsockname()[1]}\n")
        got = []

        def run():
            c, _ = lsn.accept()
            f = c.makefile("rb")
            got.append(f.readline())
            c.sendall(b"250 OK\r\n")
            got.append(f.readline())
            c.sendall(b"650 HS_DESC UPLOAD x\r\n250-net/listeners/socks=\"127.0.0.1:9\"\r\n250 OK\r\n")
            f.readline()
        threading.Thread(target=run, daemon=True).start()
        ctl = onion.Control(folder)
        self.assertEqual(onion.socks_port(ctl), 9)
        self.assertEqual(got, [b"AUTHENTICATE 01ab\r\n", b"GETINFO net/listeners/socks\r\n"])
        self.assertEqual(ctl.event(1), "650 HS_DESC UPLOAD x")


class Address(unittest.TestCase):
    def test_the_guest_is_given_the_whole_onion_and_the_walk_its_times(self):
        folder = Path(tempfile.mkdtemp())
        r = onion.Rig("smp-server", "tor", folder, 15223, clock=Clock())
        ctl = Ctl({"GETINFO status/bootstrap-phase": ["250-x PROGRESS=100 SUMMARY=\"Done\"", "250 OK"],
                   "ADD_ONION": [f"250-ServiceID={SID}", "250 OK"],
                   "GETINFO net/listeners/socks": ['250-net/listeners/socks="127.0.0.1:9"', "250 OK"]},
                  events=[ev("UPLOAD", SID, "A"), ev("UPLOADED", SID, "A")])
        asked = []

        def set_up(program, smp_dir, listen, host, at):
            asked.append((program, listen, host, at))
            return f"smp://{FP}@{host}:{at}"

        with mock.patch.object(onion, "start_tor", return_value=Tor()), \
                mock.patch.object(onion, "Control", return_value=ctl), \
                mock.patch.object(onion, "first_connection", return_value=7.5):
            given = r.up(set_up, lambda program, smp_dir, log: Tor())
        self.assertEqual(given, f"smp://{FP}@{SID}.onion:5223")
        self.assertEqual(len(given.split("@")[1].split(":")[0]), 62)
        self.assertEqual(asked, [("smp-server", 15223, "127.0.0.1", 5223)])
        self.assertEqual(onion.times(r.took),
                         "the rig over Tor: bootstrap 0.0 s, descriptor 0.0 s, first connection 7.5 s")
        self.assertFalse([p for p in folder.rglob("*") if "key" in p.name.lower()])


if __name__ == "__main__":
    unittest.main()

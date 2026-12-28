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
"""The rig's SMP server: fetched once and held to its pin, set up in its
own folder on one port, the address it gives the guests its own
fingerprint; and the WebSocket frames the pair check sends as RFC 6455
has them."""

import hashlib
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

import nonos_smp_rig as rig  # noqa: E402
from nonos_smp_rig import pair  # noqa: E402

BODY = b"a server program"
INI = "[TRANSPORT]\nhost = 10.0.2.102\nport = 5223,443\nlog_tls_errors = off\n"
FP = "FXlPZhKdq5dy3Wu7anf7ukF1AQSytwePHt8tby8Cyzw="


def pinned(body=BODY):
    return mock.patch.multiple(rig, SHA256=hashlib.sha256(body).hexdigest(), SIZE=len(body))


class Release:
    def __init__(self, body):
        self.body, self.asked = body, 0

    def __call__(self, url):
        self.asked += 1
        assert url == rig.URL
        return self.body


class Fetch(unittest.TestCase):
    def test_the_release_is_kept_and_not_asked_again(self):
        cache = Path(tempfile.mkdtemp())
        with pinned():
            release = Release(BODY)
            at = rig.fetched(cache, release)
            self.assertEqual((at.read_bytes(), release.asked), (BODY, 1))
            self.assertTrue(at.stat().st_mode & 0o100)
            self.assertEqual(rig.fetched(cache, release), at)
            self.assertEqual(release.asked, 1)

    def test_a_kept_file_changed_is_fetched_again(self):
        cache = Path(tempfile.mkdtemp())
        with pinned():
            at = rig.fetched(cache, Release(BODY))
            at.write_bytes(b"changed")
            release = Release(BODY)
            self.assertEqual(rig.fetched(cache, release).read_bytes(), BODY)
            self.assertEqual(release.asked, 1)

    def test_a_release_not_its_pin_is_refused_and_nothing_kept(self):
        cache = Path(tempfile.mkdtemp())
        with pinned():
            with self.assertRaisesRegex(ValueError, "nothing kept"):
                rig.fetched(cache, Release(b"other bytes"))
        self.assertEqual(list(cache.iterdir()), [])

    def test_the_pin_is_a_sha256_and_the_release_the_core_line(self):
        self.assertRegex(rig.SHA256, r"\A[0-9a-f]{64}\Z")
        self.assertTrue(rig.URL.startswith("https://github.com/simplex-chat/simplexmq/releases/download/v7."))


class SetUp(unittest.TestCase):
    def test_the_server_takes_one_port_and_not_443(self):
        out = rig.on_port(INI, 15223)
        self.assertIn("\nport = 15223\n", out)
        self.assertNotIn("443", out)
        self.assertEqual(out.replace("port = 15223", "port = 5223,443"), INI)

    def test_an_ini_without_exactly_one_port_line_is_refused(self):
        for ini in ("[TRANSPORT]\n", INI + "port = 1\n"):
            with self.assertRaises(ValueError):
                rig.on_port(ini, 15223)

    def test_init_makes_an_address_for_guests_and_asks_nothing(self):
        self.assertEqual(rig.init_args("10.0.2.102"),
                         ["init", "--ip", "10.0.2.102", "--no-password", "--disable-web", "-y"])

    def test_the_folders_are_the_ones_given(self):
        env = rig.env("/x/rig")
        self.assertEqual((env["SMP_SERVER_CFG_PATH"], env["SMP_SERVER_LOG_PATH"]), ("/x/rig/cfg", "/x/rig/log"))

    def test_set_up_gives_the_fingerprint_at_the_guests_address(self):
        folder = Path(tempfile.mkdtemp())
        ran = []

        def run(cmd, env, **_):
            ran.append((cmd, env["SMP_SERVER_CFG_PATH"]))
            (folder / "cfg/smp-server.ini").write_text(INI)
            (folder / "cfg/fingerprint").write_text(FP + "\n")

        got = rig.set_up("/bin/smp", folder, 15223, "10.0.2.102", 5223, run=run)
        self.assertEqual(got, f"smp://{FP}@10.0.2.102:5223")
        self.assertEqual(ran, [(["/bin/smp", *rig.init_args("10.0.2.102")], str(folder / "cfg"))])
        self.assertIn("\nport = 15223\n", (folder / "cfg/smp-server.ini").read_text())

    def test_a_fingerprint_that_is_not_one_is_refused(self):
        folder = Path(tempfile.mkdtemp())
        (folder / "cfg").mkdir()
        for bad in ("", "short", FP + "@evil", "a b" * 20):
            (folder / "cfg/fingerprint").write_text(bad)
            with self.assertRaises(ValueError):
                rig.address(folder, "10.0.2.102", 5223)


class Frames(unittest.TestCase):
    def test_a_masked_frame_is_the_one_rfc_6455_gives(self):
        mask = bytes([0x37, 0xFA, 0x21, 0x3D])
        self.assertEqual(pair.frame(b"Hello", mask).hex(), "818537fa213d7f9f4d5158")

    def test_a_long_frame_names_its_length_in_two_bytes(self):
        f = pair.frame(b"x" * 300, b"\0\0\0\0")
        self.assertEqual(f[:4], bytes([0x81, 0xFE, 0x01, 0x2C]))
        self.assertEqual(len(f), 4 + 4 + 300)

    def test_the_invitation_is_read_from_the_core_answer(self):
        f = {"resp": {"type": "invitation", "connLinkInvitation": {"connFullLink": "simplex:/invitation#/?v=2-7&smp=x"}}}
        self.assertEqual(pair.invitation(f), "simplex:/invitation#/?v=2-7&smp=x")
        self.assertFalse(pair.invitation({"resp": {"type": "newChatItems", "x": "simplex:/invitation#/a"}}))
        self.assertTrue(pair.says("hi")({"resp": {"type": "newChatItems", "t": "hi there"}}))
        self.assertFalse(pair.says("hi")({"resp": {"type": "chatError", "t": "hi"}}))


if __name__ == "__main__":
    unittest.main()

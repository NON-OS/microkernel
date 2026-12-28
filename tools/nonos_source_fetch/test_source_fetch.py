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

"""The places a pinned source is asked for, in order: the mirror by its
sha256, each upstream URL, then the cache; a place that fails is passed
over, a place with other bytes stops the fetch, and what comes from the
network is kept in the cache. Every capsule build fetches through it: no
build script of userland/ or mk/ downloads with curl of its own."""

import hashlib
import io
import os
import re
import socket
import tempfile
import threading
import time
import unittest
import urllib.error
from pathlib import Path

import nonos_source_fetch as sf

ROOT = Path(__file__).resolve().parents[2]
GOOD = b"the pinned file"
WANT = hashlib.sha256(GOOD).hexdigest()


class Net:
    """An opener answering each URL as `answers` says: bytes, or an HTTP code."""

    def __init__(self, answers):
        self.answers, self.asked = answers, []

    def __call__(self, url, timeout=None):
        self.asked.append(url)
        a = self.answers.get(url, 404)
        if isinstance(a, int):
            raise urllib.error.HTTPError(url, a, "no", {}, None)
        return io.BytesIO(a)


class Fetch(unittest.TestCase):
    def setUp(self):
        self.dir = Path(tempfile.mkdtemp())
        self.cache = self.dir / "cache"
        self.out = self.dir / "dl" / "f.tar"
        self.told = []

    def run_fetch(self, net, mirror="http://m"):
        return sf.fetch(self.out, WANT, ["http://up1/f.tar", "http://up2/f.tar"], mirror=mirror,
                        cache=self.cache, tries=2, delay=0, opener=net, tell=self.told.append)

    def test_the_mirror_serves_a_file_in_the_site_of_its_first_digit(self):
        want = "c" + "0" * 62 + "e"
        first = sf.places(want, [], "http://m", Path("/c"))[0]
        self.assertEqual(first, ("mirror", f"http://m/files-c/{want}"))

    def test_the_mirror_is_asked_first_by_the_sha256(self):
        net = Net({f"http://m/files-{WANT[0]}/{WANT}": GOOD, "http://up1/f.tar": GOOD})
        self.run_fetch(net)
        self.assertEqual(net.asked, [f"http://m/files-{WANT[0]}/{WANT}"])
        self.assertEqual(self.out.read_bytes(), GOOD)
        self.assertEqual(sorted(p.name for p in self.out.parent.iterdir()), ["f.tar"])

    def test_a_download_cut_short_leaves_nothing(self):
        class Cut(io.RawIOBase):
            def __init__(self):
                self.sent = False

            def readable(self):
                return True

            def readinto(self, b):
                if self.sent:
                    raise ConnectionResetError("cut")
                self.sent = True
                b[:4] = b"half"
                return 4

        def net(url, timeout=None):
            return io.BufferedReader(Cut())
        with self.assertRaises(SystemExit) as e:
            self.run_fetch(net)
        self.assertIn("cut", str(e.exception))
        self.assertEqual(list(self.out.parent.iterdir()), [])

    def test_a_host_that_fails_is_passed_over_after_its_tries(self):
        net = Net({f"http://m/files-{WANT[0]}/{WANT}": 503, "http://up1/f.tar": 503, "http://up2/f.tar": GOOD})
        self.run_fetch(net)
        self.assertEqual(net.asked, [f"http://m/files-{WANT[0]}/{WANT}"] + ["http://up1/f.tar"] * 2 + ["http://up2/f.tar"])
        self.assertEqual(self.out.read_bytes(), GOOD)
        self.assertEqual(self.told, [f"mirror http://m/files-{WANT[0]}/{WANT}: HTTP 503; trying the next place",
                                     "upstream http://up1/f.tar: HTTP 503; trying the next place",
                                     "upstream http://up2/f.tar: gave f.tar"])

    def test_what_the_network_gave_is_kept_in_the_cache(self):
        self.run_fetch(Net({"http://up2/f.tar": GOOD}))
        self.assertEqual((self.cache / "by-sha256" / WANT).read_bytes(), GOOD)

    def test_the_cache_gives_the_file_when_no_host_does(self):
        (self.cache / "by-sha256").mkdir(parents=True)
        (self.cache / "by-sha256" / WANT).write_bytes(GOOD)
        net = Net({})
        self.run_fetch(net)
        self.assertEqual(self.out.read_bytes(), GOOD)
        self.assertEqual(len(net.asked), 5)
        self.assertTrue(any("from the cache" in t for t in self.told))

    def test_other_bytes_stop_the_fetch_and_leave_nothing(self):
        net = Net({f"http://m/files-{WANT[0]}/{WANT}": b"not it", "http://up1/f.tar": GOOD})
        with self.assertRaises(sf.Refused) as e:
            self.run_fetch(net)
        self.assertIn("not the pinned", str(e.exception))
        self.assertEqual(net.asked, [f"http://m/files-{WANT[0]}/{WANT}"])
        self.assertEqual(list(self.out.parent.iterdir()), [])

    def test_a_wrong_cache_entry_is_refused(self):
        (self.cache / "by-sha256").mkdir(parents=True)
        (self.cache / "by-sha256" / WANT).write_bytes(b"rotted")
        with self.assertRaises(sf.Refused):
            self.run_fetch(Net({}))
        self.assertFalse(self.out.exists())

    def test_no_place_names_every_place_with_its_answer(self):
        with self.assertRaises(SystemExit) as e:
            self.run_fetch(Net({"http://up1/f.tar": 503}))
        text = str(e.exception)
        for part in (f"mirror http://m/files-{WANT[0]}/{WANT}: HTTP 404", "upstream http://up1/f.tar: HTTP 503",
                     "upstream http://up2/f.tar: HTTP 404", "cache", "absent"):
            self.assertIn(part, text)

    def test_an_empty_mirror_is_left_out(self):
        net = Net({"http://up1/f.tar": GOOD})
        self.run_fetch(net, mirror="")
        self.assertEqual(net.asked, ["http://up1/f.tar"])

    def test_a_file_already_there_is_held_to_the_pin_and_not_fetched(self):
        self.out.parent.mkdir(parents=True)
        self.out.write_bytes(GOOD)
        net = Net({})
        self.run_fetch(net)
        self.assertEqual(net.asked, [])
        self.out.write_bytes(b"changed")
        with self.assertRaises(sf.Refused):
            self.run_fetch(net)

    def test_the_mirror_and_cache_come_from_the_environment(self):
        old = {k: os.environ.get(k) for k in ("NONOS_SOURCE_MIRROR", "NONOS_SRC_CACHE")}
        try:
            os.environ.pop("NONOS_SOURCE_MIRROR", None)
            os.environ.pop("NONOS_SRC_CACHE", None)
            self.assertEqual(sf.mirror_base(), "http://mirror.nonos.software:80")
            self.assertEqual(sf.cache_dir(), ROOT / "target" / "src-cache")
            os.environ["NONOS_SOURCE_MIRROR"] = "http://x/"
            os.environ["NONOS_SRC_CACHE"] = str(self.cache)
            self.assertEqual(sf.mirror_base(), "http://x")
            self.assertEqual(sf.cache_dir(), self.cache)
        finally:
            for k, v in old.items():
                if v is None:
                    os.environ.pop(k, None)
                else:
                    os.environ[k] = v

    def test_a_mirror_that_answers_an_error_costs_no_wait(self):
        net = Net({f"http://m/files-{WANT[0]}/{WANT}": 522, "http://up1/f.tar": GOOD})
        start = time.monotonic()
        sf.fetch(self.out, WANT, ["http://up1/f.tar"], mirror="http://m", cache=self.cache,
                 tries=3, delay=30, opener=net, tell=self.told.append)
        self.assertLess(time.monotonic() - start, 5)
        self.assertEqual(net.asked, [f"http://m/files-{WANT[0]}/{WANT}", "http://up1/f.tar"])

    def test_a_mirror_that_accepts_and_says_nothing_for_twenty_seconds_is_left_within_seconds(self):
        held = socket.socket()
        held.bind(("localhost", 0))
        held.listen(8)
        self.addCleanup(held.close)
        port = held.getsockname()[1]
        timer = threading.Timer(20, held.close)
        timer.daemon = True
        timer.start()
        self.addCleanup(timer.cancel)
        up = self.dir / "up.tar"
        up.write_bytes(GOOD)
        start = time.monotonic()
        sf.fetch(self.out, WANT, [up.as_uri()], mirror=f"http://localhost:{port}", cache=self.cache,
                 delay=0, tell=self.told.append)
        took = time.monotonic() - start
        self.assertEqual(self.out.read_bytes(), GOOD)
        self.assertLess(took, sf.MIRROR_TIMEOUT + 5, self.told)
        self.assertLessEqual(sf.MIRROR_TIMEOUT, 10)
        self.assertTrue(self.told[0].startswith(f"mirror http://localhost:{port}/files-{WANT[0]}/{WANT}: "), self.told)


# A download of a file: curl or wget with an output file or a pipe.
FETCH = re.compile(r"(?:^|[\s;&|({@])(curl|wget)(?=\s+-)[^\n#]*?(\s-o\s|\s-O\s|--output|(?<!\|)\|(?!\|))")


def commands(text):
    """(line number, command) of each logical line, a trailing backslash
    joining the next line to it, comment lines left out."""
    lines = text.splitlines()
    n = 0
    while n < len(lines):
        start, cmd = n + 1, lines[n]
        while cmd.rstrip().endswith("\\") and n + 1 < len(lines):
            n += 1
            cmd = cmd.rstrip()[:-1] + " " + lines[n]
        n += 1
        if not cmd.lstrip().startswith("#"):
            yield start, cmd


def build_scripts():
    for top in ("userland", "mk"):
        for p in sorted((ROOT / top).rglob("*")):
            rel = p.relative_to(ROOT).as_posix()
            if "upstream-src" in rel or not p.is_file():
                continue
            if p.suffix in (".sh", ".mk") or p.name in ("Makefile", "Capsule.mk"):
                yield rel, p


class Tree(unittest.TestCase):
    def test_no_build_script_downloads_on_its_own(self):
        bad = []
        for rel, p in build_scripts():
            for n, cmd in commands(p.read_text(errors="replace")):
                if FETCH.search(cmd):
                    bad.append(f"{rel}:{n}: {cmd.strip()}")
        self.assertEqual(bad, [], "fetch it with tools/nonos-source-fetch OUT SHA256 URL")

    def test_the_rule_sees_a_download(self):
        for line in ('curl -fsSL -o "$x" "$u"', "wget -O x http://h/f", "curl -fsSL https://h/i.sh | sh"):
            self.assertTrue(FETCH.search(line), line)
        joined = [c for _, c in commands("\t@curl -fsSL \\\n\t\t-o $(X).crate \\\n\t\thttps://h/x\n")]
        self.assertEqual(len(joined), 1)
        self.assertTrue(FETCH.search(joined[0]), joined)
        self.assertEqual(list(commands("# curl -o x http://h/f\n")), [])
        for line in ('[ -x "$OUT/bin/curl-config" ] || fail "curl installed no curl-config"',
                     "curl --version || true"):
            self.assertFalse(FETCH.search(line), line)


if __name__ == "__main__":
    unittest.main()

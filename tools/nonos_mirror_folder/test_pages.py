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

"""The pages: laid from the pinned files, held to a repository's file and a
site's size, and served by a local host that refuses what Pages refuses,
from which every chunk comes back as the installer asks for it, by its
BLAKE3, and makes the pinned image again. Run: python3 -m unittest discover
-s tools/nonos_mirror_folder -t tools"""

import hashlib
import http.server
import os
import re
import tempfile
import threading
import unittest
import unittest.mock
import urllib.request
from pathlib import Path

from nonos_linux_pack.image_format import CHUNK_MIN, chunk_list
from nonos_linux_pack.image_hash import digest

from . import pages
from .pins import File


def b3(data: bytes) -> str:
    return digest(data).hex()


class Host:
    """A Pages host on this machine: a site is published only when no file of it
    is over `file_max` and it is not over `site_max`; a path whose first
    part names a published files- site is served from it, any other from
    the root site, as Pages serves project sites under the root's name."""

    def __init__(self, at: Path, file_max: int, site_max: int):
        self.sites = {}
        for d in sorted(at.iterdir()):
            files = [p for p in d.rglob("*") if p.is_file() and ".git" not in p.parts]
            sizes = [p.stat().st_size for p in files]
            if any(n > file_max for n in sizes):
                raise ValueError(f"{d.name}: a file over {file_max} bytes; the push is refused")
            if sum(sizes) > site_max:
                raise ValueError(f"{d.name}: over {site_max} bytes; the site is not published")
            self.sites[d.name] = d
        host = self

        class Serve(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                first, _, rest = self.path.lstrip("/").partition("/")
                site, rel = (first, rest) if first in host.sites and first != pages.ROOT_SITE else \
                    (pages.ROOT_SITE, self.path.lstrip("/"))
                at = host.sites[site] / rel
                if not rel or not at.is_file():
                    self.send_response(404)
                    self.send_header("Content-Length", "0")
                    self.end_headers()
                    return
                body = at.read_bytes()
                m = re.fullmatch(r"bytes=(\d+)-(\d+)", self.headers.get("Range", ""))
                if m:
                    first, last = int(m.group(1)), int(m.group(2))
                    self.send_response(206)
                    self.send_header("Content-Range", f"bytes {first}-{last}/{len(body)}")
                    body = body[first:last + 1]
                else:
                    self.send_response(200)
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def log_message(self, *args):
                pass

        self.server = http.server.ThreadingHTTPServer(("localhost", 0), Serve)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.base = f"http://localhost:{self.server.server_address[1]}"

    def get(self, path: str, rng: str = None) -> bytes:
        req = urllib.request.Request(self.base + path, headers={"Range": rng} if rng else {})
        with urllib.request.urlopen(req, timeout=10) as r:
            return r.read()

    def close(self):
        self.server.shutdown()
        self.server.server_close()


class Pages(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.out = Path(self.dir.name)
        self.linux = self.out / "linux"
        self.linux.mkdir()
        # Five chunks and a short one, the second the same bytes as the first.
        block = os.urandom(CHUNK_MIN)
        self.image = block + block + os.urandom(3 * CHUNK_MIN + 100)
        self.list = chunk_list(self.image, CHUNK_MIN)
        self.pin = b3(self.list)
        (self.linux / f"{self.pin}.image").write_bytes(self.image)
        (self.linux / f"{self.pin}.chunks").write_bytes(self.list)
        self.tar = os.urandom(5000)
        self.tar_pin = b3(self.tar)
        (self.linux / f"{self.tar_pin}.tar").write_bytes(self.tar)
        self.source = os.urandom(3000)
        self.sha = hashlib.sha256(self.source).hexdigest()
        (self.out / "sources").mkdir()
        (self.out / "sources" / self.sha).write_bytes(self.source)
        self.files = [
            File(f"{self.pin}.image", len(self.image), self.pin, "image", "app", "x", CHUNK_MIN),
            File(f"{self.pin}.chunks", len(self.list), self.pin, "chunks", "app", "x", CHUNK_MIN),
            File(f"{self.tar_pin}.tar", len(self.tar), self.tar_pin, "content", "c", "y"),
        ]
        self.items, self.left = pages.plan(self.linux, self.files, self.out / "sources")
        self.pages = self.out / "pages"

    def tearDown(self):
        self.dir.cleanup()

    def test_every_chunk_comes_back_by_its_blake3_and_makes_the_image(self):
        pages.lay(self.pages, self.items)
        self.assertEqual(pages.problems(self.pages, self.items, b3), [])
        host = Host(self.pages, pages.FILE_MAX, pages.SITE_MAX)
        self.addCleanup(host.close)
        listing = host.get(f"/linux/{self.pin}.chunks")
        self.assertEqual(b3(listing), self.pin)
        size, total, rows = pages.chunks(listing)
        got = b""
        for i, name in enumerate(rows):
            n = min(size, total - i * size)
            # The installer asks the whole file with the range of its bytes.
            body = host.get(pages.path_of(name), f"bytes=0-{n - 1}")
            self.assertEqual(b3(body), name)
            got += body
        self.assertEqual(got, self.image)
        self.assertEqual(host.get(f"/linux/{self.tar_pin}.tar"), self.tar)
        self.assertEqual(host.get(f"/files-{self.sha[0]}/{self.sha}"), self.source)
        self.assertEqual((self.pages / pages.ROOT_SITE / "CNAME").read_text(), "mirror.nonos.software\n")

    def test_a_chunk_two_images_share_is_one_file_and_no_whole_image_is_pushed(self):
        chunks = [i for i in self.items if i.kind == "chunk"]
        self.assertEqual(len(chunks), 5)
        self.assertEqual(len({i.name for i in chunks}), 5)
        pages.lay(self.pages, self.items)
        pushed = [p for p in self.pages.rglob("*") if p.is_file()]
        self.assertFalse([p for p in pushed if p.suffix == ".image"])
        self.assertTrue(all(i.site == f"files-{i.name[0]}" for i in chunks))
        self.assertEqual(max(p.stat().st_size for p in pushed), max(len(self.tar), CHUNK_MIN))

    def test_a_file_over_the_limit_or_a_site_over_its_size_is_refused_as_the_host_refuses_it(self):
        biggest = max(i.size for i in self.items)
        self.assertEqual(pages.over(self.items, biggest, 1 << 40), [])
        lines = pages.over(self.items, biggest - 1, 1 << 40)
        self.assertEqual(len(lines), sum(i.size == biggest for i in self.items))
        self.assertTrue(all("over the" in line for line in lines))
        totals = {site: sum(i.size for i in self.items if i.site == site) for site in [pages.ROOT_SITE, *pages.SITES]}
        totals[pages.ROOT_SITE] += len(pages.cname())
        big = max(totals.values())
        self.assertEqual(pages.over(self.items, biggest, big), [])
        self.assertEqual(pages.over(self.items, biggest, big - 1),
                         [f"{site}: {n} bytes, over the {big - 1} a Pages site may be"
                          for site, n in totals.items() if n == big])
        pages.lay(self.pages, self.items)
        Host(self.pages, biggest, big).close()
        with self.assertRaises(ValueError):
            Host(self.pages, biggest - 1, big)
        with self.assertRaises(ValueError):
            Host(self.pages, biggest, big - 1)

    def test_the_limits_are_those_of_a_repository_and_a_site(self):
        self.assertEqual((pages.FILE_MAX, pages.SITE_MAX), (100_000_000, 1_000_000_000))
        self.assertEqual(pages.SITES, [f"files-{d}" for d in "0123456789abcdef"])

    def test_a_source_over_the_limit_is_left_out_and_named(self):
        with unittest.mock.patch.object(pages, "FILE_MAX", len(self.source) - 1):
            items, left = pages.plan(self.linux, self.files, self.out / "sources")
        self.assertNotIn(self.sha, [i.name for i in items])
        self.assertEqual(len(left), 1)
        self.assertIn(self.sha, left[0])

    def test_a_file_no_pin_names_is_removed_and_a_git_checkout_kept(self):
        pages.lay(self.pages, self.items)
        stray = self.pages / "files-3" / ("3" * 64)
        stray.write_bytes(b"old")
        git = self.pages / "files-3" / ".git" / "HEAD"
        git.parent.mkdir()
        git.write_bytes(b"ref: refs/heads/main\n")
        self.assertEqual(pages.problems(self.pages, self.items, b3),
                         [f"pages/files-3/{'3' * 64}: no pin names it; a push would carry it"])
        pages.lay(self.pages, self.items)
        self.assertFalse(stray.exists())
        self.assertTrue(git.is_file())
        self.assertEqual(pages.problems(self.pages, self.items, b3), [])

    def test_a_chunk_off_its_name_or_missing_is_named(self):
        pages.lay(self.pages, self.items)
        c = next(i for i in self.items if i.kind == "chunk")
        at = self.pages / c.site / c.name
        at.write_bytes(bytes(at.stat().st_size))
        (self.pages / pages.ROOT_SITE / "linux" / f"{self.tar_pin}.tar").unlink()
        self.assertEqual(pages.problems(self.pages, self.items, b3), [
            f"pages/{c.site}/{c.name}: not the chunk its name is the BLAKE3 of",
            f"pages/{pages.ROOT_SITE}/linux/{self.tar_pin}.tar: missing"])
        pages.lay(self.pages, self.items)
        self.assertEqual(pages.problems(self.pages, self.items, b3), [])


if __name__ == "__main__":
    unittest.main()

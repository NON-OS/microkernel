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
"""The fetch check: what it collects from the tree, how it asks a server,
and how it judges the answer. No test here reaches the network. Run:
python3 -m unittest discover -s tools/nonos_fetch_reach -t tools"""

import email.message
import io
import json
import unittest
import unittest.mock
import urllib.error

from . import collect, main, probe


def headers(**kv):
    h = email.message.Message()
    for k, v in kv.items():
        h[k.replace("_", "-")] = str(v)
    return h


class Opener:
    """Answers each (method, url) from a table, in order; records what it was asked."""

    def __init__(self, answers):
        self.answers, self.asked = answers, []

    def open(self, req, timeout=None):
        key = ("RANGE" if req.get_header("Range") else req.get_method(), req.full_url)
        self.asked.append(key)
        code, hdrs = self.answers[key].pop(0) if isinstance(self.answers[key], list) else self.answers[key]
        if code >= 300:
            raise urllib.error.HTTPError(req.full_url, code, "", hdrs, io.BytesIO())
        resp = io.BytesIO()
        resp.status, resp.headers = code, hdrs
        return resp


class Probe(unittest.TestCase):
    def test_head_gives_the_size(self):
        o = Opener({("HEAD", "https://a/x.tar"): (200, headers(Content_Length=123))})
        self.assertEqual(probe.probe("https://a/x.tar", o), probe.Seen(200, 123))

    def test_a_refused_head_is_asked_for_its_first_byte(self):
        for refused in probe.REFUSED:
            o = Opener({("HEAD", "https://a/x"): (refused, headers()),
                        ("RANGE", "https://a/x"): (206, headers(Content_Range="bytes 0-0/4567"))})
            self.assertEqual(probe.probe("https://a/x", o), probe.Seen(206, 4567))
            self.assertEqual(o.asked, [("HEAD", "https://a/x"), ("RANGE", "https://a/x")])

    def test_a_permanent_redirect_is_named_and_followed(self):
        o = Opener({("HEAD", "https://a/x"): (301, headers(Location="https://b/x")),
                    ("HEAD", "https://b/x"): (302, headers(Location="/y")),
                    ("HEAD", "https://b/y"): (200, headers(Content_Length=5))})
        self.assertEqual(probe.probe("https://a/x", o), probe.Seen(200, 5, moved="https://b/x"))
        o = Opener({("HEAD", "https://a/x"): (302, headers(Location="https://b/x")),
                    ("HEAD", "https://b/x"): (301, headers(Location="https://c/x")),
                    ("HEAD", "https://c/x"): (200, headers())})
        self.assertIsNone(probe.probe("https://a/x", o).moved, "a CDN hop after a temporary one is no move")

    def test_a_redirect_loop_and_a_dead_host_have_no_answer(self):
        o = Opener({("HEAD", "https://a/x"): (302, headers(Location="https://a/x"))})
        self.assertEqual(probe.probe("https://a/x", o).status, 0)

        class Dead:
            def open(self, req, timeout=None):
                raise urllib.error.URLError("no route")
        self.assertEqual(probe.probe("https://a/x", Dead()), probe.Seen(0, why="no route"))

    def test_a_busy_server_is_asked_again_after_a_pause(self):
        slept = []
        o = Opener({("HEAD", "https://a/x"): [(429, headers()), (503, headers()), (200, headers())]})
        self.assertEqual(probe.probe("https://a/x", o, slept.append).status, 200)
        self.assertEqual(slept, [probe.PAUSE, 2 * probe.PAUSE])
        o = Opener({("HEAD", "https://a/x"): [(429, headers())] * probe.TRIES})
        self.assertEqual(probe.probe("https://a/x", o, lambda s: None).status, 429)
        self.assertEqual(len(o.asked), probe.TRIES)


class Judged(unittest.TestCase):
    W = collect.Want("https://a/x", "nix", "f", 10)

    def test_each_answer_is_judged_against_its_pin(self):
        for seen, said in ((probe.Seen(200, 10), ""), (probe.Seen(206, None), ""),
                           (probe.Seen(200, 11), "11 bytes, the tree pins 10"), (probe.Seen(404), "gone (404)"),
                           (probe.Seen(410), "gone (410)"), (probe.Seen(403), "answered 403"),
                           (probe.Seen(429), "busy (429)"), (probe.Seen(0, why="x"), "no answer: x")):
            self.assertEqual(main.judged(self.W, seen), said, seen)
        self.assertEqual(main.judged(collect.Want("https://a/x", "nix", "f"), probe.Seen(200, 11)), "")

    def test_the_exit_says_gone_from_busy(self):
        def exit_with(*seen):
            wants = [collect.Want(f"https://a/{i}", "nix", "f") for i in range(len(seen))]
            table = dict(zip((w.url for w in wants), seen))
            rows = main.run(wants, ask=table.get, jobs=2)
            with unittest.mock.patch.object(main, "run", lambda w: rows), \
                    unittest.mock.patch("sys.stdout", new_callable=io.StringIO):
                return main.main([])
        ok, gone, busy = probe.Seen(200), probe.Seen(404), probe.Seen(503)
        self.assertEqual(exit_with(ok, ok), 0)
        self.assertEqual(exit_with(ok, busy), 2)
        self.assertEqual(exit_with(busy, gone), 1)
        self.assertEqual(exit_with(ok, probe.Seen(200, 3, moved="https://b")), 0, "a move still answers")


class Collect(unittest.TestCase):
    def test_every_listing_of_the_alpine_lock_carries_its_size(self):
        lock = json.loads((collect.ROOT / "userland/capsule_market/linux-catalogue.lock.json").read_text())
        apks = {w.url.rsplit("/", 1)[-1]: w.size for w in collect.catalogue() if w.url.endswith(".apk")}
        self.assertEqual({f"{n}-{p['V']}.apk": int(p["S"]) for n, p in lock["packages"].items()}, apks)

    def test_a_pinned_deb_is_asked_of_its_pool(self):
        debs = [w.url for w in collect.recipes() if w.kind == "deb"]
        self.assertTrue(debs and all(u.startswith("https://old.kali.org/kali/pool/") for u in debs))

    def test_a_commit_is_asked_where_a_client_with_no_key_is_answered(self):
        self.assertEqual(collect.commit_url("https://github.com/o/r.git", "ab"),
                         "https://github.com/o/r/archive/ab.tar.gz")
        self.assertEqual(collect.commit_url("https://x.googlesource.com/r.git", "ab"),
                         "https://x.googlesource.com/r.git/+/ab")
        sources = (collect.ROOT / "tools/nix/sources.txt").read_text()
        rev = [l.split()[1].rsplit("@", 1)[1] for l in sources.splitlines() if l.split()[1:2] and
               l.split()[1].startswith("git+")]
        urls = {w.url for w in collect.nix()}
        self.assertTrue(rev and all(any(r in u for u in urls) for r in rev))

    def test_prefixes_local_and_other_schemes_are_not_asked(self):
        with unittest.mock.patch.object(collect, "fetched", lambda url: None):
            urls = [w.url for w in collect.wanted()]
        self.assertFalse([u for u in urls if collect.PREFIX.fullmatch(u.rsplit("/", 1)[-1])])
        self.assertFalse([u for u in urls if collect.LOCAL.match(u) or not u.startswith(("https://", "http://"))])
        self.assertEqual(len(urls), len(set(urls)))
        for local in ("http://qwenchat/x", "http://localhost/x"):
            self.assertTrue(collect.LOCAL.match(local), local)
        self.assertFalse(collect.LOCAL.match("http://mirror.nonos.software:80/linux/x.tar"))

    def test_each_chunk_is_asked_by_its_blake3_once_its_list_is_the_pin(self):
        from nonos_linux_pack.image_format import CHUNK_MIN, chunk_list
        from nonos_linux_pack.image_hash import digest
        image = bytes(range(256)) * (CHUNK_MIN // 256) + b"tail"
        listing = chunk_list(image, CHUNK_MIN)
        url = f"http://m.example:80/linux/{digest(listing).hex()}.chunks"
        other = "http://m.example:80/linux/" + "ab" * 32 + ".chunks"
        rows = [collect.Want(url, "image", "entry", len(listing)), collect.Want(other, "listing", "index")]
        with unittest.mock.patch.object(collect, "catalogue", lambda root=None: rows):
            got = collect.chunks(get={url: listing, other: listing}.get)
        first, last = digest(image[:CHUNK_MIN]).hex(), digest(b"tail").hex()
        at = "http://m.example:80/files-"
        self.assertEqual(got, [collect.Want(f"{at}{first[0]}/{first}", "chunk", "entry", CHUNK_MIN),
                               collect.Want(f"{at}{last[0]}/{last}", "chunk", "entry", 4)])
        with unittest.mock.patch.object(collect, "catalogue", lambda root=None: rows):
            self.assertEqual(collect.chunks(get=lambda u: None), [])
        self.assertFalse([w.url for w in collect.catalogue() if w.url.endswith(".image")])

    def test_a_url_pinned_twice_keeps_the_size_one_pin_records(self):
        url = "https://m.example/linux/ab.chunks"
        bare, sized = collect.Want(url, "listing", "index"), collect.Want(url, "image", "entry", 96)
        for order in ([bare, sized], [sized, bare]):
            with unittest.mock.patch.dict(collect.COLLECTORS, {"catalogue": lambda rows=order: rows}):
                self.assertEqual(collect.wanted("catalogue"), [sized])

    def test_no_pull_request_runs_it(self):
        flow = (collect.ROOT / ".github/workflows/fetch-reach.yml").read_text()
        on = flow.split("\non:\n", 1)[1].split("\n\n", 1)[0]
        self.assertNotIn("pull_request", on)
        self.assertNotIn("push", on)
        self.assertIn("schedule", on)
        self.assertIn("tools/nonos-fetch-reach", flow)


if __name__ == "__main__":
    unittest.main()

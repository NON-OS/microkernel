# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A build held to a committed pin (image_pinned.py): each pinned
name-version from Alpine today, one Alpine no longer lists from the kept
tree and said so, nothing a pin does not name, a pin neither lists named,
the kept index held to the same keys, only a committed entry taken as a
pin, and a tree that does not answer a plain error, not a wait."""

import contextlib
import io
import socket
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

from nonos_market_catalogue import fetch

from . import image_build, image_cli, image_pinned
from .image_closure import closure

ROOT = image_pinned.ROOT
TODAY = (b"P:app\nV:2-r0\nD:liba libc\n\nP:liba\nV:1-r1\nD:libc\n\nP:libc\nV:9-r0\n\n"
         b"P:other\nV:1-r0\n\n")
KEPT = b"P:libc\nV:8-r0\n\nP:liba\nV:1-r0\nD:libc\n\nP:libc\nV:7-r0\n\n"


def never():
    raise AssertionError("the kept tree was read with every pin listed today")


class Pinned(unittest.TestCase):
    def test_every_pin_today_reads_no_kept_tree(self):
        ix, where, back = image_pinned.pinned(["app-2-r0", "liba-1-r1", "libc-9-r0"], lambda: [(0, TODAY)], never)
        self.assertEqual(back, [])
        self.assertEqual(set(where.values()), {"today"})
        self.assertIsNone(ix.listed("other"))

    def test_a_pin_alpine_dropped_comes_from_the_kept_tree(self):
        pins = ["app-2-r0", "liba-1-r1", "libc-8-r0"]
        ix, where, back = image_pinned.pinned(pins, lambda: [(0, TODAY)], lambda: [(1, KEPT)])
        self.assertEqual(back, ["libc-8-r0"])
        self.assertEqual(where["libc"], "kept")
        self.assertEqual(where["app"], "today")
        self.assertEqual((ix.listed("libc").version, ix.listed("libc").branch), ("8-r0", 1))
        image_pinned.held(closure(ix, "app"), pins)

    def test_no_version_a_pin_does_not_name_enters(self):
        ix, _, back = image_pinned.pinned(["app-2-r0", "liba-1-r1", "libc-8-r0"], lambda: [(0, TODAY)],
                                          lambda: [(0, KEPT)])
        self.assertEqual([p.version for p in ix.pkgs if p.name == "libc"], ["8-r0"])
        self.assertEqual([p.version for p in ix.pkgs if p.name == "liba"], ["1-r1"])

    def test_a_pin_neither_lists_is_named(self):
        with self.assertRaises(ValueError) as e:
            image_pinned.pinned(["app-2-r0", "libc-6-r0"], lambda: [(0, TODAY)], lambda: [(0, KEPT)])
        self.assertIn("libc-6-r0", str(e.exception))
        self.assertNotIn("app-2-r0", str(e.exception))
        with self.assertRaises(ValueError) as e:
            image_pinned.pinned(["libc-8-r0"], lambda: [(0, TODAY)])
        self.assertIn("no kept tree was given", str(e.exception))

    def test_a_closure_past_the_pins_is_refused(self):
        pkgs = [SimpleNamespace(name="app", version="2-r0"), SimpleNamespace(name="libz", version="1-r0")]
        with self.assertRaises(ValueError) as e:
            image_pinned.held(pkgs, ["app-2-r0", "libc-9-r0"])
        self.assertIn("more: libz-1-r0", str(e.exception))
        self.assertIn("fewer: libc-9-r0", str(e.exception))


class Trust(unittest.TestCase):
    def test_a_kept_index_no_pinned_key_signed_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            for branch in ("main", "community"):
                at = Path(d) / "tree/v3.25" / branch / "x86_64"
                at.mkdir(parents=True)
                (at / "APKINDEX.tar.gz").write_bytes(b"\x1f\x8b not a signed index")
            with self.assertRaises(ValueError):
                image_pinned.texts((Path(d) / "tree").as_uri(), Path(d) / "cache", "v3.25")

    def test_only_a_committed_entry_is_a_pin(self):
        gcc = ROOT / image_pinned.ENTRIES / "linux.nonos-image-gcc.json"
        self.assertEqual(image_pinned.committed(gcc, "gcc")["name"], "gcc")
        with self.assertRaises(ValueError):
            image_pinned.committed(gcc, "go")
        with self.assertRaises(ValueError):
            image_pinned.committed(gcc, "gcc", run=lambda *a, **k: SimpleNamespace(returncode=1))
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / gcc.name).write_text(gcc.read_text())
            with self.assertRaises(ValueError) as e:
                image_pinned.committed(Path(d) / gcc.name, "gcc", run=lambda *a, **k: SimpleNamespace(returncode=0))
            self.assertIn(image_pinned.ENTRIES, str(e.exception))


class Build(unittest.TestCase):
    def build(self, pins):
        pkgs = [SimpleNamespace(name="app", version="2-r0"), SimpleNamespace(name="libc", version="8-r0")]
        asked = []

        def files(mirror, cache, p, release):
            asked.append((p.name, mirror))
            if len(asked) == len(pkgs):
                raise ValueError("stop")
            return b""
        with mock.patch.object(image_build.image_closure, "closure", lambda ix, n, e: pkgs), \
                mock.patch.object(image_build, "files", files), \
                mock.patch.object(image_build, "carried_out", lambda n, t, i: b""):
            with self.assertRaises(ValueError) as e:
                image_build.build(None, "https://today", Path("c"), "app", (), 1 << 22, where={"libc": "file:///kept"},
                                  pins=pins)
        return asked, str(e.exception)

    def test_each_package_is_fetched_from_where_its_pin_was_found(self):
        asked, _ = self.build(["app-2-r0", "libc-8-r0"])
        self.assertEqual(asked, [("app", "https://today"), ("libc", "file:///kept")])

    def test_a_closure_off_its_pins_fetches_nothing(self):
        asked, why = self.build(["app-2-r0", "libc-9-r0"])
        self.assertEqual(asked, [])
        self.assertIn("not the pins", why)


class Cli(unittest.TestCase):
    def run_cli(self, argv):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = image_cli.main(argv)
        return code, out.getvalue()

    def test_a_kept_tree_is_only_for_a_pinned_build(self):
        with tempfile.TemporaryDirectory() as d:
            code, said = self.run_cli(["--package", "gcc", "--out", d, "--kept", "file:///kept"])
        self.assertEqual(code, 1)
        self.assertIn("--pinned", said)

    def test_the_kept_packages_are_said_and_fetched_from_the_kept_tree(self):
        e = image_pinned.committed(ROOT / image_pinned.ENTRIES / "linux.nonos-image-gcc.json", "gcc")
        name, *rest = e["packages"]
        today = b"".join(f"P:{p.rsplit('-', 2)[0]}\nV:{'-'.join(p.rsplit('-', 2)[1:])}\n\n".encode() for p in [name])
        kept = b"".join(f"P:{p.rsplit('-', 2)[0]}\nV:{'-'.join(p.rsplit('-', 2)[1:])}\n\n".encode() for p in rest)

        def texts(mirror, cache, release):
            return [(0, kept if mirror == "file:///kept" else today)]
        a = SimpleNamespace(pinned=ROOT / image_pinned.ENTRIES / "linux.nonos-image-gcc.json", package="gcc",
                            kept="file:///kept", mirror="https://alpine.example", release="v3.25")
        out = io.StringIO()
        with mock.patch.object(image_pinned, "texts", texts), contextlib.redirect_stdout(out):
            ix, where, pins = image_cli.held_index(a, Path("/nonexistent"))
        self.assertEqual(pins, e["packages"])
        self.assertEqual(where[name.rsplit("-", 2)[0]], "https://alpine.example")
        self.assertTrue(all(where[p.rsplit("-", 2)[0]] == "file:///kept" for p in rest))
        self.assertIn(f"from the kept Alpine tree file:///kept: {', '.join(rest)}", out.getvalue())

    def test_a_tree_that_does_not_answer_is_a_plain_error(self):
        with socket.socket() as s:
            s.bind(("localhost", 0))
            port = s.getsockname()[1]
        entry = str(ROOT / image_pinned.ENTRIES / "linux.nonos-image-gcc.json")
        with tempfile.TemporaryDirectory() as d, mock.patch.object(fetch, "WAITS", (0, 0)):
            code, said = self.run_cli(["--package", "gcc", "--out", d, "--pinned", entry,
                                       "--mirror", f"http://localhost:{port}/alpine", "--release", "v3.25"])
        self.assertEqual(code, 1)
        self.assertIn(f"localhost:{port}", said)


if __name__ == "__main__":
    unittest.main()

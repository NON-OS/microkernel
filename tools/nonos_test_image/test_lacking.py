# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""An app image not had at its pin (lacking.py): the test image is built
without it, every row and pair that installs it is not run with the
package, its pinned version and what Alpine has now, the walk ends red,
and every other row walks. Tried with one app missing, two, and one no
row installs; a catalogue content and its Debian closure keep the rule;
an Alpine tree that does not answer is a plain error, not a wait."""

import contextlib
import importlib.machinery
import importlib.util
import io
import json
import shutil
import socket
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE.parent))

import nonos_test_image as ti  # noqa: E402
from nonos_dev_image import medium_debs  # noqa: E402
from nonos_market_catalogue import fetch  # noqa: E402
from nonos_mirror_folder import drift, pins  # noqa: E402
from nonos_test_image import lacking  # noqa: E402
from nonos_test_image.walk import summary  # noqa: E402

TG, SX, GCC = "telegram-desktop", "simplex-core", "gcc"


def tool(name):
    path = str(ROOT / "tools" / name)
    loader = importlib.machinery.SourceFileLoader(name.replace("-", "_"), path)
    mod = importlib.util.module_from_spec(importlib.util.spec_from_loader(loader.name, loader))
    loader.exec_module(mod)
    return mod


def row(rid, *images):
    return SimpleNamespace(id=rid, images=tuple(images))


def entry(package):
    return json.loads((ROOT / pins.IMAGES / f"linux.nonos-image-{package}.json").read_text())


class Listed:
    """An index that lists each name at the version given, or not at all."""

    def __init__(self, versions):
        self.versions = versions

    def listed(self, name):
        v = self.versions.get(name)
        return SimpleNamespace(name=name, version=v) if v else None


ROWS = [row("tg", TG), row("sx", SX), row("both", TG, SX), row("plain")]


class Held(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.root)
        for rel in (pins.LOCK, *[str(p.relative_to(ROOT)) for p in (ROOT / pins.IMAGES).glob("*.json")]):
            (self.root / rel).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / rel, self.root / rel)
        (self.root / "tools").symlink_to(ROOT / "tools", target_is_directory=True)

    def test_an_image_the_folder_lacks_is_held_back_and_named(self):
        held = lacking.held_back(self.root, [TG])
        self.assertEqual(sorted(held), [TG])
        self.assertIn(f"{lacking.medium.FOLDER}/linux/", held[TG])

    def test_a_closure_not_had_holds_its_content_back(self):
        with mock.patch.object(lacking.medium, "problems", lambda root, listings: []):
            held = lacking.held_back(self.root, [SX, TG], {SX: "libc6: the pool answered 404"})
        self.assertEqual(held, {SX: "libc6: the pool answered 404"})

    def test_an_app_no_row_installs_holds_nothing_back(self):
        self.assertEqual(lacking.held_back(self.root, [], {GCC: "not had"}), {})

    def test_a_closure_not_had_is_named_by_its_content(self):
        def refuse(url):
            raise ValueError(f"{url}: refused")
        got = medium_debs.unhad(ROOT, [SX, TG], cache=str(self.root / "debs"), fetch=refuse)
        self.assertEqual(sorted(got), [SX])


class Reasons(unittest.TestCase):
    def said(self, held):
        moved = drift.said(TG, entry(TG), "v3.23", [("qt6-qtbase", "6.8.3-r0", "6.8.3-r1")])
        return lacking.reasons(ROOT, held, {TG: moved})

    def test_one_missing_app_holds_back_its_rows_alone(self):
        said = self.said({TG: "not there"})
        back = lacking.not_run(ROWS, said)
        self.assertEqual(sorted(back), ["both", "tg"])
        why = back["tg"]
        for part in (TG, entry(TG)["version"], "qt6-qtbase pinned 6.8.3-r0, Alpine has 6.8.3-r1 now", "not run"):
            self.assertIn(part, why)

    def test_two_missing_apps_each_named_where_a_row_needs_both(self):
        said = self.said({TG: "not there", SX: "libc6: refused"})
        back = lacking.not_run(ROWS, said)
        self.assertEqual(sorted(back), ["both", "sx", "tg"])
        self.assertIn(TG, back["both"])
        self.assertIn(SX, back["both"])
        self.assertIn("v7.0.3", back["sx"])
        self.assertNotIn("plain", back)

    def test_an_app_no_row_installs_holds_back_no_row(self):
        said = lacking.reasons(ROOT, {GCC: "not there"}, {})
        self.assertEqual(lacking.not_run(ROWS, said), {})
        self.assertIn(entry(GCC)["version"], said[GCC])

    def test_the_image_is_built_without_what_is_held(self):
        rows = [row("tg", TG)]
        with mock.patch.object(ti, "features", lambda rows: []), mock.patch.object(ti, "drive_needed", lambda r: False):
            self.assertIn("--toolchain", ti.build_args(rows))
            self.assertNotIn("--toolchain", ti.build_args(rows, {TG: "why"}))
            self.assertIn("--toolchain", ti.build_args(rows + [row("sx", SX)], {TG: "why"}))
        self.assertEqual(lacking.made([SX, TG], {TG: "why"}), [SX])


class Make(unittest.TestCase):
    def test_make_medium_makes_each_and_leaves_the_build_to_judge(self):
        t, ran = tool("nonos-test-image"), []

        def run(argv, cwd):
            ran.append(argv)
            return SimpleNamespace(returncode=1)
        err = io.StringIO()
        with mock.patch.object(t.lacking, "held_back", lambda root, wanted: {TG: "not there"}), \
                contextlib.redirect_stderr(err):
            self.assertEqual(t.make_medium([SX, TG], run=run), 0)
        self.assertEqual(ran[0][-4:], ["--only", SX, "--only", TG])
        self.assertIn(f"{TG} is not at its pin, so the image is built without it", err.getvalue())
        self.assertEqual(t.make_medium([], run=run), 0)
        self.assertEqual(len(ran), 1)


class Drift(unittest.TestCase):
    def test_a_pin_today_does_not_list_is_named_with_what_it_lists(self):
        ix = Listed({"musl": "1.2.6-r8", "gcc": "15.2.0-r9"})
        self.assertEqual(drift.drifted(["gcc-15.2.0-r9", "musl-1.2.6-r7", "zlib-1.4-r0"], ix),
                         [("musl", "1.2.6-r7", "1.2.6-r8"), ("zlib", "1.4-r0", None)])
        line = drift.said("gcc", entry("gcc"), "v3.25", drift.drifted(["zlib-1.4-r0"], ix))
        self.assertIn("zlib pinned 1.4-r0, Alpine has no such package now", line)

    def test_names_with_dashes_split_at_the_version(self):
        self.assertEqual(drift.split("py3-pip-25.1-r0"), ("py3-pip", "25.1-r0"))
        with self.assertRaises(ValueError):
            drift.split("nonsense")

    def test_an_index_that_can_not_be_read_says_unknown(self):
        def gone(mirror, cache, release):
            raise ValueError("refused")
        with tempfile.TemporaryDirectory() as d:
            said = drift.against_today(ROOT, ["gcc", SX], Path(d), index=gone)
        self.assertEqual(sorted(said), ["gcc"])
        self.assertIn("unknown", said["gcc"])

    def test_a_tree_that_does_not_answer_is_a_plain_error(self):
        with socket.socket() as s:
            s.bind(("localhost", 0))
            port = s.getsockname()[1]
        with tempfile.TemporaryDirectory() as d, mock.patch.object(fetch, "WAITS", (0, 0)):
            with self.assertRaises(ValueError) as e:
                drift.today("v3.25", Path(d), f"http://localhost:{port}/alpine")
        self.assertIn("no signed index read from", str(e.exception))


class Walk(unittest.TestCase):
    """tools/nonos-drive-rows and tools/nonos-drive-pairs on a stamp that
    holds a row back: that row is not run with its why, the rest walk,
    and the exit is red."""

    def stamp(self, held):
        return {"set": "all", "least_memory_mib": 512, "kernel_mib": 100, "models": [], "drive": None,
                "not_made": held, "rows_not_run": lacking.not_run(
                    [row("telegram-start", TG), row("simplex-stick", SX)], held)}

    def walk(self, held, only):
        dr = tool("nonos-drive-rows")
        walked = []

        def fake(rows, machines, open_boot, step, results, out, jobs, keep):
            recs = [{"row": r.id, "status": "pass", "judged": True, "group": "main", "boot": 1} for r in rows]
            walked.extend(r.id for r in rows)
            for r in recs:
                results.write(json.dumps(r) + "\n")
            return recs
        out = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, out)
        argv = ["--out", str(out / "w")] + [w for i in only for w in ("--only", i)]
        with mock.patch.object(dr.ti, "read", lambda root: self.stamp(held)), \
                mock.patch.object(dr.ti, "check", lambda root, rec: (ROOT / ti.IMAGE, None)), \
                mock.patch.object(dr.ti, "models_drive", lambda root, rec: None), \
                mock.patch.object(dr.ti, "sha256", lambda p: "0" * 64), \
                mock.patch.object(dr, "walk_side_by_side", fake), \
                contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            code = dr.main(argv)
        lines = [json.loads(l) for l in (out / "w/results.jsonl").read_text().splitlines()]
        return code, walked, {r["row"]: r for r in lines}

    def test_a_held_row_is_not_run_the_rest_walk_and_it_ends_red(self):
        code, walked, got = self.walk({TG: "app image telegram-desktop not had at its pin"},
                                      ["telegram-start", "main-stack"])
        self.assertEqual(code, 1)
        self.assertEqual(walked, ["main-stack"])
        self.assertEqual(got["telegram-start"]["status"], "not run")
        self.assertIn(TG, got["telegram-start"]["reason"])
        self.assertEqual(got["main-stack"]["status"], "pass")

    def test_nothing_held_walks_every_row_and_is_green(self):
        code, walked, got = self.walk({}, ["telegram-start", "main-stack"])
        self.assertEqual((code, sorted(walked)), (0, ["main-stack", "telegram-start"]))

    def test_a_held_row_counts_against_the_walk(self):
        said, rest = lacking.records([row("tg", TG), row("plain")], {"rows_not_run": {"tg": "not run: x"}})
        self.assertEqual([r.id for r in rest], ["plain"])
        self.assertFalse(summary(said + [{"row": "plain", "status": "pass", "judged": True}])[1])

    def test_a_pair_that_installs_a_held_app_is_not_run(self):
        dp = tool("nonos-drive-pairs")
        walked = []

        def walk_one(p, *rest):
            walked.append(p.id)
            return {"row": p.id, "status": "pass", "seconds": 1, "bound": p.seconds, "reason": ""}
        out = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, out)
        with mock.patch.object(dp.ti, "read", lambda root: {"not_made": {SX: "app image simplex-core not had"}}), \
                mock.patch.object(dp.pairs, "walk_one", walk_one), contextlib.redirect_stdout(io.StringIO()):
            code = dp.main(["--out", str(out), "--only", "simplex-pair", "--only", "first-hour"])
        got = {json.loads(l)["row"]: json.loads(l) for l in (out / "results.jsonl").read_text().splitlines()}
        self.assertEqual((code, walked), (1, ["first-hour"]))
        self.assertEqual(got["simplex-pair"]["status"], "not run")
        self.assertIn(SX, got["simplex-pair"]["reason"])


if __name__ == "__main__":
    unittest.main()

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The rows dealt over machines that walk at once (share.py), and the one
table of their walks (tools/nonos-drive-rows --table): each row in exactly
one share, the kept disk whole, a heavy row alone, rows of one boot kept
together while the shares stay even, every row of the registry in the
table and a row no share wrote said as not run."""

import importlib.machinery
import importlib.util
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

import nonos_test_image as ti  # noqa: E402
from nonos_test_image import seen, share  # noqa: E402
from nonos_test_image.rows import BETWEEN, Row, load, plan  # noqa: E402

ROOT = HERE.parents[1]
PRE = ("until:boot:600", "key:ret", "wait:30")


def row(rid, body=("expect:x:60",), machine=(), pre=PRE, alone=False, kept=""):
    return Row(rid, f"{rid}.steps", tuple(machine), tuple(pre), tuple(body), judge=("line:x",), alone=alone,
               kept=kept)


def tool():
    path = str(ROOT / "tools/nonos-drive-rows")
    loader = importlib.machinery.SourceFileLoader("drive_rows", path)
    mod = importlib.util.module_from_spec(importlib.util.spec_from_loader("drive_rows", loader))
    loader.exec_module(mod)
    return mod


class Bound(unittest.TestCase):
    def test_each_wait_counts_its_seconds_or_the_drive_default(self):
        self.assertEqual(share.bound(["until:a:30", "then:b", "expect:c", "logged:d", "wait:5", "key:ret"]),
                         30 + 600 + 60 + 0 + 5)
        self.assertEqual(share.bound(["then:12:00 noon"]), 600)
        self.assertEqual(share.bound(["upto:a|b:40", "ends:a:20", "none:x:15", "desktop:90", "pause:2.5"]),
                         40 + 20 + 15 + 90 + 2.5)
        self.assertEqual(share.bound(["seek:w,a:there:45", "goto:1,2:here:35", "hold:a:1500"]), 45 + 35 + 1.5)
        self.assertEqual(share.bound(["within:a|b:2"]), share.WITHIN_FIRST + 2)

    def test_rounds_count_their_body_as_often_as_they_may_run(self):
        self.assertEqual(share.bound(["rounds:DONE:4:key:ctrl+c;wait:5;upto:A|B:30"]), 4 * 35)


class Deal(unittest.TestCase):
    def test_every_row_is_in_exactly_one_share_in_registry_order(self):
        rows = [row(f"r{i}", body=(f"expect:x:{60 * (i % 5 + 1)}",), machine=(("--smp", "1") if i % 3 else ()))
                for i in range(23)]
        for n in (1, 2, 5, 7, 30):
            ids, load_ = share.shares(rows, n)
            flat = [i for s in ids for i in s]
            self.assertEqual(sorted(flat), sorted(r.id for r in rows), n)
            self.assertEqual(len(ids), n)
            order = [r.id for r in rows]
            for s in ids:
                self.assertEqual(s, sorted(s, key=order.index))
            self.assertLessEqual(max(load_), sum(load_))

    def test_the_kept_disk_goes_whole_to_one_share(self):
        rows = [row("a"), row("k1", (), kept="install"), row("b"), row("k2", (), kept="first"),
                row("k3", (), kept="second"), row("c")]
        for n in (2, 3, 6):
            ids, _ = share.shares(rows, n)
            holding = [s for s in ids if {"k1", "k2", "k3"} & set(s)]
            self.assertEqual(len(holding), 1, ids)
            self.assertLessEqual({"k1", "k2", "k3"}, set(holding[0]))

    def test_rows_of_one_boot_stay_together_until_the_shares_would_be_uneven(self):
        light = [row("own", body=(), pre=("until:z:5000",))] + [row(f"s{i}", body=("expect:x:10",)) for i in range(6)]
        ids, _ = share.shares(light, 2)
        self.assertIn([f"s{i}" for i in range(6)], ids, "one prelude beside a long row, not two")
        heavy = [row(f"h{i}", body=("expect:x:3000",)) for i in range(6)]
        ids, load_ = share.shares(heavy, 3)
        self.assertEqual(sorted(len(s) for s in ids), [2, 2, 2])
        self.assertEqual(len(set(load_)), 1)

    def test_a_share_pays_each_prelude_once(self):
        rows = [row("a", body=("expect:x:100",)), row("b", body=("expect:x:100",)),
                row("own", body=(), pre=("until:z:500",))]
        ids, load_ = share.shares(rows, 1)
        self.assertEqual(load_[0], share.bound(PRE) + 2 * (share.bound(BETWEEN) + 100) + 500)

    def test_the_heaviest_row_is_dealt_first_and_goes_alone(self):
        rows = [row(f"r{i}", body=("expect:x:100",)) for i in range(4)] + [row("big", body=("expect:x:9000",))]
        ids, _ = share.shares(rows, 2)
        self.assertIn(["big"], ids)

    def test_on_a_tie_the_first_share_takes_it(self):
        self.assertEqual(share.shares([row("a")], 3)[0], [["a"], [], []])

    def test_a_share_is_k_of_n(self):
        self.assertEqual(share.parse("3/7"), (3, 7))
        for bad in ("0/7", "8/7", "3", "a/b", "/7", "3/", "-1/2"):
            with self.assertRaises(share.ShareError, msg=bad):
                share.parse(bad)
        with self.assertRaises(share.ShareError):
            share.shares([row("a")], 0)

    def test_the_shares_of_the_registry_hold_every_row_once(self):
        rows, _ = load(ROOT, (ROOT / ti.REGISTRY).read_text())
        seen = []
        for k in range(1, 8):
            mine, most = share.share_of(rows, k, 7)
            seen += [r.id for r in mine]
            self.assertEqual(most, share.shares(rows, 7)[1][k - 1])
            for b in plan(mine):
                self.assertTrue(all(r.machine == b.machine for r in b.rows))
        self.assertEqual(sorted(seen), sorted(r.id for r in rows))


class Sets(unittest.TestCase):
    def test_the_halves_hold_every_row_once_the_runners_by_their_toolchain(self):
        rows, _ = load(ROOT, (ROOT / ti.REGISTRY).read_text())
        runners = ti.runner_features(ROOT)
        self.assertIn("nonos-capsule-java-test", runners)
        self.assertNotIn("nonos-capsule-terminal", runners)
        desk, run = ti.pick(ROOT, rows, "desktop"), ti.pick(ROOT, rows, "runners")
        self.assertEqual(ti.pick(ROOT, rows, "all"), rows)
        self.assertEqual(sorted(r.id for r in desk + run), sorted(r.id for r in rows))
        self.assertTrue(run and desk)
        self.assertTrue(all(set(r.features) & runners for r in run))
        self.assertFalse(any(set(r.features) & runners for r in desk))
        self.assertTrue(all(not r.kept for r in run), "the kept disk walks with the desktop rows")
        with self.assertRaises(ti.StampError):
            ti.pick(ROOT, rows, "both")

    def test_a_walk_refuses_an_image_built_for_the_other_half(self):
        ti.check_set({"set": "runners"}, "runners")
        ti.check_set({}, "all")
        for record, which in (({"set": "desktop"}, "runners"), ({}, "desktop"), ({"set": "runners"}, "all")):
            with self.assertRaisesRegex(ti.StampError, "--set " + which):
                ti.check_set(record, which)

    def test_the_stamp_names_its_set_and_the_walk_reads_it(self):
        saved = ti.sha256, ti.least_memory_mib, ti.kernel_mib
        try:
            ti.sha256, ti.least_memory_mib, ti.kernel_mib = (lambda p: "0" * 64), (lambda r: 433), (lambda r: 300)
            self.assertEqual(ti.stamp(ROOT, [row("a")], "c", "runners")["set"], "runners")
            self.assertEqual(ti.stamp(ROOT, [row("a")], "c")["set"], "all")
        finally:
            ti.sha256, ti.least_memory_mib, ti.kernel_mib = saved
        self.assertIn("ti.check_set(record, a.set)", (ROOT / "tools/nonos-drive-rows").read_text())

    def test_the_image_of_a_half_carries_only_its_rows_features(self):
        out = {}
        for which in ti.SETS:
            r = subprocess.run([sys.executable, str(ROOT / "tools/nonos-test-image"), "--print", "--set", which],
                               capture_output=True, text=True, timeout=60)
            self.assertEqual(r.returncode, 0, r.stderr)
            out[which] = {a for a in r.stdout.split() if a.startswith("nonos-capsule-")}
        runners = ti.runner_features(ROOT)
        self.assertTrue(out["runners"] & runners)
        self.assertFalse(out["desktop"] & runners)
        self.assertEqual(out["desktop"] | out["runners"], out["all"])
        r = subprocess.run([sys.executable, str(ROOT / "tools/nonos-drive-rows"), "--plan", "--set", "runners"],
                           capture_output=True, text=True, timeout=60)
        rows, _ = load(ROOT, (ROOT / ti.REGISTRY).read_text())
        self.assertIn(f"{len(ti.pick(ROOT, rows, 'runners'))} rows in", r.stdout)


class Table(unittest.TestCase):
    def test_every_row_once_with_a_row_no_share_wrote_not_run(self):
        mod = tool()
        rows = [row("a"), row("b"), row("c")]
        with tempfile.TemporaryDirectory() as d:
            one, two = Path(d) / "share-1", Path(d) / "share-2"
            one.mkdir()
            two.mkdir()
            (one / "results.jsonl").write_text(json.dumps({"row": "a", "status": "pass", "judged": True,
                                                           "group": "main", "boot": 1}) + "\n")
            (two / "results.jsonl").write_text(json.dumps({"row": "b", "status": "fail", "judged": True,
                                                           "reason": "its tests did not pass"}) + "\n")
            records, ok = mod.merged(rows, {"x.steps": "never on a machine"}, [one, two, Path(d) / "share-3"])
        self.assertFalse(ok)
        self.assertEqual([(r["row"], r["status"]) for r in records],
                         [("a", "pass"), ("b", "fail"), ("c", "not run"), ("x.steps", "skipped")])
        self.assertEqual(records[0]["group"], "share-1/main")
        self.assertIn("never on a machine", records[3]["reason"])
        passed = {"row": "c", "status": "pass", "judged": True}
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "results.jsonl").write_text("\n".join(json.dumps(dict(passed, row=i)) for i in "abc"))
            self.assertTrue(mod.merged(rows, {"x.steps": "why"}, [Path(d)])[1], "left-out files do not fail")
            (Path(d) / "results.jsonl").write_text("\n".join(json.dumps(dict(passed, row=i, judged=False))
                                                             for i in "abc"))
            self.assertFalse(mod.merged(rows, {}, [Path(d)])[1], "a pass nothing judged is not a pass")

    def test_each_row_that_did_not_pass_says_its_wait_its_serial_and_its_shots(self):
        mod = tool()
        rows = [row("ok"), row("bad", body=("type:x", "expect:DONE:30", "key:ret")),
                row("cut", body=("type:y",), pre=("until:boot:600", "key:ret", "then:[SHELL] up:60", "key:esc")),
                row("gone"), row("missing"), row("early", body=("key:f1", "expect:x:5")),
                row("odd", body=("expect:a:5", "key:x")), row("first", body=("key:f2", "expect:y:5"))]
        with tempfile.TemporaryDirectory() as d:
            walk = Path(d) / "rows-all-share-1"
            boot = walk / "main" / "boot-2"
            (walk / "failed" / "bad").mkdir(parents=True)
            (walk / "failed" / "bad" / "end.png").write_bytes(b"x")
            boot.mkdir(parents=True)
            (boot / "prelude.json").write_text(json.dumps({"status": "fail", "step": 3, "reason": "did not happen"}))
            (boot / "serial.log").write_text("".join(f"line {i}\n" for i in range(40)))
            recs = [{"row": "ok", "status": "pass", "judged": True, "group": "main", "boot": 1},
                    {"row": "bad", "status": "fail", "group": "main", "boot": 1, "reason": "NOT SEEN",
                     "failed_step": {"n": 3, "step": "key:ret"}, "serial_tail": [f"s{i}" for i in range(25)]},
                    {"row": "cut", "status": "skipped", "group": "main", "boot": 2, "reason": "the prelude stopped",
                     "failed_step": None},
                    {"row": "gone", "status": "error", "group": "main", "boot": 1, "reason": "no machine came up",
                     "failed_step": {"n": 1, "step": "then:[APP] x:5"}},
                    {"row": "early", "status": "error", "group": "main", "boot": 1, "reason": "raised",
                     "failed_step": {"n": len(BETWEEN) + 1, "step": "key:f1"}},
                    {"row": "odd", "status": "fail", "group": "main", "boot": 1, "reason": "raised",
                     "failed_step": {"n": 2, "step": "key:other"}},
                    {"row": "first", "status": "error", "group": "main", "boot": 1, "reason": "raised",
                     "failed_step": {"n": 1, "step": "key:f2"}}]
            (walk / "results.jsonl").write_text("\n".join(json.dumps(r) for r in recs))
            records, _ = mod.merged(rows, {}, [walk])
            text = mod.night(records, rows)
        self.assertNotIn("## ok", text)
        bad = text.split("## bad: fail")[1].split("## ")[0]
        self.assertIn("Last waited on: `expect:DONE:30`", bad)
        self.assertIn("Shots: bad/end.png", bad)
        self.assertIn("    s24", bad)
        self.assertNotIn("    s4\n", bad)
        self.assertIn("The last 20 serial lines", bad)
        cut = text.split("## cut: skipped")[1].split("## ")[0]
        self.assertIn("Last waited on: `then:[SHELL] up:60`", cut, "the prelude's own last wait")
        self.assertIn("    line 39", cut)
        self.assertNotIn("    line 19\n", cut)
        gone = text.split("## gone: error")[1].split("## ")[0]
        self.assertIn("Last waited on: `then:[APP] x:5`", gone)
        early = text.split("## early: error")[1].split("## ")[0]
        self.assertIn("Last waited on: `then:[APP] Terminal: window raised:60`", early,
                      "no wait of its own before it: the Terminal raised before the row")
        first = text.split("## first: error")[1].split("## ")[0]
        self.assertIn("Last waited on: `until:boot:600`", first,
                      "the first row of a boot, no wait of its own before it: the prelude's last")
        odd = text.split("## odd: fail")[1].split("## ")[0]
        self.assertIn("Last waited on: `expect:a:5`", odd, "a step its number does not name: counted in its body")
        missing = text.split("## missing: not run")[1].split("## ")[0]
        self.assertIn("Last waited on: `nothing`", missing)
        self.assertIn("No serial lines.", missing)

    def test_the_table_file_holds_the_rows_that_did_not_pass(self):
        with tempfile.TemporaryDirectory() as d:
            walk = Path(d) / "rows-all-share-1"
            walk.mkdir()
            (walk / "results.jsonl").write_text(json.dumps({"row": "libc-test", "status": "fail", "group": "main",
                                                            "boot": 1, "reason": "NOT SEEN", "serial_tail": ["z"],
                                                            "failed_step": {"n": 1, "step": "until:x:5"}}))
            r = subprocess.run([sys.executable, str(ROOT / "tools/nonos-drive-rows"), "--out", str(Path(d) / "t"),
                                "--table", str(walk)], capture_output=True, text=True, timeout=60)
            text = (Path(d) / "t" / "results.md").read_text()
        self.assertEqual(r.returncode, 1)
        self.assertIn("# The rows that did not pass", text)
        self.assertIn("## libc-test: fail", text)
        self.assertIn("Last waited on: `until:x:5`", text)

    def test_the_shots_of_a_row_that_did_not_pass_are_kept_apart(self):
        mod = tool()
        with tempfile.TemporaryDirectory() as d:
            out = Path(d)
            boot = out / "main" / "boot-1"
            (boot / "bad").mkdir(parents=True)
            (boot / "good").mkdir()
            (boot / "prelude.png").write_bytes(b"p")
            (boot / "bad" / "end.png").write_bytes(b"b")
            (boot / "good" / "end.png").write_bytes(b"g")
            kept = out / "kept" / "kept-first"
            kept.mkdir(parents=True)
            (kept / "lock.png").write_bytes(b"k")
            mod.failed_shots([{"row": "bad", "status": "fail", "group": "main", "boot": 1},
                              {"row": "good", "status": "pass", "group": "main", "boot": 1},
                              {"row": "first", "status": "error", "group": "kept", "boot": "kept-first"}], out)
            got = sorted(str(p.relative_to(out / "failed")) for p in (out / "failed").rglob("*.png"))
        self.assertEqual(got, ["bad/bad/end.png", "bad/prelude.png", "first/lock.png"])

    def test_the_command_plans_one_share_and_refuses_a_bad_one(self):
        r = subprocess.run([sys.executable, str(ROOT / "tools/nonos-drive-rows"), "--plan", "--share", "2/7"],
                           capture_output=True, text=True, timeout=60)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn("share 2/7:", r.stdout)
        rows, _ = load(ROOT, (ROOT / ti.REGISTRY).read_text())
        mine, _ = share.share_of(ti.pick(ROOT, rows, "all"), 2, 7, seen.read(ROOT))
        self.assertIn(f"{len(mine)} rows in", r.stdout)
        r = subprocess.run([sys.executable, str(ROOT / "tools/nonos-drive-rows"), "--plan", "--share", "9/7"],
                           capture_output=True, text=True, timeout=60)
        self.assertEqual(r.returncode, 1)
        self.assertIn("not a share", r.stderr)
        r = subprocess.run([sys.executable, str(ROOT / "tools/nonos-drive-rows"), "--plan", "--share", "1/2",
                            "--only", "libc-test"], capture_output=True, text=True, timeout=60)
        self.assertNotEqual(r.returncode, 0)


if __name__ == "__main__":
    unittest.main()

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The registry of rows waiting for a boot, the split of each row into its
prelude and body, the plan of boots, and the test image made from the rows:
on the tree's own registry, on made-up ones, and on random ones."""

import json
import os
import random
import re
import shutil
import string
import struct
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(ROOT / "tools"))

import nonos_test_image as ti  # noqa: E402
from nonos_dev_image import kernel_fit  # noqa: E402
from nonos_kernel_replay import fixture  # noqa: E402
from nonos_drive.batch import RowsError, check_step  # noqa: E402
from nonos_test_image.rows import (AUTO_LOCK_OFF, BETWEEN, CONSOLE, CTRL_C, RAISE_TERMINAL, RegistryError, Row, blind_setup, bodies, kept_chain, load, plan, scoped,  # noqa: E402
                                   left_open, shared_rows, split, unlisted)

# The loader on the stand-in stick: as large as a MiB, so a stamp that
# leaves out the copy the loader hands over is told apart.
LOADER = b"L" * (1 << 20)

PRELUDE = ["until:x:60", "key:ret", "key:ctrl+alt+t", "wait:3", CONSOLE, "wait:5"]


MADE = []


def tearDownModule():
    for d in MADE:
        shutil.rmtree(d, ignore_errors=True)


def tree(files, registry):
    d = tempfile.mkdtemp()
    MADE.append(d)
    for rel, text in files.items():
        os.makedirs(os.path.dirname(os.path.join(d, rel)), exist_ok=True)
        Path(d, rel).write_text(text)
    return d, registry


class Split(unittest.TestCase):
    def test_the_prelude_ends_at_the_console_and_its_wait(self):
        pre, body = split(PRELUDE + ["type:go", "until:done:30"])
        self.assertEqual(list(pre), PRELUDE)
        self.assertEqual(list(body), ["type:go", "expect:done:30"])

    def test_the_prelude_ends_at_the_line_that_puts_the_shell_in_front(self):
        door = "then:[WORLD] stepped: the shell in front:60"
        pre, body = split(["key:ret", CONSOLE, door, "type:go"])
        self.assertEqual((list(pre), list(body)), (["key:ret", CONSOLE, door], ["type:go"]))

    def test_every_row_that_opens_the_console_waits_for_it_by_its_line(self):
        rows, _ = load(ROOT, (ROOT / ti.REGISTRY).read_text())
        for r in rows:
            if r.body and not r.kept:
                with self.subTest(row=r.id):
                    self.assertTrue(r.prelude[-1].startswith("then:[WORLD] stepped: the shell in front:"))
                    self.assertFalse([s for s in r.prelude if s.startswith("wait:") and int(s[5:]) >= 10],
                                     "a wait of ten seconds or more in the prelude")

    def test_a_console_with_no_wait_after_it_ends_there(self):
        pre, body = split(["key:ret", CONSOLE, "type:go"])
        self.assertEqual((list(pre), list(body)), (["key:ret", CONSOLE], ["type:go"]))

    def test_a_row_that_never_opens_the_console_is_all_prelude(self):
        pre, body = split(["until:a:9", "shot:x"])
        self.assertEqual((list(pre), body), (["until:a:9", "shot:x"], ()))

    def test_only_a_body_until_is_scoped(self):
        self.assertEqual(scoped("until:SUMMARY total:900"), "expect:SUMMARY total:900")
        self.assertEqual(scoped("untilx:a"), "untilx:a")
        self.assertEqual(scoped("until"), "until")
        self.assertEqual(scoped("type:until:x"), "type:until:x")


REG = """
[[row]]
id = "a"
steps = "u/a.steps"
pass = ["summary"]

[[row]]
id = "b"
steps = "u/b.steps"
machine = ["--lane", "iommu=intel"]
pass = ["line:b ok", "none:panic"]

[[skip]]
steps = "u/c.steps"
why = "needs a thing"
"""
FILES = {"u/a.steps": "# built with nonos-capsule-lua-test and --rust-drive\n" + "\n".join(PRELUDE + ["type:a"]),
         "u/b.steps": "# nonos-capsule-zig-test\n" + "\n".join(PRELUDE + ["type:b"]),
         "u/c.steps": "shot:c\n"}


class Load(unittest.TestCase):
    def test_a_registry_reads_into_rows_with_their_needs(self):
        d, reg = tree(FILES, REG)
        rows, skipped = load(d, reg)
        self.assertEqual([r.id for r in rows], ["a", "b"])
        self.assertEqual(rows[0].features, ("nonos-capsule-lua-test",))
        self.assertTrue(rows[0].drive)
        self.assertFalse(rows[1].drive)
        self.assertEqual(rows[1].machine, ("--lane", "iommu=intel"))
        self.assertEqual(skipped, {"u/c.steps": "needs a thing"})
        self.assertEqual((rows[0].judge, rows[1].judge), (("summary",), ("line:b ok", "none:panic")))

    def test_only_the_header_names_what_a_row_needs(self):
        files = dict(FILES, **{"u/a.steps": "# nonos-capsule-lua-test\n" + "\n".join(PRELUDE + ["type:nonos-capsule-attack"])})
        d, reg = tree(files, REG)
        rows, _ = load(d, reg)
        self.assertEqual(rows[0].features, ("nonos-capsule-lua-test",))

    def test_a_medium_line_names_the_images_a_row_installs_from_the_stick(self):
        head = "# Medium: telegram-desktop\n#  Medium:  gcc telegram-desktop\n"
        files = dict(FILES, **{"u/a.steps": head + "\n".join(PRELUDE + ["type:a"])})
        d, reg = tree(files, REG)
        rows, _ = load(d, reg)
        self.assertEqual((rows[0].images, rows[1].images), (("gcc", "telegram-desktop"), ()))
        self.assertEqual(ti.images(rows), ["gcc", "telegram-desktop"])

    def test_a_medium_line_naming_no_package_is_refused(self):
        files = dict(FILES, **{"u/a.steps": "# Medium: Telegram/../x\n" + "\n".join(PRELUDE + ["type:a"])})
        self.bad(REG, "on its Medium line, which is no package name", files)

    def test_a_models_line_names_the_tiers_a_row_asks_engine_tide_for(self):
        head = "# Models: coder-1.5b\n#  Models:  coder-1.5b\n"
        files = dict(FILES, **{"u/a.steps": head + "\n".join(PRELUDE + ["type:a"])})
        reg = REG.replace('pass = ["summary"]', 'machine = ["--mem", "class-4g"]\npass = ["summary"]', 1)
        d, reg = tree(files, reg)
        rows, _ = load(d, reg)
        self.assertEqual((rows[0].models, rows[1].models), (("coder-1.5b",), ()))
        self.assertEqual(ti.models.tiers(rows), ["coder-1.5b"])
        self.assertEqual(ti.models.tiers(rows[1:]), [])

    def test_a_models_line_naming_no_tier_is_refused(self):
        files = dict(FILES, **{"u/a.steps": "# Models: coder-9b\n" + "\n".join(PRELUDE + ["type:a"])})
        self.bad(REG, "names 'coder-9b' on its Models line, which is no Qwen tier", files)

    def test_a_model_is_asked_of_the_guest_of_a_class_that_holds_it(self):
        files = dict(FILES, **{"u/a.steps": "# Models: coder-7b\n" + "\n".join(PRELUDE + ["type:a"])})
        self.bad(REG, "names a model and no --mem class-<name>", files)
        for mem, said in (("4096M", "no --mem class-<name>"), ("class-5g", "no --mem class-<name>"),
                          ("class-4g", "coder-7b is not held in memory in the class-4g guest"),
                          ("class-16g", "coder-7b is not held in memory in the class-16g guest")):
            reg = REG.replace('pass = ["summary"]', f'machine = ["--mem", "{mem}"]\npass = ["summary"]', 1)
            self.bad(reg, re.escape(said), files)
        reg = REG.replace('pass = ["summary"]', 'machine = ["--mem", "class-8g"]\npass = ["summary"]', 1)
        d, reg = tree(files, reg)
        self.assertEqual(load(d, reg)[0][0].models, ("coder-7b",))

    def bad(self, reg, said, files=FILES):
        d, _ = tree(files, reg)
        with self.assertRaisesRegex(RegistryError, said):
            load(d, reg)

    def test_registries_it_refuses(self):
        self.bad("[[row]\n", "rows.toml")
        self.bad('[[row]]\nid = "A"\nsteps = "u/a.steps"\n', "not a row id")
        self.bad('[[row]]\nid = "a"\nsteps = "u/a.steps"\n', "no pass list")
        self.bad('[[row]]\nid = "a"\nsteps = "u/a.steps"\npass = []\n', "no pass list")
        self.bad('[[row]]\nid = "a"\nsteps = "u/a.steps"\npass = "summary"\n', "no pass list")
        self.bad('[[row]]\nid = "a"\nsteps = "u/a.steps"\npass = ["line:"]\n', "pass:")
        self.bad('[[row]]\nid = "a"\nsteps = "u/a.steps"\npass = ["regex:("]\n', "pass:")
        self.bad('[[row]]\nid = "a"\nsteps = "u/a.steps"\npass = ["ok"]\n', "pass:")
        self.bad('[[row]]\nid = "a"\nsteps = "u/a.steps"\npass = ["summary"]\nalone = 1\n', "alone")
        self.bad('[[row]]\nid = "prelude"\nsteps = "u/a.steps"\n', "prelude is the name")
        self.bad('[[row]]\nid = "a"\nsteps = "u/a.steps"\npass = [\"summary\"]\n[[row]]\nid = "a"\nsteps = "u/b.steps"\n', "named twice")
        self.bad('[[row]]\nid = "a"\nsteps = "u/../a.steps"\npass = [\"summary\"]\n', "not a steps file")
        self.bad('[[row]]\nid = "a"\nsteps = "u/a.txt"\npass = [\"summary\"]\n', "not a steps file")
        self.bad('[[row]]\nid = "a"\nsteps = "u/gone.steps"\npass = [\"summary\"]\n', "no u/gone.steps")
        self.bad('[[row]]\nid = "a"\nsteps = "u/a.steps"\npass = [\"summary\"]\nmachine = ["iommu=intel"]\n', "machine")
        self.bad('[[row]]\nid = "a"\nsteps = "u/a.steps"\npass = [\"summary\"]\nmachine = ["--lane", "a b"]\n', "machine")
        self.bad('[[row]]\nid = "a"\nsteps = "u/a.steps"\npass = [\"summary\"]\nmachine = "--fresh"\n', "machine")
        for medium in ("--esp", "--data-disk=d.img", "--image", "--installed", "--stick", "--state"):
            self.bad('[[row]]\nid = "a"\nsteps = "u/a.steps"\npass = [\"summary\"]\nmachine = ["%s"]\n' % medium,
                     f"names {medium}, which the walk chooses")
        for moved in ("--usb-data", "--data-throttle=1000000"):
            self.bad('[[row]]\nid = "a"\nsteps = "u/a.steps"\npass = [\"summary\"]\nmachine = ["%s"]\n' % moved,
                     f"names {moved}, which moves the data disk")
        self.bad('[[skip]]\nsteps = "u/c.steps"\nwhy = " "\n', "needs steps and why")
        self.bad('[[skip]]\nwhy = "x"\n', "needs steps and why")
        self.bad('[[row]]\nid = "a"\nsteps = "u/a.steps"\npass = [\"summary\"]\n[[skip]]\nsteps = "u/a.steps"\nwhy = "x"\n', "also left out")
        self.bad('[[row]]\nid = "a"\nsteps = "u/e.steps"\npass = [\"summary\"]\n', "has no steps", dict(FILES, **{"u/e.steps": "# x\n"}))

    def test_the_kept_disk_is_three_stages_and_no_boot_of_the_plan(self):
        stages = ("install", "first", "second")
        reg = REG + "".join(f'[[row]]\nid = "k{s}"\nsteps = "u/a.steps"\npass = ["summary"]\nkept = "{s}"\n'
                            for s in reversed(stages))
        d, _ = tree(FILES, reg)
        rows, _ = load(d, reg)
        self.assertEqual([r.id for r in kept_chain(rows)], ["kinstall", "kfirst", "ksecond"])
        self.assertFalse(any(r.kept for b in plan(rows) for r in b.rows))
        self.assertEqual(kept_chain(rows)[0].body, (), "a kept row is a boot taken whole")
        self.bad(REG + '[[row]]\nid = "k"\nsteps = "u/a.steps"\npass = ["summary"]\nkept = "first"\n',
                 "one row of each stage")
        self.bad(REG + '[[row]]\nid = "k"\nsteps = "u/a.steps"\npass = ["summary"]\nkept = "third"\n',
                 "kept is one of")
        self.bad(REG + '[[row]]\nid = "k"\nsteps = "u/a.steps"\npass = ["summary"]\nkept = "first"\n'
                 'machine = ["--smp", "1"]\n', "the machine the walk gives")

    def test_a_steps_file_in_neither_list_is_named(self):
        files = dict(FILES, **{"userland/x/new.steps": "shot:n\n", "userland/x/a.steps": "shot:a\n"})
        d, reg = tree(files, REG.replace("u/a.steps", "userland/x/a.steps"))
        rows, skipped = load(d, reg)
        self.assertEqual(unlisted(Path(d), rows, skipped), ["userland/x/new.steps"])
        pairs_reg = Path(d) / "tools/nonos_test_image/pairs.toml"
        pairs_reg.parent.mkdir(parents=True, exist_ok=True)
        pairs_reg.write_text('[[pair]]\nid = "p"\nsteps = "userland/x/new.steps"\nseconds = 60\n')
        self.assertEqual(unlisted(Path(d), rows, skipped), [], "a pair row walks it")

    def test_fuzzed_registries_read_or_are_refused(self):
        rnd = random.Random(5)
        d, _ = tree(FILES, REG)
        pieces = list(REG) + ["[[row]]\n", '"', "=", "\n", "id", "steps", "machine", "[", "]", "u/a.steps", ",", "#"]
        for _ in range(2000):
            t = list(REG)
            for _ in range(rnd.randrange(1, 6)):
                t.insert(rnd.randrange(len(t) + 1), rnd.choice(pieces))
            try:
                rows, skipped = load(d, "".join(t))
            except RegistryError:
                continue
            self.assertEqual(len({r.id for r in rows}), len(rows))
            for r in rows:
                self.assertTrue(r.prelude)


def row(rid, pre, machine=(), body=("type:x",), alone=False):
    return Row(rid, f"{rid}.steps", tuple(machine), tuple(pre), tuple(body), judge=("summary",), alone=alone)


class Plan(unittest.TestCase):
    def test_rows_of_one_prelude_and_machine_share_a_boot_in_order(self):
        rs = [row("a", PRELUDE), row("b", PRELUDE + ["x"]), row("c", PRELUDE), row("d", PRELUDE, ["--fresh"]),
              row("e", ["shot:e"], body=())]
        boots = plan(rs)
        self.assertEqual([[r.id for r in b.rows] for b in boots], [["a", "c"], ["b"], ["d"], ["e"]])

    def test_a_row_marked_alone_has_a_boot_of_its_own(self):
        boots = plan([row("a", PRELUDE), row("b", PRELUDE, alone=True), row("c", PRELUDE)])
        self.assertEqual([[r.id for r in b.rows] for b in boots], [["a", "c"], ["b"]])

    def test_rows_with_no_console_never_share(self):
        boots = plan([row("a", ["shot:a"], body=()), row("b", ["shot:a"], body=())])
        self.assertEqual(len(boots), 2)

    def test_every_body_after_the_first_starts_by_unlocking_and_interrupting(self):
        b = plan([row("a", PRELUDE, body=("type:a",)), row("c", PRELUDE, body=("type:c",))])[0]
        self.assertEqual(bodies(b), [("a", ["type:a"]), ("c", list(BETWEEN) + ["type:c"])])
        lone = plan([row("e", ["shot:e"], body=())])[0]
        self.assertEqual(bodies(lone), [("e", ["shot:e"])])

    def test_random_rows_take_the_fewest_boots_each_row_once(self):
        rnd = random.Random(12)
        preludes = [tuple(PRELUDE), tuple(PRELUDE + ["a"]), ("shot:x",)]
        machines = [(), ("--fresh",), ("--lane", "nic=e1000e")]
        for _ in range(400):
            rs = []
            for i in range(rnd.randrange(1, 15)):
                pre = rnd.choice(preludes)
                rs.append(row(f"r{i}", pre, rnd.choice(machines), () if rnd.random() < .2 else ("type:x",),
                              rnd.random() < .1))
            boots = plan(rs)
            ran = [r.id for b in boots for r in b.rows]
            self.assertEqual(sorted(ran), sorted(r.id for r in rs))
            want = len({(r.prelude, r.machine) for r in rs if r.body and not r.alone}) + sum(1 for r in rs if not r.body or r.alone)
            self.assertEqual(len(boots), want)
            for b in boots:
                self.assertEqual([r.id for r in b.rows], [r.id for r in rs if r in b.rows])
                if len(b.rows) > 1:
                    self.assertTrue(all(r.body and not r.alone and r.prelude == b.prelude and r.machine == b.machine
                                        for r in b.rows))


class TreeRegistry(unittest.TestCase):
    def setUp(self):
        self.rows, self.skipped = load(ROOT, (ROOT / ti.REGISTRY).read_text())

    def test_every_steps_file_of_userland_is_a_row_or_left_out(self):
        self.assertEqual(unlisted(ROOT, self.rows, self.skipped), [])
        for p in self.skipped:
            self.assertTrue((ROOT / p).is_file(), p)

    def test_every_step_is_one_the_drive_takes(self):
        for r in self.rows:
            for s in list(r.prelude) + list(r.body):
                try:
                    check_step(s)
                except RowsError as e:
                    self.fail(f"{r.id}: {e}")

    def test_every_row_says_what_it_prints_when_it_passes(self):
        for r in self.rows:
            self.assertTrue(r.judge, r.id)

    def test_main_stack_boots_alone_since_it_leaves_its_marker_behind(self):
        boots = plan(self.rows)
        self.assertIn(["main-stack"], [[r.id for r in b.rows] for b in boots])

    def test_the_ctrl_c_between_rows_is_what_libc_test_does_at_the_console(self):
        libc = next(r for r in self.rows if r.id == "libc-test")
        first = next(s for s in libc.body[1:] if not s.startswith("shot:"))
        # Its rounds step (nonos_drive/step.py) takes it before each round.
        self.assertTrue(first.startswith("rounds:SUMMARY total:"), first)
        self.assertEqual(first.split(":", 3)[3].split(";")[:len(CTRL_C)], list(CTRL_C))
        self.assertNotIn("type:", " ".join(BETWEEN), "no passphrase typed blind between rows")

    def test_each_row_after_the_first_starts_with_the_terminal_in_front(self):
        """A row the one before left a window in front of types into the
        Terminal all the same: Ctrl+Alt+T and the line the Terminal says once
        it has the keys come before the Ctrl-C and the row's own steps."""
        self.assertEqual(RAISE_TERMINAL, ("key:ctrl+alt+t", "then:[APP] Terminal: window raised:60"))
        self.assertEqual(BETWEEN, RAISE_TERMINAL + CTRL_C)

    def test_the_runtimes_share_one_boot(self):
        boots = plan(self.rows)
        first = next([r.id for r in b.rows] for b in boots if any(r.id == "lua-test" for r in b.rows))
        for rid in ("lua-test", "perl-test", "erlang-test", "libc-test", "cpython-smoke"):
            self.assertIn(rid, first)
        # A boot of its own only for a row that needs one: one marked alone,
        # one that never opens the console, or one on a machine no other row
        # asks for. A row whose prelude drifted from the shared walk is none.
        machines = [r.machine for r in self.rows]
        for b in boots:
            if len(b.rows) == 1:
                r = b.rows[0]
                self.assertTrue(r.alone or not r.body or machines.count(r.machine) == 1, r.id)
        # A quick walk takes only the shared boots: every row it leaves out
        # is one with a boot of its own.
        quick = shared_rows(self.rows)
        self.assertEqual(len(plan(quick)), len([b for b in boots if len(b.rows) > 1]))
        self.assertEqual({r.id for r in self.rows} - {r.id for r in quick},
                         {b.rows[0].id for b in boots if len(b.rows) == 1} | {r.id for r in kept_chain(self.rows)})

    def test_the_agent_row_has_its_coder_a_guest_of_the_4g_class_and_the_agent(self):
        row = next(r for r in self.rows if r.id == "agent-live")
        self.assertEqual(row.models, ("coder-1.5b",))
        self.assertEqual(row.machine, ("--mem", "class-4g"))
        self.assertIn("4096M", ti.machine_args(row.machine, 1500, 60))
        with self.assertRaisesRegex(ti.StampError, "needs 4200 MiB, more than the class-4g guest"):
            ti.machine_args(row.machine, 4200, 60)
        self.assertIn("nonos-capsule-agent", row.features)
        self.assertIn("nonos-capsule-linux-box", row.features, "the box its sealed tests run in")
        self.assertIn("nonos-capsule-agent", ti.features(self.rows))
        self.assertIn("--tide", ti.build_args(self.rows))
        self.assertEqual(ti.models.tiers(self.rows), ["coder-1.5b"])
        self.assertIn("agent-live", [r.id for r in ti.pick(ROOT, self.rows, "desktop")])

    def test_the_agent_row_passes_on_red_then_green_then_shipped_alone(self):
        from nonos_test_image.judge import verdict
        row = next(r for r in self.rows if r.id == "agent-live")
        lines = ["engine: coder-1.5b: held in memory", "run: type yes to have the coder write add.py against these tests",
                 "tester: test_add.py: 0 passed, 2 failed, 140 ms, before any code", "coder: add.py, 3 lines",
                 "tester: test_add.py: 2 passed, 0 failed, 150 ms", "run: add.py: shipped, sha256 " + "a" * 64]
        self.assertTrue(verdict(row.judge, "\n".join(lines))[0])
        for cut in (lines[:2] + lines[3:], lines[:4] + lines[5:], lines[:5], [lines[0]] + lines[2:],
                    lines[:2] + lines[4:5] + lines[2:4] + lines[5:],
                    lines[:4] + ["tester: test_other.py: 2 passed, 0 failed, 150 ms"] + lines[5:],
                    lines + ["run: not started: engine.tide opened no coder model"]):
            self.assertFalse(verdict(row.judge, "\n".join(cut))[0], cut)

    def test_an_agent_row_in_rust_c_and_go_is_the_agent_row_in_its_image(self):
        for rid, image in (("agent-rust", "rust"), ("agent-c", "gcc"), ("agent-go", "go")):
            row = next(r for r in self.rows if r.id == rid)
            self.assertEqual(row.models, ("coder-1.5b",), rid)
            self.assertEqual(row.machine, ("--mem", "class-4g"), rid)
            self.assertEqual(row.images, (image,), rid)
            self.assertTrue(row.alone, rid)
            self.assertIn("nonos-capsule-agent", row.features, rid)
            self.assertIn("nonos-capsule-linux-box", row.features, rid)
            body = "\n".join(row.body)
            self.assertIn(f"type:agent --model coder-1.5b --lang {rid[6:]} add two numbers", body)
            self.assertIn("reply:run: type yes to have the coder write", body)
            self.assertIn("type yes to ship it as it is|which is right for :", body, "the walk stops where the person is asked")

    def test_an_agent_row_passes_on_red_then_green_then_shipped_in_its_language(self):
        from nonos_test_image.judge import verdict
        for rid, test, target in (("agent-rust", "test_add.rs", "add.rs"), ("agent-c", "test_add.c", "add.c"),
                                  ("agent-go", "add_test.go", "add.go")):
            row = next(r for r in self.rows if r.id == rid)
            lines = ["engine: coder-1.5b: held in memory", f"run: type yes to have the coder write {target} against these tests",
                     f"tester: {test}: 0 passed, 1 failed, 900 ms, before any code", f"coder: {target}, 3 lines",
                     f"tester: {test}: 2 passed, 0 failed, 1200 ms", f"run: {target}: shipped, sha256 " + "a" * 64]
            self.assertTrue(verdict(row.judge, "\n".join(lines))[0], rid)
            python = [x.replace(test, "test_add.py").replace(target, "add.py") for x in lines]
            for cut in (lines[:2] + lines[3:], lines[:4] + lines[5:], lines[:5], python,
                        lines[:4] + [f"tester: other_{test}: 2 passed, 0 failed, 150 ms"] + lines[5:],
                        lines + ["run: not started: engine.tide opened no coder model"],
                        lines[:3] + [f"tester: {test}: 2 passed, 0 failed, 1200 ms, before any code"] + lines[5:],
                        lines + ["the rust image is not installed: install it from the stick"
                                 if rid == "agent-rust" else "the gcc image is not installed: install it from the stick"
                                 if rid == "agent-c" else "the go image is not installed: install it from the stick"]):
                self.assertFalse(verdict(row.judge, "\n".join(cut))[0], (rid, cut))
        go = next(r for r in self.rows if r.id == "agent-go")
        said = "run: add.go: not shipped: the sealed test did not run before any code: the go image carries no prebuilt standard library, and a Go test build does not fit the box without it: install a go image that carries it"
        self.assertFalse(verdict(go.judge, "engine: coder-1.5b: held in memory\n" + said)[0])
        shipped = ["engine: coder-1.5b: held in memory", "run: type yes to have the coder write add.go",
                   "tester: add_test.go: 0 passed, 1 failed, 900 ms, before any code",
                   "tester: add_test.go: 1 passed, 0 failed, 900 ms", "run: add.go: shipped, sha256 " + "a" * 64]
        self.assertTrue(verdict(go.judge, "\n".join(shipped))[0])
        self.assertFalse(verdict(go.judge, "\n".join(shipped + [said]))[0], "a box that said so fails the row")

    def test_the_test_image_carries_every_row_it_serves(self):
        args = ti.build_args(self.rows)
        for r in self.rows:
            for f in r.features:
                self.assertIn(f, args, r.id)
        self.assertIn("--tide", args)
        self.assertIn("--rust-drive", args)
        self.assertEqual(args[:2], ["--profile", "standard"])
        known = tomllib.loads((ROOT / "Cargo.toml").read_text())["features"]
        for f in ti.features(self.rows):
            self.assertIn(f, known)

    def test_the_stamp_is_the_one_make_reads(self):
        sys.path.insert(0, str(ROOT / "tools"))
        import nonos_need
        self.assertEqual(ti.STAMP, nonos_need.TEST_STAMP)
        self.assertEqual(ti.IMAGE, nonos_need.FULL_IMAGE)


TOOLS = bytes.fromhex("a162f8d2efc92744b765b5abdb9e9002")


def stick(tools=True, tail=b""):
    """A disk whose primary GPT lists four 128-byte entries from LBA 2, the
    second a NONOS-TOOLS partition when `tools`, as the sealed stick has."""
    head = b"EFI PART" + bytes(64) + (2).to_bytes(8, "little") + (4).to_bytes(4, "little") \
        + (128).to_bytes(4, "little") + bytes(4)
    entries = bytes(128) + ((TOOLS if tools else b"\x01" * 16) + bytes(112)) + bytes(256)
    return bytes(512) + head + bytes(512 - len(head)) + entries + tail


WALK = (ROOT / "userland/nonos_musl/test/libc-test.steps").read_text()
STEPS = [l.strip() for l in WALK.splitlines() if l.strip() and not l.strip().startswith("#")]
# How lane-coherence walked setup before: fixed waits, Enter on each screen
# and no passphrase, so the lock screen opened the mode and the mode sent it back.
BLIND = ["until:Capsules spawned:1800", "until:[SPLASH] stepped aside:900", "wait:6", "key:ret", "type:user",
         "key:ret"] + ["key:ret", "wait:6"] * 10 + ["key:esc", "shot:desktop", "key:ctrl+alt+t"]


class Setup(unittest.TestCase):
    def test_the_shared_walk_waits_for_every_screen(self):
        self.assertIsNone(blind_setup(STEPS))

    def test_a_blind_walk_is_refused(self):
        self.assertIn("never waits for '[SETUP] screen 2 of 14: time zone'", blind_setup(BLIND))

    def test_a_walk_that_skips_a_screen_line_is_refused(self):
        gone = [s for s in STEPS if "screen 9 of 14" not in s]
        self.assertIn("never waits for '[SETUP] screen 9 of 14: privacy'", blind_setup(gone))

    def test_a_walk_with_no_passphrase_is_refused(self):
        lock = STEPS.index("then:[SETUP] screen 5 of 14: lock:300")
        mode = STEPS.index("then:[SETUP] screen 6 of 14: mode:300")
        once = STEPS[:lock + 1] + ["type:libctest1", "key:ret"] + STEPS[mode:]
        self.assertEqual(blind_setup(once), "it types no passphrase twice on the lock screen")

    def test_a_row_that_only_waits_or_never_reaches_the_desktop_is_not_held_to_it(self):
        self.assertIsNone(blind_setup(["until:[SETUP-WIZARD] capsule spawned:1800", "wait:10", "shot:desktop"]))
        self.assertIsNone(blind_setup(["until:[SETUP] keyboard held:1800", "keydown:ret", "key:ret",
                                       "then:[SETUP] screen 3 of 14: name:120"]))

    def test_the_registry_refuses_a_blind_row(self):
        files = dict(FILES, **{"u/a.steps": "\n".join(BLIND) + "\n"})
        d, reg = tree(files, REG)
        with self.assertRaisesRegex(RegistryError, "row a: u/a.steps walks setup blind"):
            load(d, reg)


class LeftOpen(unittest.TestCase):
    """A row sharing its boot closes every program it opens."""

    OPEN = ["type:calculator", "key:ret", "expect:[TERM-OPEN] Calculator opened:60"]
    CLOSE = ["key:ctrl+alt+t", "type:kill calculator", "key:ret", "expect:[WIN-CLOSE] Calculator closed:60"]

    def test_a_program_opened_and_closed_is_not_left_open(self):
        self.assertEqual(left_open(self.OPEN + self.CLOSE), [])

    def test_a_program_opened_and_never_closed_is_left_open(self):
        self.assertEqual(left_open(self.OPEN), ["Calculator"])
        self.assertEqual(left_open(self.CLOSE + self.OPEN), ["Calculator"])
        self.assertEqual(left_open(["expect:[WIN-OPEN] Calculator opened:60"]), ["Calculator"])

    def test_a_typed_line_is_no_wait(self):
        self.assertEqual(left_open(["type:echo [TERM-OPEN] Calculator opened"]), [])

    def test_the_registry_refuses_a_shared_row_that_leaves_a_program_open(self):
        files = dict(FILES, **{"u/a.steps": "\n".join(PRELUDE + self.OPEN) + "\n"})
        d, reg = tree(files, REG)
        with self.assertRaisesRegex(RegistryError, "row a: u/a.steps leaves Calculator open in a boot it shares"):
            load(d, reg)
        alone = REG.replace('steps = "u/a.steps"\n', 'steps = "u/a.steps"\nalone = true\n')
        d, reg = tree(files, alone)
        self.assertEqual([r.id for r in load(d, reg)[0]], ["a", "b"])


class LaneCoherence(unittest.TestCase):
    """The program lane-coherence types, run by the host's perl on a file of
    its own: Linux grants the write map over the read map and the exec map
    that NONOS refuses, so the host's status is exactly those two bits (4
    and 64) and every other check holds; the next program reads the file."""

    @unittest.skipUnless(shutil.which("perl"), "no perl on this host")
    def test_the_typed_program_sets_one_bit_for_each_check_that_fails(self):
        steps = (ROOT / "tools/nonos_boot_lanes/coherence.steps").read_text()
        typed = next(l for l in steps.splitlines() if l.startswith("type:linux --box offline perl -e '"))
        program = typed[len("type:linux --box offline perl -e '"):-1]
        self.assertNotIn("'", program)
        self.assertLessEqual(len(typed) - len("type:"), 1024, "the Terminal's input line holds it")
        d = tempfile.mkdtemp()
        MADE.append(d)
        db = os.path.join(d, "m.db")
        run = subprocess.run(["perl", "-e", program.replace("/root/m.db", db)], capture_output=True, text=True)
        self.assertEqual(run.returncode, 4 | 64, run.stdout + run.stderr)
        body = Path(db).read_bytes()
        self.assertEqual((body[100:105], body[200:205], body[9000:9006], len(body)), (b"HELLO", b"WORLD", b"BEYOND", 9006))
        self.assertIn("P mask 68", run.stdout)


class AutoLockOff(unittest.TestCase):
    """The Settings walk that turns auto-lock off, held to the Settings and
    policy sources it walks."""

    def read(self, rel):
        return (ROOT / rel).read_text()

    def test_the_tabs_reach_security(self):
        text = self.read("userland/capsule_settings/src/settings/section.rs")
        order = re.findall(r"Section::(\w+),", text[text.index("pub const SECTIONS"):])
        self.assertEqual(AUTO_LOCK_OFF.count("key:tab"), order.index("Security"))

    def test_home_and_downs_reach_the_auto_lock_row(self):
        text = self.read("userland/capsule_settings/src/settings/schema/blocks/security.rs")
        rows = text[text.index("rows: &["):text.index("],")]
        stops = re.findall(r"Row::(?:Field|Action|Access)\(([^)]*)", rows)
        at = next(i for i, r in enumerate(stops) if "AutoLockTimeout" in r)
        self.assertLess(AUTO_LOCK_OFF.index("key:home"), AUTO_LOCK_OFF.index("key:down"))
        self.assertEqual(AUTO_LOCK_OFF.count("key:down"), at)

    def test_the_lefts_take_the_default_to_never_and_the_line_says_so(self):
        text = self.read("userland/capsule_policy/src/store/defaults/store.rs")
        default = int(re.search(r"auto_lock_timeout: (\d+)", text).group(1))
        self.assertGreaterEqual(AUTO_LOCK_OFF.count("key:left"), default)
        said = self.read("userland/capsule_settings/src/settings/event/auto_lock_said.rs")
        self.assertIn('b"auto-lock never"', said)
        self.assertIn("logged:[SETTINGS] auto-lock never:30", AUTO_LOCK_OFF)


def longest_idle(steps, every=300):
    """The longest stretch, in seconds, a row's steps leave with no key: a
    wait counts as it says, and an after: for a line said every `every`
    seconds waits out what is left of that span since the last one came."""
    longest = gap = since = 0.0
    for s in steps:
        kind, _, arg = s.partition(":")
        if kind == "wait":
            gap, since = gap + float(arg), since + float(arg)
        elif kind == "after":
            gap, since = gap + max(0.0, every - since), 0.0
        elif kind in ("key", "type", "hold"):
            gap = 0.0
        longest = max(longest, gap)
    return longest


class CityHour(unittest.TestCase):
    """city-hour lost its close to the idle lock: a round pressed Shift and
    then waited out the five minutes to the next [CITY-HEAP] line, five
    minutes with no key, the default auto-lock time."""

    def setUp(self):
        text = (ROOT / "userland/city_proofs/boot/city-hour.steps").read_text()
        self.steps = [l.strip() for l in text.splitlines() if l.strip() and not l.strip().startswith("#")]
        policy = (ROOT / "userland/capsule_policy/src/store/defaults/store.rs").read_text()
        self.lock_s = 60 * int(re.search(r"auto_lock_timeout: (\d+)", policy).group(1))

    def test_no_stretch_without_a_key_reaches_the_auto_lock_time(self):
        hour = self.steps[self.steps.index("type:city"):]
        self.assertLessEqual(longest_idle(hour), self.lock_s - 60)

    def test_the_desktop_is_looked_for_before_the_close(self):
        at = self.steps.index("type:/city")
        self.assertEqual(self.steps[at - 4:at],
                         ["desktop:", "key:ctrl+alt+esc", "then:Processes: window open at:120", "wait:5"])

    def test_the_old_rounds_left_five_minutes_without_a_key(self):
        old = ["after:[CITY-HEAP]:600", "key:shift", "wait:240", "shot:h"] * 3
        self.assertGreaterEqual(longest_idle(old), self.lock_s)
def loads(memsz):
    """An ELF of one PT_LOAD of `memsz` bytes at 1 MiB."""
    head = bytearray(64)
    head[:6] = b"\x7fELF\x02\x01"
    struct.pack_into("<Q", head, 0x20, 64)
    struct.pack_into("<HH", head, 0x36, 56, 1)
    return bytes(head) + struct.pack("<IIQQQQQQ", 1, 4, 0, 0, 0x100000, 0, memsz, 0x1000)


class Stamp(unittest.TestCase):
    def setUp(self):
        self.d = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.d, True)
        (self.d / ti.IMAGE).parent.mkdir(parents=True)
        self.lay()
        (self.d / "nonos-bootloader/src/loader/room").mkdir(parents=True)
        shutil.copy(ROOT / kernel_fit.NEED_SOURCE, self.d / kernel_fit.NEED_SOURCE)
        (self.d / ti.DRIVE).parent.mkdir(parents=True, exist_ok=True)
        (self.d / ti.DRIVE).write_bytes(b"drive")
        self.rows = [Row("a", "a.steps", (), ("x",), ("y",), ("nonos-capsule-lua-test",), True)]

    def lay(self, tools=True):
        """The stick at its path: a kernel in its system partition, and its
        partition table naming NONOS-TOOLS when `tools`."""
        fixture.image(self.d / ti.IMAGE, fixture.kernel(body=loads(100 << 20)), loader=LOADER)
        with open(self.d / ti.IMAGE, "r+b") as f:
            f.write(stick(tools))

    def test_a_fresh_stamp_names_the_image_and_its_drive(self):
        rec = ti.stamp(self.d, self.rows, "c" * 40)
        self.assertEqual(ti.check(self.d, json.loads(json.dumps(rec))), (self.d / ti.IMAGE, self.d / ti.DRIVE))
        self.assertIn("nonos-capsule-lua-test", rec["features"])

    def test_no_tier_named_means_no_models_drive(self):
        rec = ti.stamp(self.d, self.rows, "c")
        self.assertEqual((rec["models"], rec["models_drive"]), ([], None))
        self.assertIsNone(ti.models_drive(self.d, rec))

    def test_a_tier_named_stamps_the_models_drive_and_holds_it_to_its_role(self):
        rows = self.rows + [Row("m", "m.steps", ("--mem", "class-4g"), ("x",), (), models=("coder-1.5b",))]
        rec = json.loads(json.dumps(ti.stamp(self.d, rows, "c")))
        self.assertEqual((rec["models"], rec["models_drive"]), (["coder-1.5b"], ti.models.DRIVE))
        with self.assertRaisesRegex(ti.StampError, "no models drive at .*, for coder-1.5b"):
            ti.models_drive(self.d, rec)
        drive = self.d / ti.models.DRIVE
        drive.write_bytes(b"NONOSPKD" + b"\0" * 4 + (1).to_bytes(4, "little"))
        with self.assertRaisesRegex(ti.StampError, "no models drive"):
            ti.models_drive(self.d, rec)
        drive.write_bytes(b"NONOSPKD" + b"\0" * 4 + (2).to_bytes(4, "little"))
        self.assertEqual(ti.models_drive(self.d, rec), drive)
        with self.assertRaisesRegex(ti.StampError, "no models drive"):
            ti.models_drive(self.d, dict(rec, models_drive="elsewhere.img"))

    def test_an_image_rebuilt_since_the_stamp_is_refused(self):
        rec = ti.stamp(self.d, self.rows, "c")
        (self.d / ti.IMAGE).write_bytes(stick(tail=b"other"))
        with self.assertRaisesRegex(ti.StampError, "not the test image"):
            ti.check(self.d, rec)

    def test_a_missing_image_or_drive_or_stamp_is_refused(self):
        rec = ti.stamp(self.d, self.rows, "c")
        (self.d / ti.DRIVE).unlink()
        with self.assertRaisesRegex(ti.StampError, "packages drive"):
            ti.check(self.d, rec)
        with self.assertRaisesRegex(ti.StampError, "packages drive"):
            ti.check(self.d, dict(rec, drive="elsewhere.img"))
        (self.d / ti.IMAGE).unlink()
        with self.assertRaisesRegex(ti.StampError, "no target"):
            ti.check(self.d, rec)
        with self.assertRaisesRegex(ti.StampError, "not a test image stamp"):
            ti.check(self.d, [])
        with self.assertRaisesRegex(ti.StampError, "run make test-image"):
            ti.read(self.d)
        (self.d / ti.STAMP).write_text("{")
        with self.assertRaisesRegex(ti.StampError, "test-image.json"):
            ti.read(self.d)

    def test_an_image_with_no_tools_partition_is_refused(self):
        self.lay(tools=False)
        rec = ti.stamp(self.d, self.rows, "c")
        with self.assertRaisesRegex(ti.StampError, "not a sealed stick image: .*no NONOS-TOOLS"):
            ti.check(self.d, rec)
        fixture.image(self.d / ti.IMAGE, fixture.kernel(body=loads(100 << 20)))
        rec = ti.stamp(self.d, self.rows, "c")
        with self.assertRaisesRegex(ti.StampError, "not a sealed stick image"):
            ti.check(self.d, rec)

    def test_every_boot_is_the_sealed_stick_with_a_new_tpm(self):
        self.assertEqual(ti.machine_args(()), ["--stick", "--fresh"])
        self.assertEqual(ti.machine_args(("--smp", "1", "--fresh")), ["--stick", "--smp", "1", "--fresh"])

    def test_the_stamp_holds_the_least_memory_of_the_image_kernel(self):
        rec = ti.stamp(self.d, self.rows, "c")
        kernel = fixture.kernel(body=loads(100 << 20))
        held = (kernel_fit.FIRMWARE_MIB << 20) + len(kernel) + (100 << 20) + len(LOADER)
        self.assertEqual(rec["least_memory_mib"], kernel_fit.least_memory(held, *kernel_fit.need(ROOT)))
        self.assertEqual(rec["least_memory_mib"], 1084, "no store on the stand-in: nothing copied")
        self.assertEqual(rec["kernel_mib"], len(kernel) >> 20)

    def test_an_image_with_no_loader_is_not_stamped(self):
        fixture.image(self.d / ti.IMAGE, fixture.kernel(body=loads(100 << 20)))
        with open(self.d / ti.IMAGE, "r+b") as f:
            f.seek(fixture.ESP_MB << 20)
            esp = bytearray(f.read(1 << 20))
            at = esp.find(b"BOOTX64 EFI")
            esp[at:at + 1] = b"\xe5"
            f.seek(fixture.ESP_MB << 20)
            f.write(esp)
        with self.assertRaisesRegex(ti.StampError, "no loader to measure: no EFI/BOOT/BOOTX64.EFI"):
            ti.stamp(self.d, self.rows, "c")

    def test_the_stamp_holds_the_kernel_file_size_rounded_down(self):
        class Kernel:
            def __len__(self):
                return (300 << 20) + 5
        from unittest import mock
        with mock.patch.object(ti, "kernel_of", lambda root: Kernel()), \
                mock.patch.object(ti, "least_memory_mib", lambda root: 433):
            rec = ti.stamp(self.d, self.rows, "c")
        self.assertEqual((rec["least_memory_mib"], rec["kernel_mib"]), (433, 300))

    def test_an_image_with_no_kernel_is_not_stamped(self):
        (self.d / ti.IMAGE).write_bytes(b"img")
        with self.assertRaisesRegex(ti.StampError, "no kernel to measure"):
            ti.stamp(self.d, self.rows, "c")

    def test_an_image_for_a_row_of_the_medium_lays_the_bundle(self):
        rows = [Row("a", "a.steps", (), ("x",), ("y",), (), False, images=("telegram-desktop",))]
        args = ti.build_args(rows)
        self.assertEqual(args[args.index("--toolchain") + 1], f"linux={ti.MEDIUM_TREE}")
        self.assertNotIn("--toolchain", ti.build_args([Row("a", "a.steps", (), ("x",), ("y",), (), False)]))

    def test_an_image_with_no_drive_needs_none(self):
        rows = [Row("a", "a.steps", (), ("x",), ("y",), (), False)]
        rec = ti.stamp(self.d, rows, "c")
        self.assertIsNone(rec["drive"])
        self.assertNotIn("--rust-drive", ti.build_args(rows))
        self.assertEqual(ti.check(self.d, rec), (self.d / ti.IMAGE, None))


class ShippedAcpi(unittest.TestCase):
    """Every image builds the ACPI service power-only (its Capsule.mk), which
    reads no thermal zone and runs no fan: the rows test that build, and none
    expects a cooling line it never says."""

    def test_the_rows_test_the_power_only_build_that_ships(self):
        mk = (ROOT / "userland/capsule_acpi/Capsule.mk").read_text()
        self.assertIn("release-power-only", mk)
        rows = tomllib.loads((ROOT / "tools/nonos_test_image/rows.toml").read_text())["row"]
        cooling = ("thermal hottest", "thermal zones=", "[ACPI] fan ", "[ACPI] Fan ", "slow down")
        for row in rows:
            for c in row["pass"]:
                kind, _, text = c.partition(":")
                with self.subTest(row=row["id"], check=c):
                    self.assertFalse(kind != "none" and any(w in text for w in cooling),
                                     "a cooling line the shipped build never says")
        shipped = next(r for r in rows if r["id"] == "acpi-power-only")
        self.assertIn("line:[ACPI] build: power only", shipped["pass"])
        self.assertIn("line:[SHELL] power off asked: Power Off or Cancel", shipped["pass"])


class SmallMemory(unittest.TestCase):
    """Below the kernel file the loader refuses the kernel once; the ACPI
    service and the one-core rows are judged on the least memory the stamp
    measured for the image: no row names a fixed memory the kernel can
    outgrow."""

    def test_the_small_rows_split_at_the_least_memory(self):
        rows = {r["id"]: r for r in tomllib.loads((ROOT / ti.REGISTRY).read_text())["row"]}
        refused, least = rows["acpi-small-refused"], rows["acpi-small"]
        self.assertEqual(refused["machine"][-2:], ["--mem", "below-least"])
        self.assertIn("line:[FATAL] kernel not read", refused["pass"])
        self.assertIn("most:1:[BOOT] NONOS Bootloader", refused["pass"])
        self.assertEqual(least["machine"][-2:], ["--mem", "least"])
        self.assertIn("line:[ACPI] first publish pass done", least["pass"])

    def test_no_row_names_a_fixed_memory(self):
        for row in tomllib.loads((ROOT / ti.REGISTRY).read_text())["row"]:
            machine = row.get("machine", [])
            for i, arg in enumerate(machine[:-1]):
                if arg == "--mem":
                    with self.subTest(row=row["id"]):
                        self.assertIn(machine[i + 1], ("least", "below-least", "short", *ti.CLASS_MEM))

    def test_too_little_memory_for_the_system_is_said_by_the_loader(self):
        rows = {r["id"]: r for r in tomllib.loads((ROOT / ti.REGISTRY).read_text())["row"]}
        short = rows["memory-short-refused"]
        self.assertEqual(short["machine"][-2:], ["--mem", "short"])
        self.assertTrue(short["alone"])
        self.assertIn("line:[FATAL] too little memory", short["pass"])
        self.assertIn("regex:Too little memory: [0-9]+ MiB here, [0-9]+ MiB needed", short["pass"])
        self.assertIn("none:Handoff OK", short["pass"])


if __name__ == "__main__":
    unittest.main()


class InstalledSoftware(unittest.TestCase):
    """A row that installs an app from the store and runs it chooses, at the
    setup screen that asks, to let software installed here run: the default
    is NONOS software alone, and the install then stops by design."""

    def test_each_installing_row_chooses_installed_software(self):
        root = Path(__file__).resolve().parents[2]
        rows = tomllib.loads((Path(__file__).parent / "rows.toml").read_text())["row"]
        asked = "then:[SETUP] screen 13 of 14: local software"
        for r in rows:
            lines = [l.strip() for l in (root / r["steps"]).read_text().splitlines()
                     if l.strip() and not l.strip().startswith("#")]
            if not any("[LINUX] installed" in l for l in lines):
                continue
            at = [i for i, l in enumerate(lines) if l.startswith(asked)]
            for i in at:
                self.assertEqual(lines[i + 1], "key:down", f"{r['id']}: {lines[i + 1]}")

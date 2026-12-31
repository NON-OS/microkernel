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
"""The run on a made-up machine: the order of the stages, what is skipped and
what goes on after a failure, the disk that stops it, --from, the image built
once for a commit, the limit of a stage, the table; the walk of a boot's
blocks and its verdict; and the dry run held to this tree, then to a tree
with a fault planted, each of which it names. No build and no boot."""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

from nonos_full_run import boot, doctor, run, stages as st, tree

ROOT = st.ROOT


class FakeHost(run.Host):
    """A machine whose stages end as `codes` says (0 when it says nothing),
    with `free` GB of disk at each look, and an image make full leaves."""

    def __init__(self, root, codes=None, free=(500,), late=(), commit="c0ffee" * 6, dirty=False):
        super().__init__(root)
        self.codes, self.free, self.late = codes or {}, list(free), set(late)
        self.started, self._commit, self._dirty, self.t = [], commit, dirty, 0.0

    def free_gb(self):
        return self.free.pop(0) if len(self.free) > 1 else self.free[0]

    def commit(self):
        return self._commit

    def dirty(self):
        return self._dirty

    def clock(self):
        self.t += 61
        return self.t

    def launch(self, cmd, env, log, limit):
        name = cmd[cmd.index("--child") + 1] if "--child" in cmd else ("doctor" if "doctor" in cmd else "build")
        self.started.append((name, env))
        log.parent.mkdir(parents=True, exist_ok=True)
        log.write_text("")
        if name == "build":
            image = self.root / st.FULL_IMAGE
            image.parent.mkdir(parents=True, exist_ok=True)
            image.write_bytes(b"image of " + self._commit.encode())
        if name not in st.SHELL:
            (log.parent / "verdict.json").write_text(json.dumps({"items": [["python", "pass"]], "why": "why it failed"}))
        return self.codes.get(name, 0), name in self.late


def results(host, start="doctor", limits=None):
    out = host.root / "out"
    return {r.stage: r for r in run.run(host, out, limits or st.Limits(), start, say=lambda *_: None)}


class Order(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.root)

    def test_every_stage_runs_in_order_and_the_run_passes(self):
        host = FakeHost(self.root)
        got = results(host)
        self.assertEqual([n for n, _ in host.started], list(st.NAMES))
        self.assertTrue(run.passed(got.values()))
        self.assertEqual(got["terminal"].items, [("python", "pass")])

    def test_a_failed_doctor_stops_everything_after_it(self):
        got = results(FakeHost(self.root, {"doctor": 2}))
        self.assertEqual(got["doctor"].result, "fail")
        self.assertEqual({got[n].result for n in st.NAMES[1:]}, {"skipped"})

    def test_a_failed_terminal_lets_the_rest_go_on(self):
        host = FakeHost(self.root, {"terminal": 1})
        got = results(host)
        self.assertEqual(got["terminal"].result, "fail")
        self.assertEqual(got["terminal"].note, "why it failed")
        self.assertEqual([got[n].result for n in ("apps", "install", "installed", "again")], ["pass"] * 4)
        self.assertFalse(run.passed(got.values()))

    def test_a_failed_install_skips_the_boots_of_its_disk(self):
        got = results(FakeHost(self.root, {"install": 1}))
        self.assertEqual((got["installed"].result, got["installed"].note), ("skipped", "needs install"))
        self.assertEqual(got["again"].result, "skipped")
        self.assertEqual(got["apps"].result, "pass")

    def test_a_stage_past_its_limit_fails_and_says_so(self):
        got = results(FakeHost(self.root, late={"boot"}))
        self.assertEqual(got["boot"].result, "fail")
        self.assertIn("limit of 30 min", got["boot"].note)
        self.assertEqual(got["terminal"].result, "skipped")

    def test_the_build_needs_its_disk_before_it_starts(self):
        got = results(FakeHost(self.root, free=(149,)))
        self.assertEqual(got["build"].result, "stopped")
        self.assertIn("149 GB free, below 150 GB", got["build"].note)
        self.assertEqual({got[n].result for n in st.NAMES[2:]}, {"not run"})
        self.assertEqual(got["doctor"].result, "pass", "the doctor only looks, whatever the disk")

    def test_the_run_stops_itself_when_the_disk_runs_low_between_stages(self):
        host = FakeHost(self.root, free=(500, 500, 99))
        got = results(host)
        self.assertEqual(got["boot"].result, "pass")
        self.assertEqual(got["terminal"].result, "stopped")
        self.assertEqual({got[n].result for n in st.NAMES[4:]}, {"not run"})
        self.assertNotIn("apps", [n for n, _ in host.started])

    def test_from_takes_the_stages_before_as_done(self):
        host = FakeHost(self.root)
        got = results(host, "installed")
        self.assertEqual([got[n].result for n in st.NAMES[:6]], ["kept"] * 6)
        self.assertEqual([n for n, _ in host.started], ["installed", "again"])

    def test_the_image_of_a_commit_is_built_once(self):
        first = FakeHost(self.root)
        results(first)
        again = FakeHost(self.root)
        got = results(again)
        self.assertNotIn("build", [n for n, _ in again.started])
        self.assertIn("not built again", got["build"].note)
        self.assertEqual(got["build"].result, "pass")
        other = FakeHost(self.root, commit="beef" * 10)
        results(other)
        self.assertIn("build", [n for n, _ in other.started], "another commit is built")

    def test_a_changed_tree_is_built_and_its_image_not_kept_for_the_commit(self):
        results(FakeHost(self.root))
        host = FakeHost(self.root, dirty=True)
        got = results(host)
        self.assertIn("build", [n for n, _ in host.started])
        self.assertIn("not kept", got["build"].note)

    def test_an_image_changed_since_its_stamp_is_built_again(self):
        results(FakeHost(self.root))
        (self.root / st.FULL_IMAGE).write_bytes(b"another image")
        host = FakeHost(self.root)
        results(host)
        self.assertIn("build", [n for n, _ in host.started])

    def test_a_build_that_leaves_no_image_fails(self):
        class NoImage(FakeHost):
            def launch(self, cmd, env, log, limit):
                got = super().launch(cmd, env, log, limit)
                (self.root / st.FULL_IMAGE).unlink(missing_ok=True)
                return got
        got = results(NoImage(self.root))
        self.assertEqual(got["build"].result, "fail")
        self.assertIn("no target/dev", got["build"].note)

    def test_the_build_takes_at_most_the_cores_asked(self):
        host = FakeHost(self.root)
        results(host, limits=st.Limits(cores=8))
        env = dict(host.started)["build"]
        self.assertEqual(env["NONOS_JOBS"], "8")
        self.assertLessEqual(int(env["NONOS_BUILD_JOBS"]) * int(env["NONOS_BUILD_CORES"]), 8)

    def test_the_table_has_a_row_for_each_stage_and_its_items(self):
        got = run.run(FakeHost(self.root, {"apps": 1}), self.root / "out", st.Limits(), say=lambda *_: None)
        lines = run.table(got)
        self.assertEqual(lines[0].split(), ["stage", "result", "time", "log"])
        rows = [l for l in lines[1:] if not l.startswith("  ")]
        self.assertEqual([r.split()[0] for r in rows], list(st.NAMES))
        self.assertTrue(any(l.startswith("apps") and " fail " in l and "apps/run.log" in l for l in rows))
        self.assertIn("  python: pass", lines)
        self.assertRegex(rows[0], r" \d:\d\d:\d\d ")


class Launch(unittest.TestCase):
    def test_a_stage_past_its_limit_is_ended_with_all_it_started(self):
        with tempfile.TemporaryDirectory() as d:
            host = run.Host(d)
            began = time.monotonic()
            code, late = host.launch(["sh", "-c", "sleep 60 & sleep 60"], {}, Path(d, "x/run.log"), 1)
            self.assertTrue(late)
            self.assertLess(time.monotonic() - began, 30)

    def test_what_a_stage_prints_is_in_its_log(self):
        with tempfile.TemporaryDirectory() as d:
            code, late = run.Host(d).launch(["sh", "-c", "echo said; exit 3"], {}, Path(d, "x/run.log"), 30)
            self.assertEqual((code, late), (3, False))
            self.assertEqual(Path(d, "x/run.log").read_text(), "said\n")


def steps_ran(failing=()):
    seen = []

    def take(q, s, out, serial):
        seen.append(s)
        return s not in failing
    return take, seen


class Walk(unittest.TestCase):
    blocks = (st.Block(("a", "b")), st.Block(("c1", "c2"), "first"), st.Block(("d",), "second"))

    def test_an_item_that_fails_is_said_and_the_next_is_taken(self):
        take, seen = steps_ran({"c1"})
        ok, got = boot.walked(None, self.blocks, None, None, take, say=lambda *_: None)
        self.assertTrue(ok)
        self.assertEqual(got, [("first", "fail at c1"), ("second", "pass")])
        self.assertEqual(seen, ["a", "b", "c1", "d"])

    def test_a_way_there_that_fails_ends_the_walk(self):
        take, seen = steps_ran({"a"})
        ok, got = boot.walked(None, self.blocks, None, None, take, say=lambda *_: None)
        self.assertEqual((ok, got, seen), (False, [], ["a"]))

    def test_each_wait_is_slowed_on_an_emulated_machine(self):
        take, seen = steps_ran()
        boot.walked(None, self.blocks, None, None, take, 3, lambda s, k: f"{s}*{k}", say=lambda *_: None)
        self.assertEqual(seen[0], "a*3")


class Judged(unittest.TestCase):
    boot_ = st.Boot((), (), "disk", False, True, never=("[SETUP] screen 1 of 14",))

    def judge(self, ok=True, got=(), held=True, text="", crashes=lambda t: []):
        return boot.judged(self.boot_, ok, list(got), held, text, crashes)

    def test_a_boot_that_held_to_everything_passes(self):
        self.assertEqual(self.judge(), (True, ""))

    def test_each_fault_fails_the_boot(self):
        self.assertFalse(self.judge(ok=False)[0])
        self.assertIn("python", self.judge(got=[("python", "fail at x")])[1])
        self.assertIn("power itself off", self.judge(held=False)[1])
        self.assertIn("screen 1 of 14", self.judge(text="[SETUP] screen 1 of 14: welcome")[1])
        self.assertIn("crash", self.judge(crashes=lambda t: ["[PANIC] x"])[1])


class Limits(unittest.TestCase):
    def test_ports_are_a_range_of_unprivileged_ports(self):
        self.assertEqual(st.ports("4400-4409"), (4400, 4409))
        for bad in ("4400", "80-90", "4409-4400", "a-b", "4400-70000"):
            with self.assertRaises(ValueError, msg=bad):
                st.ports(bad)

    def test_the_ports_a_machine_opens_are_read_from_its_flags(self):
        self.assertEqual(st.opened(("--stick", "--net", "off")), [])
        self.assertEqual(st.opened(("--forward", "2222:2222", "--forward=4401:80", "--vnc", "1")), [2222, 4401, 5901])

    def test_no_boot_of_the_run_opens_a_port(self):
        for name in st.NAMES[2:]:
            self.assertEqual(st.opened(st.boot_of(name, 8).machine), [], name)

    def test_every_boot_takes_the_cores_asked(self):
        for name in st.NAMES[2:]:
            m = st.boot_of(name, 4).machine
            self.assertEqual(m[m.index("--smp") + 1], "4", name)

    def test_the_image_boots_as_a_stick_and_its_disk_alone(self):
        for name in ("boot", "terminal", "apps", "install"):
            self.assertIn("--stick", st.boot_of(name, 8).machine, name)
        for name in ("installed", "again"):
            self.assertIn("--installed", st.boot_of(name, 8).machine, name)
            self.assertTrue(st.boot_of(name, 8).held, name)

    def test_every_boot_has_an_iommu(self):
        for name in ("boot", "terminal", "apps", "install", "installed", "again"):
            self.assertIn("iommu=intel", st.boot_of(name, 8).machine, name)

    def test_the_installed_disk_boots_on_virtio_blk(self):
        for name in ("installed", "again"):
            m = st.boot_of(name, 8).machine
            self.assertEqual(m[m.index("--lane") + 1], "target=virtio-blk", name)
        self.assertNotIn("target=virtio-blk", st.boot_of("install", 8).machine)


class Walks(unittest.TestCase):
    """The keys of the install boot and of the installed disk are those the
    image answers: setup hands the screen to the installer only when its
    mode is Install (src/userspace/init/supervisor/after_setup.rs), and the
    installed system asks for a new lock passphrase at its first start."""

    @staticmethod
    def walk(name, block=0):
        return list(st.boot_of(name, 8).blocks[block].steps)

    def test_the_install_boot_takes_install_in_setup(self):
        steps = self.walk("install")
        self.assertTrue(steps[0].startswith("until:[SETUP-WIZARD] capsule spawned"), "no boot menu keys first")
        lock = steps.index("then:[SETUP] screen 5 of 14: lock:300")
        mode = steps.index("then:[SETUP] screen 6 of 14: mode:300")
        nxt = steps.index("then:[SETUP] screen 7 of 14: network:300")
        self.assertFalse([s for s in steps[lock:mode] if s.startswith("type:")], "Install takes no passphrase")
        keys = [s for s in steps[mode:nxt] if s.startswith("key:")]
        self.assertEqual(keys, ["key:end", "key:ret"], "End takes Install, the last mode")
        self.assertTrue(any(s.startswith("then:[INSTALL] done:") for s in steps))

    def test_the_installer_reaches_confirm_before_the_word(self):
        steps = self.walk("install")
        done = steps.index("then:[SETUP] screen 14 of 14: review:300")
        word = steps.index("type:rget")
        shots = [s for s in steps[done:word] if s.startswith("shot:") and s != "shot:review"]
        self.assertEqual(shots, ["shot:welcome", "shot:proofs", "shot:disks", "shot:confirm"])
        # Setup's last Enter, then one Enter per screen, each once the screen is said.
        walk = [s for s in steps[done + 1:word] if s == "key:ret" or s.startswith("then:[INSTALL] screen")]
        self.assertEqual(walk, ["key:ret", "then:[INSTALL] screen 1: welcome:600",
                                "key:ret", "then:[INSTALL] screen 2: proofs:60",
                                "key:ret", "then:[INSTALL] screen 3: disks:120",
                                "key:ret", "then:[INSTALL] screen 4: confirm:120"])
        self.assertFalse([s for s in steps[done:word] if s.startswith("wait:")], "no key waits on a clock")
        held = steps.index("logged:[INSTALL] keyboard: held:60")
        self.assertLess(held, steps.index("key:ret", held), "no key before the keyboard is held")

    def test_the_first_installed_start_sets_the_passphrase_twice(self):
        steps = self.walk("installed")
        asked = steps.index("then:[SHELL] lock passphrase: asked:900")
        kept = steps.index("then:[SHELL] lock passphrase: kept on disk:300")
        self.assertEqual(steps[asked:kept].count(f"type:{st.WORD}"), 2)
        self.assertFalse([s for s in steps if "lock screen up" in s], "the first start has no lock to open")

    def test_the_second_start_opens_the_lock_with_the_kept_word(self):
        steps = self.walk("again")
        up = steps.index("then:[SHELL] lock screen up:900")
        self.assertEqual(steps[up + 1], f"type:{st.WORD}")


class DryRun(unittest.TestCase):
    def test_the_plan_holds_to_this_tree(self):
        self.assertEqual(tree.problems(ROOT), [])

    def test_the_dry_run_prints_every_stage_and_exits_zero(self):
        r = subprocess.run([sys.executable, str(ROOT / "tools/nonos-full-run"), "--dry-run"], cwd=ROOT,
                           capture_output=True, text=True, timeout=300)
        self.assertEqual(r.returncode, 0, r.stdout[-2000:] + r.stderr)
        for name in st.NAMES:
            self.assertRegex(r.stdout, rf"(?m)^{name}: .*at most \d+ min; log ")
        self.assertIn("qemu: nix run .#qemu -- --image", r.stdout)
        self.assertIn("item cargo build of ripgrep 15, offline: 16 steps", r.stdout)
        self.assertIn("the plan holds to the tree", r.stdout)

    def test_from_a_later_stage_needs_the_image_of_the_commit(self):
        r = subprocess.run([sys.executable, str(ROOT / "tools/nonos-full-run"), "--from", "terminal",
                            "--out", tempfile.mkdtemp()], cwd=ROOT, capture_output=True, text=True, timeout=120,
                           env=dict(os.environ, HOME=tempfile.mkdtemp()))
        if (ROOT / run.STAMP).exists():
            self.skipTest("this checkout has a stamped image")
        self.assertEqual(r.returncode, 2)
        self.assertIn("run --from build", r.stderr)


def item(**kw):
    base = dict(stage="terminal", name="x", program="cpython", steps=("type:cpython", "key:ret"))
    base.update(kw)
    return st.Item(**{k: tuple(v) if isinstance(v, list) else v for k, v in base.items()})


class Planted(unittest.TestCase):
    """The dry run names each fault planted in the items it is given."""

    def problems(self, *extra):
        return tree.problems(ROOT, all_items=[*st.items(), *extra])

    def test_a_step_nonos_drive_does_not_take(self):
        self.assertTrue(any("not a key name" in p for p in self.problems(item(steps=("key:Not A Key",)))))

    def test_a_line_no_source_prints(self):
        bad = self.problems(item(steps=("until:[SETUP] screen 2 of 14: time zoon:60",)))
        self.assertTrue(any("time zoon" in p for p in bad), bad)

    def test_a_line_the_item_says_it_prints_itself_is_taken(self):
        self.assertEqual(self.problems(item(steps=("until:zz own line:60",), own=("zz own line",))), [])

    def test_a_name_kill_does_not_find(self):
        bad = self.problems(item(steps=("type:kill wallet_nonos",)))
        self.assertTrue(any("kill finds no service" in p for p in bad), bad)

    def test_a_program_the_terminal_does_not_run(self):
        bad = self.problems(item(program="nosuchtool"))
        self.assertTrue(any("nosuchtool" in p for p in bad), bad)

    def test_an_item_with_neither_steps_nor_why(self):
        bad = self.problems(item(steps=()))
        self.assertTrue(any("neither steps nor why" in p for p in bad), bad)

    def test_a_flag_the_machine_does_not_take_and_a_port_outside_the_range(self):
        bad = tree.machine_problems(("--nosuch", "--lane", "nolane", "--forward", "2222:22"), ROOT, (4400, 4409))
        self.assertEqual(len(bad), 3, bad)

    def test_the_lines_of_the_tree_hold_and_a_misspelt_one_does_not(self):
        good = ["until:[SETUP] screen 14 of 14: review:60", "then:[TERM-OPEN] Settings opened:60"]
        bad = ["then:[TERM-OPEN] Settngs opened:60", "until:[NONOS] Handoff KO:60", "none:[FOO] bar:60"]
        boot = st.Boot((), (st.Block(tuple(good + bad), "lines"),), "s", True)
        self.assertEqual([t for _, t in tree.unprinted({"x": boot})],
                         ["[TERM-OPEN] Settngs opened", "[NONOS] Handoff KO", "[FOO] bar"])

    def test_a_line_is_printed_by_the_full_image_and_never_by_a_private_run(self):
        # The image's own rule: the full set's capsules are in it, a line
        # the steps' own command prints is no source's, and a line a run of
        # the Linux personality prints never reaches serial.
        own = st.Block(("type:wasm3 /apps/hello.wasm", "until:WASM OWNMARK:60"), "own", own=("WASM OWNMARK",))
        linux = st.Block(("type:linux --box offline sh -c 'echo PRIVMARK1'", "until:PRIVMARK1:60"), "linux")
        typed = st.Block(('type:echo "TYPEDMARK1"', "until:TYPEDMARK1:60"), "typed")
        boot = st.Boot((), (own, linux, typed), "s", True)
        self.assertEqual(tree.unprinted({"x": boot}), [("x: linux", "PRIVMARK1")])
        self.assertTrue({"nonos-capsule-tide", "nonos-capsule-city"} <= tree.image_features())



class Doctor(unittest.TestCase):
    """The doctor stage makes the language images the stick lacks itself."""

    def stage(self, make=0, before=(), after=()):
        calls, said, looks = [], [], [list(before), list(after)]

        def call(argv, cwd=None):
            calls.append(argv)
            return make if argv[0] == "make" else 0

        code = doctor.run(ROOT, call, said.append, lambda _root: looks.pop(0) if looks else [])
        return code, calls, said

    def test_a_failed_make_doctor_ends_the_stage_and_makes_nothing(self):
        code, calls, _ = self.stage(make=2, before=["gcc"])
        self.assertEqual(code, 2)
        self.assertEqual(len(calls), 1)

    def test_a_stick_with_every_image_makes_nothing(self):
        code, calls, said = self.stage()
        self.assertEqual((code, len(calls)), (0, 1))
        self.assertIn("holds its pin", said[-1])

    def test_a_missing_image_is_made_by_the_mirror_folder_and_its_cost_said(self):
        code, calls, said = self.stage(before=["gcc", "rust"], after=[])
        self.assertEqual(code, 0)
        made = calls[1]
        self.assertTrue(made[1].endswith("tools/nonos-mirror-folder"), made)
        self.assertEqual(made[made.index("--out") + 1], str(ROOT / "target/mirror"))
        self.assertEqual([made[i + 1] for i, a in enumerate(made) if a == "--only"], ["gcc", "rust"])
        self.assertTrue(said[0].startswith("doctor: making the image of gcc: about "), said)
        self.assertIn("MB on disk", said[0])
        self.assertIn("2 image(s) to make", said[2])
        self.assertIn("made gcc, rust", said[-1])

    def test_an_image_still_not_its_pin_fails_the_stage_and_says_which(self):
        code, _, said = self.stage(before=["go"], after=["go"])
        self.assertEqual(code, 1)
        self.assertIn("still not their pins: go", said[-1])

    def test_the_stage_runs_the_doctor_of_this_tree_as_its_child(self):
        argv, env = run.command("doctor", Path("/x"), st.Limits())
        self.assertEqual((argv[-2:], env), (["--child", "doctor"], {}))
        self.assertEqual(set(doctor.COST), {"gcc", "clang23", "go", "rust", "nodejs", "python3"})


if __name__ == "__main__":
    unittest.main()

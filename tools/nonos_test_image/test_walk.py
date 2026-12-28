# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The walk of every row with no machine: a stand-in machine prints each
step to a serial log, and fails, raises, goes away or never comes up where
a test says. Every row gets exactly one record, no row runs twice, a lost
machine costs a boot and not the rows after, and one row's output never
satisfies another's wait."""

import io
import ipaddress
import json
import os
import random
import socket
import sys
import tempfile
import threading
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

from nonos_test_image.judge import verdict  # noqa: E402
from nonos_test_image.rows import (AUTO_LOCK_OFF, BETWEEN, LEAVE_SETTINGS, LINUX_START, LINUX_STEPS, UNLOCK,  # noqa: E402
                                   RegistryError, Row, bodies, load, plan)
import nonos_test_image as ti  # noqa: E402
from nonos_test_image.walk import (RETRIES, groups, machine_output, summary, table, walk, walk_all, walk_kept,  # noqa: E402
                                   walk_side_by_side)

PRE = ("until:Capsules spawned:600", "key:ctrl+grave_accent", "wait:5")
# The [BOX] line of the Linux program each boot of the default machine
# starts, as the Terminal writes it when the program ran, and when the
# kernel refused it.
STARTED = "[BOX] v=2 preset=offline refused=0 started=yes exit=43 source=capsule_linux"
REFUSED = "[BOX] v=2 preset=offline refused=0 started=no exit=2 source=capsule_linux"


class Machine:
    """Boots a stand-in machine per open_boot; `fail`, `boom` and `gone`
    name steps that do not happen, raise, or end the machine; `dead` names
    boot numbers that never come up; `once` makes a `gone` step end the
    machine on its first take only."""

    def __init__(self, out, fail=(), boom=(), gone=(), dead=(), once=False, said=None, locks=(), fail_once=(),
                 box=STARTED):
        self.said, self.locks, self.fail_once, self.box = said or {}, set(locks), set(fail_once), box
        self.out, self.fail, self.boom, self.gone, self.dead, self.once = out, set(fail), set(boom), set(gone), set(dead), once
        self.taken, self.boots, self.closed = [], 0, 0
        self.serial = None

    def open_boot(self, boot, n, folder):
        self.boots += 1
        if n in self.said:
            qemu, serial = self.said[n]
            Path(folder, "qemu.log").write_text(qemu)
            Path(folder, "serial.log").write_text(serial)
        if n in self.dead:
            raise TimeoutError("no QMP socket")
        self.serial = os.path.join(folder, "serial.log")
        open(self.serial, "w").close()
        return "q", self.serial, self.close

    def close(self):
        self.closed += 1

    def alive(self, q):
        return None

    def step(self, q, s, rowdir, serial):
        assert isinstance(rowdir, Path), "a folder is a Path, as nonos-drive's steps take it"
        self.taken.append(s)
        with open(serial, "a") as f:
            # A step that waits for a shell line is no such line itself.
            f.write(f"did {s.replace('[SHELL]', '(SHELL)')}\n")
            if s == PRE[0]:
                f.write("[INIT] spawned name=desktop_shell pid 7\n")
            if s in self.locks:
                f.write("[SHELL] lock screen up\n")
            if s == LINUX_STEPS[0] and self.box:
                f.write(self.box + "\n")
            if s == UNLOCK[1] and UNLOCK[2] not in self.fail:
                f.write("[SHELL] lock screen: unlocked\n")
        if s in self.gone:
            if self.once:
                self.gone.discard(s)
            raise ConnectionResetError("monitor closed")
        if s in self.boom:
            raise RuntimeError("the step broke")
        if s in self.fail_once:
            self.fail_once.discard(s)
            return False
        return s not in self.fail


def rows(*ids, pre=PRE, machine=()):
    return [Row(i, f"{i}.steps", tuple(machine), tuple(pre), (f"type:{i}",), judge=(f"line:did type:{i}",)) for i in ids]


def lone(rid, steps):
    return Row(rid, f"{rid}.steps", ("--fresh",), tuple(steps), (), judge=("line:did ",))


class Walk(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.top = d.name
        self.out = tempfile.mkdtemp(dir=self.top)
        self.tick = [0.0]

    def run_walk(self, boots, m, retries=RETRIES):
        res = io.StringIO()
        clock = lambda: self.tick[0]
        sleep = lambda s: self.tick.__setitem__(0, self.tick[0] + s)
        recs = walk(boots, m.open_boot, m.step, res, self.out, retries=retries,
                    clock=clock, sleep=sleep, monotonic=clock, alive=m.alive)
        self.assertEqual([json.loads(l) for l in res.getvalue().splitlines()], recs)
        self.assertEqual(m.closed, m.boots - len(m.dead & set(range(1, m.boots + 1))), "every machine up is closed")
        return {r["row"]: r for r in recs}

    def test_one_boot_runs_the_prelude_once_and_every_row(self):
        m = Machine(self.out)
        recs = self.run_walk(plan(rows("a", "b", "c")), m)
        self.assertEqual({k: (v["status"], v["boot"]) for k, v in recs.items()},
                         {"a": ("pass", 1), "b": ("pass", 1), "c": ("pass", 1)})
        self.assertEqual(m.taken.count(PRE[0]), 1)
        self.assertEqual(m.boots, 1)
        self.assertEqual(m.taken.count(BETWEEN[0]), 2, "the Ctrl-C comes before every row but the first")
        self.assertTrue(os.path.isfile(os.path.join(self.out, "boot-1", "prelude.json")))
        self.assertTrue(os.path.isfile(os.path.join(self.out, "boot-1", "evidence.jsonl")))

    def test_a_shared_prelude_ends_with_auto_lock_off_and_a_lone_row_has_none(self):
        m = Machine(self.out)
        self.run_walk(plan(rows("a", "b") + [lone("e", ["shot:e"])]), m)
        self.assertEqual(m.taken.count(AUTO_LOCK_OFF[-3]), 1, "once, for the shared boot alone")
        at = m.taken.index(PRE[-1])
        self.assertEqual(m.taken[at + 1:at + 1 + len(AUTO_LOCK_OFF)], list(AUTO_LOCK_OFF))
        self.assertNotIn(AUTO_LOCK_OFF[0], m.taken[m.taken.index("shot:e"):], "a lone row turns nothing off")
        self.assertEqual(m.taken.count(LEAVE_SETTINGS[0]), AUTO_LOCK_OFF.count(LEAVE_SETTINGS[0]), "no second close when the steps went through")

    def test_a_row_that_finds_the_lock_screen_says_so_and_the_rest_run(self):
        m = Machine(self.out, locks={"type:a"})
        recs = self.run_walk(plan(rows("a", "b", "c")), m)
        self.assertEqual({k: v["status"] for k, v in recs.items()}, {"a": "pass", "b": "fail", "c": "pass"})
        self.assertIn("found the lock screen up before its own steps", recs["b"]["reason"])
        self.assertIn("unlocked it for the rows after", recs["b"]["reason"])
        self.assertNotIn("type:b", m.taken, "nothing of the row is typed into the lock screen")
        self.assertEqual(m.taken.count(UNLOCK[0]), 1)

    def test_a_lock_the_passphrase_does_not_lift_is_said(self):
        m = Machine(self.out, locks={"type:a"}, fail={UNLOCK[2]})
        recs = self.run_walk(plan(rows("a", "b", "c")), m)
        self.assertEqual({k: v["status"] for k, v in recs.items()}, {"a": "pass", "b": "fail", "c": "fail"})
        self.assertIn("the passphrase did not unlock it", recs["c"]["reason"])

    def test_a_failing_row_leaves_the_rest_to_run(self):
        recs = self.run_walk(plan(rows("a", "b", "c")), Machine(self.out, fail={"type:b"}))
        self.assertEqual([recs[k]["status"] for k in "abc"], ["pass", "fail", "pass"])

    def test_a_lost_machine_costs_a_boot_and_no_row_runs_twice(self):
        m = Machine(self.out, gone={"type:b"})
        recs = self.run_walk(plan(rows("a", "b", "c", "d")), m)
        self.assertEqual({k: (v["status"], v["boot"]) for k, v in recs.items()},
                         {"a": ("pass", 1), "b": ("error", 1), "c": ("pass", 2), "d": ("pass", 2)})
        self.assertEqual(m.taken.count("type:b"), 1)
        self.assertEqual(m.taken.count("type:a"), 1)
        self.assertEqual(m.taken.count(PRE[0]), 2, "the second boot walks the prelude again")

    def test_rows_left_when_the_retries_run_out_are_skipped_with_why(self):
        m = Machine(self.out, gone={"type:a", "type:b"})
        recs = self.run_walk(plan(rows("a", "b", "c")), m)
        self.assertEqual({k: v["status"] for k, v in recs.items()}, {"a": "error", "b": "error", "c": "skipped"})
        self.assertIn("machine was gone", recs["c"]["reason"])
        self.assertEqual(m.boots, RETRIES + 1)

    def test_a_machine_that_never_comes_up_gets_one_more_boot(self):
        recs = self.run_walk(plan(rows("a")), Machine(self.out, dead={1}))
        self.assertEqual((recs["a"]["status"], recs["a"]["boot"]), ("pass", 2))

    def test_no_machine_at_all_is_an_error_with_the_machine_own_output(self):
        m = Machine(self.out, dead={1, 2}, said={2: ("qemu-system-x86_64: -drive file=stick.img: "
                                                     "Could not open 'stick.img'\n", "")})
        recs = self.run_walk(plan(rows("b", "c")), m)
        for rid in "bc":
            self.assertEqual(recs[rid]["status"], "error")
            self.assertIn("no machine came up: TimeoutError", recs[rid]["reason"])
            self.assertIn("QEMU last said: qemu-system-x86_64: -drive file=stick.img: Could not open",
                          recs[rid]["reason"])
            self.assertEqual(recs[rid]["machine_output"]["serial.log"], ["(empty)"])
            self.assertEqual(recs[rid]["machine_output"]["qemu.log"],
                             ["qemu-system-x86_64: -drive file=stick.img: Could not open 'stick.img'"])

    def test_a_machine_that_came_up_later_leaves_no_old_output_behind(self):
        m = Machine(self.out, dead={1}, gone={PRE[0]})
        recs = self.run_walk(plan(rows("b")), m)
        self.assertEqual(recs["b"]["status"], "skipped", "the last boot came up: its rows were not run")
        self.assertNotIn("machine_output", recs["b"])

    def test_only_the_last_lines_of_a_long_output_are_kept(self):
        Path(self.out, "qemu.log").write_text("".join(f"line {i}\n" for i in range(100)))
        got = machine_output(self.out)["qemu.log"]
        self.assertEqual((len(got), got[0], got[-1]), (40, "line 60", "line 99"))

    def test_a_folder_with_no_logs_says_none(self):
        self.assertEqual(machine_output(self.out), {"qemu.log": ["(none)"], "serial.log": ["(none)"]})

    def test_a_prelude_that_fails_takes_its_rows_to_another_boot_then_says_where_it_stopped(self):
        m = Machine(self.out, fail={PRE[0]})
        boots = plan(rows("a", "b") + [lone("e", ["shot:e"])])
        recs = self.run_walk(boots, m)
        self.assertEqual({k: v["status"] for k, v in recs.items()}, {"a": "skipped", "b": "skipped", "e": "pass"})
        self.assertIn("the prelude stopped at step 1 (until:Capsules spawned:600)", recs["a"]["reason"])
        self.assertEqual(m.boots, 2 + RETRIES, "the shared boot once more, then the lone row's")
        self.assertEqual(m.taken.count(PRE[0]), 1 + RETRIES)

    def test_a_prelude_that_fails_once_runs_its_rows_on_the_next_boot(self):
        m = Machine(self.out, fail_once={PRE[0]})
        recs = self.run_walk(plan(rows("a", "b")), m)
        self.assertEqual({k: (v["status"], v["boot"]) for k, v in recs.items()}, {"a": ("pass", 2), "b": ("pass", 2)})

    def test_auto_lock_left_on_closes_settings_runs_every_row_and_says_so(self):
        wait = next(s for s in AUTO_LOCK_OFF if s.startswith("until:Settings: first frame at"))
        m = Machine(self.out, fail={wait})
        recs = self.run_walk(plan(rows("a", "b")), m)
        self.assertEqual({k: (v["status"], v["boot"]) for k, v in recs.items()}, {"a": ("pass", 1), "b": ("pass", 1)})
        self.assertEqual(m.boots, 1, "no boot is taken again for it")
        said = recs["a"]["auto_lock"]
        self.assertIn(f"stopped at its step {AUTO_LOCK_OFF.index(wait) + 1} ({wait}): did not happen", said)
        self.assertEqual(recs["b"]["auto_lock"], said)
        at = m.taken.index(wait)
        self.assertEqual(m.taken[at + 1:at + 1 + len(LEAVE_SETTINGS)], list(LEAVE_SETTINGS), "Settings closed")
        with open(os.path.join(self.out, "boot-1", "prelude.json")) as f:
            self.assertEqual(json.load(f)["auto_lock"], said)

    def test_auto_lock_turned_off_leaves_the_records_as_they_were(self):
        m = Machine(self.out)
        recs = self.run_walk(plan(rows("a")), m)
        self.assertNotIn("auto_lock", recs["a"])
        with open(os.path.join(self.out, "boot-1", "prelude.json")) as f:
            self.assertEqual(json.load(f)["auto_lock"], "off")

    def test_a_machine_lost_while_turning_auto_lock_off_is_booted_again(self):
        m = Machine(self.out, gone={AUTO_LOCK_OFF[0]}, once=True)
        recs = self.run_walk(plan(rows("a")), m)
        self.assertEqual((recs["a"]["status"], recs["a"]["boot"]), ("pass", 2))
        self.assertNotIn("auto_lock", recs["a"])

    def test_a_prelude_that_loses_the_machine_is_booted_again(self):
        m = Machine(self.out, gone={PRE[1]}, once=True)
        recs = self.run_walk(plan(rows("a")), m)
        self.assertEqual((recs["a"]["status"], recs["a"]["boot"]), ("pass", 2))

    def test_a_row_alone_on_its_machine_runs_its_whole_steps(self):
        m = Machine(self.out)
        recs = self.run_walk(plan([lone("e", ["until:x:5", "shot:e"])]), m)
        self.assertEqual(recs["e"]["status"], "pass")
        self.assertEqual(m.taken, ["until:x:5", "shot:e"])

    def test_one_rows_output_never_meets_another_rows_wait(self):
        a = Row("a", "a.steps", (), PRE, ("type:SUMMARY total",), judge=("line:did type",))
        b = Row("b", "b.steps", (), PRE, ("type:quiet", "expect:SUMMARY total:5"), judge=("line:did type",))
        recs = self.run_walk(plan([a, b]), Machine(self.out))
        self.assertEqual((recs["a"]["status"], recs["b"]["status"]), ("pass", "fail"))

    def test_random_walks_give_each_row_one_record_and_run_none_twice(self):
        rnd = random.Random(31)
        for _ in range(150):
            ids = [f"r{i}" for i in range(rnd.randrange(1, 9))]
            rs = []
            for i in ids:
                pre = PRE if rnd.random() < .7 else PRE + ("shot:other",)
                rs.append(Row(i, f"{i}.steps", (), pre, () if rnd.random() < .15 else (f"type:{i}",),
                              judge=("line:did ",)))
            steps = [f"type:{i}" for i in ids]
            m = Machine(tempfile.mkdtemp(dir=self.top), fail={s for s in steps if rnd.random() < .2},
                        boom={s for s in steps if rnd.random() < .1}, gone={s for s in steps if rnd.random() < .15},
                        dead={n for n in range(1, 30) if rnd.random() < .1})
            self.out = m.out
            boots = plan(rs)
            recs = self.run_walk(boots, m)
            self.assertEqual(sorted(recs), sorted(ids))
            for s in steps:
                self.assertLessEqual(m.taken.count(s), 1, s)
            self.assertLessEqual(m.boots, len(boots) * (RETRIES + 1))
            for r in recs.values():
                self.assertIn(r["status"], ("pass", "fail", "error", "skipped"))
            counts, ok = summary(list(recs.values()))
            self.assertEqual(ok, all(r["status"] == "pass" and r["judged"] for r in recs.values()))
            self.assertEqual(sum(counts.values()), len(ids))


class Judged(Walk):
    def test_a_row_passes_only_on_what_its_own_span_printed(self):
        a = Row("a", "a.steps", (), PRE, ("type:a",), judge=("line:did type:a",))
        b = Row("b", "b.steps", (), PRE, ("type:b",), judge=("line:did type:a",))
        recs = self.run_walk(plan([a, b]), Machine(self.out))
        self.assertEqual((recs["a"]["status"], recs["b"]["status"]), ("pass", "fail"))
        self.assertIn("its tests did not pass: 'did type:a' was not printed", recs["b"]["reason"])
        self.assertEqual(recs["b"]["failed_step"]["step"], "pass: line:did type:a")

    def test_a_boot_line_is_read_from_the_whole_boot_up_to_the_row_end(self):
        early = f"boot:did {PRE[0]}"
        a = Row("a", "a.steps", (), PRE, ("type:a",), judge=("line:did type:a", "boot:did type:b"))
        b = Row("b", "b.steps", (), PRE, ("type:b",), judge=("line:did type:b", early))
        c = Row("c", "c.steps", (), PRE, ("type:c",), judge=("line:did type:c", "boot:never said"))
        recs = self.run_walk(plan([a, b, c]), Machine(self.out))
        self.assertEqual(recs["b"]["status"], "pass", "a line the machine said before the row is of the boot")
        self.assertEqual(recs["a"]["status"], "fail", "a line said after the row is not")
        self.assertIn("'did type:b' was not printed by the boot", recs["a"]["reason"])
        self.assertEqual(recs["c"]["status"], "fail", "a line the boot never said fails the row")
        self.assertIn("'never said' was not printed by the boot", recs["c"]["reason"])
        self.assertEqual(self.run_walk(plan([Row("d", "d.steps", (), PRE, ("type:d",), judge=(early.replace("boot:", "line:"),))]),
                                       Machine(self.out))["d"]["status"], "fail", "line: still reads the span alone")

    def test_a_row_judged_failed_fails_the_walk(self):
        recs = self.run_walk(plan(rows("a")), Machine(self.out))
        self.assertEqual(summary(list(recs.values())), ({"pass": 1}, True))
        self.assertEqual(summary([dict(recs["a"], judged=False)])[1], False, "a row not judged passes nothing")
        self.assertEqual(summary([])[1], False)

    def test_a_row_whose_ctrl_c_lost_the_machine_takes_the_next_boot(self):
        m = Machine(self.out, gone={BETWEEN[0]}, once=True)
        recs = self.run_walk(plan(rows("a", "b", "c")), m)
        self.assertEqual({k: (v["status"], v["boot"]) for k, v in recs.items()},
                         {"a": ("pass", 1), "b": ("pass", 2), "c": ("pass", 2)})
        self.assertEqual(m.taken.count("type:b"), 1)

    def test_a_ctrl_c_that_always_loses_the_machine_costs_a_boot_per_row(self):
        m = Machine(self.out, gone={BETWEEN[0]})
        recs = self.run_walk(plan(rows("a", "b", "c", "d")), m, retries=5)
        self.assertEqual({k: (v["status"], v["boot"]) for k, v in recs.items()},
                         {"a": ("pass", 1), "b": ("pass", 2), "c": ("pass", 3), "d": ("pass", 4)})
        m = Machine(self.out, gone={BETWEEN[0]})
        recs = self.run_walk(plan(rows("e", "f", "g")), m, retries=1)
        self.assertEqual({k: v["status"] for k, v in recs.items()}, {"e": "pass", "f": "pass", "g": "skipped"})
        self.assertIn("the Ctrl-C before it went wrong", recs["g"]["reason"])


def kept_rows():
    return [Row(rid, f"{rid}.steps", (), (f"type:{rid}",), (), judge=(f"line:did type:{rid}",), kept=k)
            for rid, k in (("kept-install", "install"), ("kept-first", "first"), ("second-start", "second"))]


class Kept(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.out = d.name

    def walk(self, m):
        res = io.StringIO()
        recs = walk_kept(kept_rows(), ti.KEPT_MACHINE, m.open_boot, m.step, res, self.out, alive=m.alive)
        self.assertEqual([json.loads(l) for l in res.getvalue().splitlines()], recs)
        self.assertEqual(m.closed, m.boots - len(m.dead), "every machine up is closed")
        return {r["row"]: r for r in recs}

    def test_the_three_starts_take_their_own_machine_in_turn(self):
        m = Machine(self.out)
        seen = []
        open_boot = m.open_boot
        m.open_boot = lambda boot, n, folder: (seen.append((boot.kept, boot.machine, n)), open_boot(boot, n, folder))[1]
        recs = self.walk(m)
        self.assertEqual({k: v["status"] for k, v in recs.items()},
                         {"kept-install": "pass", "kept-first": "pass", "second-start": "pass"})
        self.assertEqual([s[0] for s in seen], ["install", "first", "second"])
        self.assertEqual([s[1] for s in seen], [ti.KEPT_MACHINE[k] for k in ("install", "first", "second")])
        self.assertTrue(all(recs[k]["judged"] for k in recs))
        self.assertEqual(sorted(os.listdir(self.out)), ["kept-first", "kept-install", "kept-second"])

    def test_a_start_that_fails_skips_the_ones_after_and_says_which(self):
        recs = self.walk(Machine(self.out, fail={"type:kept-install"}))
        self.assertEqual([recs[k]["status"] for k in ("kept-install", "kept-first", "second-start")],
                         ["fail", "skipped", "skipped"])
        self.assertIn("the kept disk stopped at kept-install (fail)", recs["second-start"]["reason"])

    def test_a_start_with_no_machine_is_an_error_with_its_output(self):
        m = Machine(self.out, dead={"kept-first"}, said={"kept-first": ("qemu: no install target\n", "")})
        recs = self.walk(m)
        self.assertEqual([recs[k]["status"] for k in ("kept-install", "kept-first", "second-start")],
                         ["pass", "error", "skipped"])
        self.assertIn("QEMU last said: qemu: no install target", recs["kept-first"]["reason"])

    def test_the_kept_machines_keep_the_disk_and_tpm(self):
        self.assertIn("--stick", ti.KEPT_MACHINE["install"])
        self.assertIn("--install-target", ti.KEPT_MACHINE["install"])
        for stage in ("first", "second"):
            self.assertIn("--installed", ti.KEPT_MACHINE[stage])
            self.assertIn("--tpm", ti.KEPT_MACHINE[stage])
            self.assertNotIn("--fresh", ti.KEPT_MACHINE[stage], "a new TPM would leave the volume closed")

    def test_the_second_start_reads_what_the_first_wrote(self):
        first = (HERE / "kept/first.steps").read_text()
        second = (HERE / "kept/second.steps").read_text()
        reg = (HERE / "rows.toml").read_text()
        self.assertIn("echo keptmark1 > /docs/kept-check", first)
        self.assertIn("/docs/kept-check", second)
        self.assertIn('"line:[KEPT-FILE] keptmark1"', reg)
        self.assertIn("logged:[TOOLS] tools list at LBA", second)
        self.assertIn("then:[SETTINGS] auto-lock after 1 min", second)


class SideBySide(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.out = d.name

    def rows(self):
        return rows("a", "b") + rows("c", machine=("--smp", "1")) + rows("d", machine=("--net", "off")) + kept_rows()

    def test_the_boots_of_each_machine_are_a_group_the_default_first(self):
        got = [(name, [r.id for b in bs for r in b.rows]) for name, bs in groups(plan(rows("c", machine=("--smp", "1"))
                                                                                     + rows("a", "b")))]
        self.assertEqual(got, [("main", ["a", "b"]), ("m1-smp-1", ["c"])])

    def test_the_shared_boots_walk_before_every_boot_of_one_row(self):
        # One row on a machine of its own (c) comes before a machine whose
        # rows share a boot (e, f) in the registry, and the default machine's
        # row alone (z) comes before its shared ones.
        rs = ([Row("z", "z.steps", (), tuple(PRE), ("type:z",), judge=("line:did type:z",), alone=True)]
              + rows("a", "b") + rows("c", machine=("--smp", "1")) + rows("e", "f", machine=("--net", "off")))
        got = [(name, [[r.id for r in b.rows] for b in bs]) for name, bs in groups(plan(rs))]
        self.assertEqual(got, [("main", [["a", "b"], ["z"]]), ("m1-net-off", [["e", "f"]]), ("m2-smp-1", [["c"]])])

    def test_the_default_machine_walks_first_even_with_rows_alone(self):
        got = [name for name, _ in groups(plan(rows("e", "f", machine=("--net", "off")) + rows("c")))]
        self.assertEqual(got, ["main", "m1-net-off"])

    def test_two_machines_are_up_at_once_and_every_row_is_recorded_with_its_group(self):
        m = Machine(self.out)
        both = threading.Barrier(2, timeout=10)
        up = m.open_boot

        def open_boot(boot, n, folder):
            if boot.machine in (("--smp", "1"), ("--net", "off")):
                both.wait()  # passes only with the other machine up beside it
            return up(boot, n, folder)
        res = io.StringIO()
        recs = walk_side_by_side(self.rows(), ti.KEPT_MACHINE, open_boot, m.step, res, self.out, jobs=4,
                                 alive=m.alive)
        by = {r["row"]: r for r in recs}
        self.assertEqual({k: v["status"] for k, v in by.items()},
                         {k: "pass" for k in ("a", "b", "c", "d", "kept-install", "kept-first", "second-start",
                                              LINUX_START)})
        self.assertEqual(by[LINUX_START]["group"], "main")
        self.assertEqual([r["row"] for r in recs].count(LINUX_START), 1, "the default machine's boot alone")
        self.assertEqual((by["a"]["group"], by["c"]["group"], by["d"]["group"], by["second-start"]["group"]),
                         ("main", "m1-smp-1", "m2-net-off", "kept"))
        lines = [json.loads(l) for l in res.getvalue().splitlines()]
        self.assertEqual(sorted((l["row"], l["group"]) for l in lines), sorted((r["row"], r["group"]) for r in recs))
        for folder in ("main/boot-1", "m1-smp-1/boot-1", "m2-net-off/boot-1", "kept/kept-second"):
            self.assertTrue(os.path.isdir(os.path.join(self.out, folder)), folder)

    def test_one_job_takes_the_groups_in_turn(self):
        m = Machine(self.out)
        order = []
        up = m.open_boot
        m.open_boot = lambda boot, n, folder: (order.append(boot.kept or boot.machine), up(boot, n, folder))[1]
        walk_side_by_side(self.rows(), ti.KEPT_MACHINE, m.open_boot, m.step, io.StringIO(), self.out, jobs=1,
                          alive=m.alive)
        self.assertEqual(order[:3], [(), ("--smp", "1"), ("--net", "off")])

    def linux_walk(self, m, rs=None):
        res, tick = io.StringIO(), [0.0]
        clock = lambda: tick[0]
        sleep = lambda s: tick.__setitem__(0, tick[0] + s)
        recs = walk(plan(rs or rows("a", "b")), m.open_boot, m.step, res, self.out, linux=True,
                    clock=clock, sleep=sleep, monotonic=clock, alive=m.alive)
        return recs

    def test_a_boot_of_the_default_machine_starts_a_linux_program_after_its_prelude(self):
        m = Machine(self.out)
        recs = self.linux_walk(m)
        self.assertEqual([(r["row"], r["status"]) for r in recs], [(LINUX_START, "pass"), ("a", "pass"), ("b", "pass")])
        self.assertTrue(recs[0]["judged"])
        at = m.taken.index(LINUX_STEPS[0])
        self.assertEqual(m.taken[at:at + len(LINUX_STEPS)], list(LINUX_STEPS))
        self.assertLess(m.taken.index(AUTO_LOCK_OFF[-1]), at, "after the prelude and auto-lock")
        self.assertLess(at, m.taken.index("type:a"), "before the rows")
        self.assertFalse(summary(recs)[0].get("fail"))

    def test_a_linux_program_the_kernel_refuses_fails_the_run_by_name(self):
        recs = self.linux_walk(Machine(self.out, box=REFUSED))
        by = {r["row"]: r for r in recs}
        self.assertEqual(by[LINUX_START]["status"], "fail")
        self.assertIn("started=no exit=2", by[LINUX_START]["reason"])
        self.assertEqual((by["a"]["status"], by["b"]["status"]), ("pass", "pass"), "the rows still run")
        self.assertFalse(summary(recs)[1])
        self.assertIn(f"| {LINUX_START} | fail |", table(recs))

    def test_a_linux_program_that_says_nothing_fails(self):
        recs = self.linux_walk(Machine(self.out, box=None, fail={LINUX_STEPS[-1]}))
        rec = next(r for r in recs if r["row"] == LINUX_START)
        self.assertEqual(rec["status"], "fail")
        self.assertIn("said nothing", rec["reason"])
        self.assertEqual(rec["failed_step"], {"n": len(LINUX_STEPS), "step": LINUX_STEPS[-1]})

    def test_only_the_default_machine_starts_one(self):
        recs = self.linux_walk(Machine(self.out), rows("c", machine=("--smp", "1")))
        self.assertEqual([r["row"] for r in recs], ["c"])

    def test_a_machine_gone_starting_it_takes_the_rows_to_the_next_boot(self):
        m = Machine(self.out, gone={LINUX_STEPS[-1]}, once=True)
        recs = self.linux_walk(m)
        self.assertEqual([(r["row"], r["status"], r["boot"]) for r in recs],
                         [(LINUX_START, "error", 1), (LINUX_START, "pass", 2), ("a", "pass", 2), ("b", "pass", 2)])

    def test_it_waits_for_the_line_a_boxed_program_prints(self):
        line = (HERE.parents[1] / "userland/capsule_linux/src/linux/boxed/line.rs").read_text()
        self.assertIn('" started={started} exit={} source=capsule_linux"', line)
        self.assertTrue(STARTED.endswith(LINUX_STEPS[-1].split(":")[1]))

    def test_no_row_takes_its_name(self):
        with self.assertRaisesRegex(RegistryError, "the Linux program each boot starts"):
            load(Path(self.out), f'[[row]]\nid = "{LINUX_START}"\nsteps = "x.steps"\npass = ["line:x"]\n')

    def test_the_table_has_a_line_a_row(self):
        text = table([{"row": "a", "status": "fail", "group": "main", "boot": 1, "seconds": 2.5,
                       "reason": "did not\nhappen | at all"}, {"row": "b", "status": "pass"}])
        lines = text.splitlines()
        self.assertEqual(lines[0], "| row | status | group | boot | seconds | why |")
        self.assertEqual(lines[2], "| a | fail | main | 1 | 2.5 | did not happen / at all |")
        self.assertEqual(lines[3], "| b | pass |  |  |  |  |")
        self.assertEqual(len(lines), 4)


class Guest:
    """A machine for the real registry: every prelude step happens, and on
    each command typed the guest prints `says`."""

    def __init__(self, says):
        self.says, self.boots = says, 0

    def open_boot(self, boot, n, folder):
        self.boots += 1
        serial = Path(folder) / "serial.log"
        serial.write_text("")
        self.serial = str(serial)
        return "q", self.serial, lambda: None

    def alive(self, q):
        return None

    def step(self, q, s, folder, serial):
        if s.startswith("type:") and self.says:
            with open(serial, "a") as f:
                f.write(self.says + "\n")
        return True


# The IPv4 loopback address getaddrinfo gives for localhost, from its number.
LOOPBACK = str(ipaddress.IPv4Address(socket.INADDR_LOOPBACK))


class TheRegistry(unittest.TestCase):
    """The rows of rows.toml, walked against guests that ran nothing or
    failed every test: not one row may pass."""

    def walk(self, says):
        rows, _ = load(HERE.parents[1], (HERE / "rows.toml").read_text())
        tick = [0.0]
        clock = lambda: tick[0]
        sleep = lambda s: tick.__setitem__(0, tick[0] + s)
        g = Guest(says)
        with tempfile.TemporaryDirectory() as d:
            recs = walk_all(rows, ti.KEPT_MACHINE, g.open_boot, g.step, io.StringIO(), d,
                            clock=clock, sleep=sleep, monotonic=clock, alive=g.alive)
        self.assertEqual(sorted(r["row"] for r in recs if r["row"] != LINUX_START), sorted(r.id for r in rows))
        self.assertTrue(any(r["row"] == LINUX_START for r in recs), "the default machine starts a Linux program")
        return recs

    def test_suites_that_fail_every_test_pass_no_row(self):
        recs = self.walk("SUMMARY total 10 pass 0 fail 10 crash 0 timeout 0 skip 0")
        self.assertEqual([r["row"] for r in recs if r["status"] == "pass"], [])
        self.assertFalse(summary(recs)[1])

    def test_suites_with_failures_among_passes_pass_no_row(self):
        recs = self.walk("SUMMARY total 10 pass 9 fail 1 crash 0 timeout 0 skip 0")
        self.assertEqual([r["row"] for r in recs if r["status"] == "pass"], [])

    def test_a_guest_that_runs_nothing_passes_no_row(self):
        recs = self.walk("")
        self.assertEqual([r["row"] for r in recs if r["status"] == "pass"], [])

    def held(self, rid, lines):
        """The row passes on LINES, and on no copy that lacks one of them."""
        rows, _ = load(HERE.parents[1], (HERE / "rows.toml").read_text())
        conds = next(r.judge for r in rows if r.id == rid)
        self.assertEqual(verdict(conds, "\n".join(lines)), (True, ""))
        for lost in lines:
            self.assertFalse(verdict(conds, "\n".join(l for l in lines if l != lost))[0], lost)

    def test_a_group_on_the_standard_image_is_refused_and_its_holder_up(self):
        refused = "[VT-D] refused: 00:1b.0 reaches it through 00:1b.1 without ACS; driver.e1000e0 holds it"
        self.held("lane-group", [refused, "e1000e: link up 1000 full"])
        rows, _ = load(HERE.parents[1], (HERE / "rows.toml").read_text())
        conds = next(r.judge for r in rows if r.id == "lane-group")
        shared = "[VT-D] shared: 00:1b.0 reaches it through 00:1b.1 without ACS; driver.e1000e0 holds it, each in its own domain"
        self.assertFalse(verdict(conds, "\n".join([refused, shared, "e1000e: link up 1000 full"]))[0])

    def test_the_cpython_row_needs_its_last_step(self):
        digest = "d4735e3a265e16eee03f59718b9b5d03019c07d8b6c51f90da3a666eec13ab35"
        self.held("cpython-smoke", ['{"1": 2} 2212294583 ' + digest,
                                    f"(<AddressFamily.AF_INET: 2>, <SocketKind.SOCK_STREAM: 1>, 6, 'localhost', ('{LOOPBACK}', 80))",
                                    "7\n8",
                                    "ERROR: No matching distribution found for nothing-installed-here"])

    def test_the_cpython_row_reads_its_socket_and_its_thread(self):
        rows, _ = load(HERE.parents[1], (HERE / "rows.toml").read_text())
        conds = next(r.judge for r in rows if r.id == "cpython-smoke")
        digest = "d4735e3a265e16eee03f59718b9b5d03019c07d8b6c51f90da3a666eec13ab35"
        rest = ['{"1": 2} 2212294583 ' + digest, "ERROR: No matching distribution found for nothing-installed-here"]
        for sock in ("(<AddressFamily.AF_INET6: 10>, <SocketKind.SOCK_DGRAM: 2>, 17, 'localhost', ('::1', 80, 0, 0))",):
            self.assertTrue(verdict(conds, "\r\n".join([*rest, sock, "7", "8"]))[0], sock)
        typed = 'cpython -c "import threading; t = threading.Thread(target=print, args=(7,)); t.start(); t.join(); print(8)"'
        for bad in (["socket.gaierror: [Errno -2] Name or service not known", "7", "8"],
                    ["(<AddressFamily.AF_INET6: 10>, <SocketKind.SOCK_STREAM: 1>, 6, '', ('::1', 80, 0, 0))", "7", "8"],
                    ["(<AddressFamily.AF_INET6: 10>, <SocketKind.SOCK_STREAM: 1>, 6, 'localhost', ('::2', 80, 0, 0))", "7", "8"],
                    ["(<AddressFamily.AF_INET6: 10>, <SocketKind.SOCK_STREAM: 1>, 6, 'localhost', ('::1', 80, 0, 0))", typed, "8"],
                    ["(<AddressFamily.AF_INET6: 10>, <SocketKind.SOCK_STREAM: 1>, 6, 'localhost', ('::1', 80, 0, 0))", "8", "7"]):
            self.assertFalse(verdict(conds, "\n".join([*rest, *bad]))[0], bad)

    def test_a_dead_machine_passes_no_row(self):
        rows, _ = load(HERE.parents[1], (HERE / "rows.toml").read_text())

        def never(boot, n, folder):
            raise TimeoutError("no QMP socket")
        with tempfile.TemporaryDirectory() as d:
            recs = walk(plan(rows), never, None, io.StringIO(), d)
        self.assertEqual({r["status"] for r in recs}, {"error"})

    def test_a_suite_that_passes_passes_its_row(self):
        recs = {r["row"]: r for r in self.walk("SUMMARY total 10 pass 9 fail 0 crash 0 timeout 0 skip 1")}
        self.assertEqual(recs["ocaml-test"]["status"], "pass")
        self.assertTrue(recs["ocaml-test"]["judged"])
        self.assertEqual(recs["lua-test"]["status"], "fail", "no case of its reference ran")

    def test_a_suite_with_known_failures_passes_on_its_reference_run(self):
        ref = (HERE.parents[1] / "userland/nonos_lua/test/lua-test.expected").read_text()
        recs = {r["row"]: r for r in self.walk(ref)}
        self.assertEqual(recs["lua-test"]["status"], "pass", recs["lua-test"].get("reason"))
        self.assertNotIn("note", recs["lua-test"])
        mended = ref.replace("FAIL literals.lua (literals.lua:300: assertion failed!)", "PASS literals.lua")
        mended = mended.replace("pass 27 fail 1", "pass 28 fail 0")
        recs = {r["row"]: r for r in self.walk(mended)}
        self.assertEqual(recs["lua-test"]["status"], "pass")
        self.assertIn("passes now where userland/nonos_lua/test/lua-test.expected fails: literals.lua",
                      recs["lua-test"]["note"])


class Command(unittest.TestCase):
    def test_the_plan_of_the_tree_is_printed_without_a_boot(self):
        import subprocess
        root = HERE.parents[1]
        r = subprocess.run([sys.executable, str(root / "tools/nonos-drive-rows"), "--plan"],
                           capture_output=True, text=True, timeout=60)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn("boot 1: the default machine", r.stdout)
        r = subprocess.run([sys.executable, str(root / "tools/nonos-drive-rows"), "--plan", "--only", "nope"],
                           capture_output=True, text=True, timeout=60)
        self.assertEqual(r.returncode, 1)
        self.assertIn("no row nope", r.stderr)
        r = subprocess.run([sys.executable, str(root / "tools/nonos-test-image"), "--print"],
                           capture_output=True, text=True, timeout=60)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertTrue(r.stdout.startswith("tools/nonos-dev-image --profile standard --tide --rust-drive"))

    def test_an_out_folder_holding_files_is_refused_before_any_boot(self):
        import subprocess
        root = HERE.parents[1]
        with tempfile.TemporaryDirectory() as d:
            open(os.path.join(d, "results.jsonl"), "w").close()
            r = subprocess.run([sys.executable, str(root / "tools/nonos-drive-rows"), "--out", d],
                               capture_output=True, text=True, timeout=60)
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("not an empty folder", r.stderr)

    def test_every_boot_is_the_sealed_stick_and_starts_fresh(self):
        import importlib.machinery
        import importlib.util
        path = str(HERE.parents[1] / "tools/nonos-drive-rows")
        loader = importlib.machinery.SourceFileLoader("drive_rows", path)
        tool = importlib.util.module_from_spec(importlib.util.spec_from_loader("drive_rows", loader))
        loader.exec_module(tool)
        self.assertEqual(tool.ti.machine_args(()), ["--stick", "--fresh"])
        self.assertEqual(tool.ti.machine_args(("--lane", "iommu=intel", "--fresh")),
                         ["--stick", "--lane", "iommu=intel", "--fresh"])
        self.assertIn("ti.machine_args(boot.machine, least, kernel)", Path(path).read_text())

    def test_least_memory_is_the_one_the_stamp_measured(self):
        import importlib.machinery
        import importlib.util
        path = str(HERE.parents[1] / "tools/nonos-drive-rows")
        loader = importlib.machinery.SourceFileLoader("drive_rows", path)
        tool = importlib.util.module_from_spec(importlib.util.spec_from_loader("drive_rows", loader))
        loader.exec_module(tool)
        self.assertEqual(tool.ti.machine_args(("--smp", "1", "--mem", "least"), 433),
                         ["--stick", "--smp", "1", "--mem", "448M", "--fresh"])
        self.assertEqual(tool.ti.machine_args(("--mem", "least"), 448), ["--stick", "--mem", "448M", "--fresh"])
        self.assertEqual(tool.ti.machine_args(("--mem", "256M"), 433), ["--stick", "--mem", "256M", "--fresh"])
        for stale in (None, 0, "433"):
            with self.assertRaisesRegex(tool.ti.StampError, "no least memory"):
                tool.ti.machine_args(("--mem", "least"), stale)
        self.assertIn("least, kernel = record.get(\"least_memory_mib\"), record.get(\"kernel_mib\")",
                      Path(path).read_text())

    def test_below_least_is_memory_the_kernel_file_does_not_fit(self):
        import importlib.machinery
        import importlib.util
        path = str(HERE.parents[1] / "tools/nonos-drive-rows")
        loader = importlib.machinery.SourceFileLoader("drive_rows", path)
        tool = importlib.util.module_from_spec(importlib.util.spec_from_loader("drive_rows", loader))
        loader.exec_module(tool)
        self.assertEqual(tool.ti.machine_args(("--smp", "1", "--mem", "below-least"), 433, 300),
                         ["--stick", "--smp", "1", "--mem", "256M", "--fresh"])
        self.assertEqual(tool.ti.machine_args(("--mem", "below-least"), 700, 512),
                         ["--stick", "--mem", "512M", "--fresh"])
        with self.assertRaisesRegex(tool.ti.StampError, "too little for the firmware"):
            tool.ti.machine_args(("--mem", "below-least"), 200, 100)
        for stale in (None, 0, "300"):
            with self.assertRaisesRegex(tool.ti.StampError, "no kernel size"):
                tool.ti.machine_args(("--mem", "below-least"), 433, stale)

    def test_short_memory_is_halfway_between_the_kernel_and_the_least(self):
        import importlib.machinery
        import importlib.util
        path = str(HERE.parents[1] / "tools/nonos-drive-rows")
        loader = importlib.machinery.SourceFileLoader("drive_rows", path)
        tool = importlib.util.module_from_spec(importlib.util.spec_from_loader("drive_rows", loader))
        loader.exec_module(tool)
        self.assertEqual(tool.ti.machine_args(("--smp", "1", "--mem", "short"), 1961, 318),
                         ["--stick", "--smp", "1", "--mem", "1088M", "--fresh"])
        self.assertEqual(tool.ti.machine_args(("--mem", "short"), 1024, 512), ["--stick", "--mem", "768M", "--fresh"])
        for least, kernel in ((None, 318), (1961, None), (300, 318), ("1961", 318)):
            with self.assertRaisesRegex(tool.ti.StampError, "for --mem short"):
                tool.ti.machine_args(("--mem", "short"), least, kernel)


if __name__ == "__main__":
    unittest.main()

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

"""The batch drive with no machine: the rows file read and refused line by
line, rendered and read back for every rows file a generator makes, fed
random and broken text that must either read or be refused, never crash;
then the rows run against a stand-in step that prints to a serial log, where
a row that fails, raises or finds the machine gone is recorded and the rows
after it still run or are recorded as skipped."""

import contextlib
import io
import json
import os
import random
import string
import subprocess
import sys
import tempfile
import unittest

from pathlib import Path

from nonos_drive.batch import (Row, RowsError, check_step, exited, kernel_death, machine_state, parse, render,
                               run_rows, summary, tools_of)

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

GOOD = """
# the desktop, then the terminal
[desk] the desktop is up
until:DESKTOP ready:300
shot:desk

[terminal-echo] the terminal echoes
key:ctrl+alt+t
type:echo hello
key:ret
expect:hello:30
absent:panic
"""


class Read(unittest.TestCase):
    def test_a_rows_file_reads_into_rows_with_their_steps_and_lines(self):
        rows = parse(GOOD)
        self.assertEqual([(r.id, r.title, r.line, len(r.steps)) for r in rows],
                         [("desk", "the desktop is up", 3, 2), ("terminal-echo", "the terminal echoes", 7, 5)])
        self.assertEqual(rows[1].steps[-2], "expect:hello:30")

    def refused(self, text, *words):
        with self.assertRaises(RowsError) as e:
            parse(text)
        for w in words:
            self.assertIn(w, str(e.exception))
        return str(e.exception)

    def test_what_is_wrong_is_refused_with_its_line(self):
        self.refused("shot:a\n", "line 1", "before any [row]")
        self.refused("[a]\nshot:x\n[a]\nshot:y\n", "line 3", "row a twice")
        self.refused("[Bad]\nshot:x\n", "line 1", "not a row id")
        self.refused("[a]\n[b]\nshot:x\n", "line 1", "row a has no steps")
        self.refused("[a]\nshot:x\n[b]\n", "line 3", "row b has no steps")
        self.refused("[a\nshot:x\n", "line 1", "no ]")
        self.refused("[a]\nfly:away\n", "line 2", "no step of kind 'fly'")
        self.refused("# nothing\n\n", "no rows")

    def test_each_step_is_held_to_its_form(self):
        bad = ["shot:../x", "shot:", "regs:a/b", "wait:soon", "wait:-1", "wait:nan", "pause:inf", "until:",
               "until::30", "expect:", "absent:", "key:", "key:ctrl+", "hold:ret", "hold:ret:x", "seek:d:here",
               "seek:d::5", "seek:d:x:y", "goto:1:x:5", "goto:1,2::5", "move:1", "move:a,b", "abs:1,2,3",
               "abs:1,2:300", "glide:1,2:fast", "click:up", "unplug:", "type", "key", "wait"]
        for s in bad:
            with self.assertRaises(RowsError, msg=s):
                check_step(s)
        good = ["shot:a.b-c_1", "regs", "regs:now", "wait:0", "wait:1.5", "until:x", "until:x:5", "until:a:b",
                "after:x:9", "expect:hello", "expect:hello:2.5", "absent:panic", "key:ctrl+alt+t", "hold:w:300",
                "seek:d,s:place:20", "goto:-3,0:street:40", "move:-5,7", "abs:10,20", "abs:1,2,1920,1080",
                "glide:1,2:300", "click", "click:right", "press", "release:left", "unplug:lane-usb-audio",
                "say:hello", "say", "type:", "type:echo hi"]
        for s in good:
            check_step(s)

    def test_a_text_that_ends_in_a_colon_and_digits_is_read_as_its_seconds(self):
        rows = parse("[a]\nexpect:port:8080\n")
        self.assertEqual(rows[0].steps, ["expect:port:8080"])


def generated(rnd):
    """A random rows file's rows, every step one the batch takes."""
    makers = [
        lambda: f"shot:{rnd.choice(['desk', 'a.b', 'x-1', 'Z_9'])}",
        lambda: f"wait:{rnd.choice(['0', '1', '2.5'])}",
        lambda: f"key:{'+'.join(rnd.sample(['ctrl', 'alt', 't', 'ret', 'f1'], rnd.randint(1, 3)))}",
        lambda: f"type:{''.join(rnd.choice(string.ascii_letters + ' :#[]') for _ in range(rnd.randint(0, 12)))}",
        lambda: f"expect:{rnd.choice(['ready', 'a b', 'x[1]'])}:{rnd.randint(1, 99)}",
        lambda: f"absent:{rnd.choice(['panic', 'ESCAPED', 'fault at'])}",
        lambda: f"move:{rnd.randint(-50, 50)},{rnd.randint(-50, 50)}",
        lambda: rnd.choice(["click", "click:right", "press", "release"]),
    ]
    rows, ids = [], set()
    for _ in range(rnd.randint(1, 6)):
        rid = rnd.choice(string.ascii_lowercase) + "".join(
            rnd.choice(string.ascii_lowercase + string.digits + "._-") for _ in range(rnd.randint(0, 10)))
        if rid in ids:
            continue
        ids.add(rid)
        title = "".join(rnd.choice(string.ascii_letters + " ") for _ in range(rnd.randint(0, 20))).strip()
        rows.append(Row(rid, title, 0, [rnd.choice(makers)() for _ in range(rnd.randint(1, 5))]))
    return rows


def plain(rows):
    return [(r.id, r.title, r.steps) for r in rows]


class Property(unittest.TestCase):
    def test_every_generated_rows_file_reads_back_the_same(self):
        rnd = random.Random(94)
        for _ in range(500):
            rows = generated(rnd)
            self.assertEqual(plain(parse(render(rows))), plain(rows))


class Fuzz(unittest.TestCase):
    """Whatever text comes in, parse reads rows or refuses with RowsError."""

    def survive(self, text):
        try:
            rows = parse(text)
        except RowsError:
            return
        self.assertTrue(rows and all(r.steps for r in rows), text)
        self.assertEqual(len({r.id for r in rows}), len(rows), text)
        for r in rows:
            for s in r.steps:
                check_step(s)

    def test_random_text(self):
        rnd = random.Random(1)
        alphabet = string.printable + "[]:+,#\u00e9\u2500\x00"
        for _ in range(3000):
            self.survive("".join(rnd.choice(alphabet) for _ in range(rnd.randint(0, 200))))

    def test_rows_files_broken_a_byte_at_a_time(self):
        rnd = random.Random(2)
        base = render(generated(rnd)) + GOOD
        for _ in range(3000):
            text = list(base)
            for _ in range(rnd.randint(1, 6)):
                at = rnd.randrange(len(text) + 1)
                op = rnd.choice(("insert", "delete", "replace"))
                ch = rnd.choice("[]:+,#\n \t.-/0123456789abcxyz")
                if op == "insert":
                    text.insert(at, ch)
                elif text and at < len(text):
                    if op == "delete":
                        del text[at]
                    else:
                        text[at] = ch
            self.survive("".join(text))


class Machine:
    """A stand-in for the machine: each step prints to the serial log, and a
    step named in `fail`, `boom` or `gone` does not happen, raises, or finds
    the monitor socket closed."""

    def __init__(self, serial, fail=(), boom=(), gone=(), kill=(), prints=None):
        self.serial, self.fail, self.boom, self.gone = serial, set(fail), set(boom), set(gone)
        self.kill, self.dead, self.prints = set(kill), None, dict(prints or {})
        self.taken = []

    def alive(self, q):
        """None while the machine runs: a step in `kill` stops the guest
        though the step itself seemed to happen."""
        return self.dead

    def step(self, q, s, rowdir, serial):
        assert isinstance(rowdir, Path), "the row folder is a Path, as nonos-drive's steps take it"
        self.taken.append(s)
        with open(serial, "a") as f:
            f.write(f"did {s}\n" + self.prints.get(s, ""))
        if s in self.kill:
            self.dead = "the guest is guest-panicked"
        if s in self.gone:
            raise ConnectionResetError("monitor closed")
        if s in self.boom:
            raise RuntimeError("the step broke")
        if s.startswith("shot:"):
            open(os.path.join(rowdir, s[5:] + ".png"), "w").close()
        return s not in self.fail


class Run(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.dir = d.name
        self.serial = os.path.join(self.dir, "serial.log")
        open(self.serial, "w").close()
        self.tick = [1000.0]

    def run_rows(self, text, m, **kw):
        ev = io.StringIO()
        clock = lambda: self.tick[0]
        sleep = lambda s: self.tick.__setitem__(0, self.tick[0] + s)
        kw.setdefault("alive", m.alive)
        out = kw.pop("out", None) or tempfile.mkdtemp(dir=self.dir)
        records = run_rows("q", parse(text), out, self.serial, m.step, ev,
                           clock=clock, sleep=sleep, monotonic=clock, **kw)
        lines = [json.loads(l) for l in ev.getvalue().splitlines()]
        self.assertEqual(lines, records, "each record is written as its row ends")
        return records

    def test_a_failing_row_does_not_stop_the_rows_after_it(self):
        m = Machine(self.serial, fail={"key:x"})
        recs = self.run_rows("[a]\nkey:x\nkey:never\n[b]\nkey:y\nshot:s\n", m)
        self.assertEqual([r["status"] for r in recs], ["fail", "pass"])
        self.assertEqual(recs[0]["failed_step"], {"n": 1, "step": "key:x"})
        self.assertNotIn("key:never", m.taken, "a row stops at its first step that did not happen")
        self.assertIn("key:y", m.taken)
        self.assertEqual(recs[1]["files"], ["s.png"], "shots land in the row's own folder")
        self.assertEqual(summary(recs), ({"fail": 1, "pass": 1}, False))

    def test_a_step_that_raises_is_an_error_and_the_next_row_runs(self):
        m = Machine(self.serial, boom={"key:x"})
        recs = self.run_rows("[a]\nkey:x\n[b]\nkey:y\n", m)
        self.assertEqual([r["status"] for r in recs], ["error", "pass"])
        self.assertIn("RuntimeError: the step broke", recs[0]["reason"])

    def test_a_machine_that_is_gone_skips_the_rest_and_records_them(self):
        m = Machine(self.serial, gone={"key:x"})
        recs = self.run_rows("[a]\nkey:w\n[b]\nkey:x\n[c]\nkey:y\n[d]\nkey:z\n", m)
        self.assertEqual([r["status"] for r in recs], ["pass", "error", "skipped", "skipped"])
        self.assertNotIn("key:y", m.taken)
        self.assertIn("monitor closed", recs[2]["reason"])
        self.assertEqual(summary(recs), ({"error": 1, "pass": 1, "skipped": 2}, False))

    def test_a_row_that_stops_the_guest_is_the_error_and_not_the_next(self):
        m = Machine(self.serial, kill={"key:crash"})
        recs = self.run_rows("[a]\nkey:crash\nwait:1\nabsent:panic\n[b]\nkey:y\nabsent:panic\n", m)
        self.assertEqual([r["status"] for r in recs], ["error", "skipped"])
        self.assertIn("the machine is gone: the guest is guest-panicked", recs[0]["reason"])
        self.assertNotIn("key:y", m.taken)

    def test_a_kernel_that_stopped_is_a_machine_gone_though_qemu_runs_on(self):
        for line in ("!!! KERNEL PANIC !!!\npanicked at src/x.rs:1\n", "[PANIC PF] fatal kernel fault, no recovery path\n",
                     "[FATAL] IOMMU: no IOMMU is confining device DMA\r\n", "[ERR] KERNEL PANIC: Divide error in kernel mode\n"):
            with self.subTest(line=line):
                m = Machine(self.serial, prints={"say:hi": line})
                recs = self.run_rows("[a]\nwait:1\nsay:hi\nwait:1\n[b]\nwait:1\nsay:x\n", m)
                self.assertEqual([r["status"] for r in recs], ["error", "skipped"])
                self.assertIn("the machine is gone: the kernel stopped: ", recs[0]["reason"])
                self.assertNotIn("say:x", m.taken)

    def test_a_kernel_line_printed_after_a_row_was_read_stops_the_next_one(self):
        m = Machine(self.serial)

        def alive(q):
            with open(self.serial, "a") as f:
                f.write("[FATAL] memory: no map\n")
        recs = self.run_rows("[a]\nsay:hi\n[b]\nsay:x\n[c]\nsay:y\n", m, alive=alive)
        self.assertEqual([r["status"] for r in recs], ["pass", "error", "skipped"])
        self.assertEqual(kernel_death("x\n  [FATAL] memory: no map\r\nmore"), "[FATAL] memory: no map")
        self.assertIsNone(kernel_death("did say:hi\na word about [FATAL] lines\n"))

    def test_a_row_that_waited_for_the_stop_keeps_its_verdict_and_the_rest_are_skipped(self):
        m = Machine(self.serial, prints={"key:bad": "[FATAL] IOMMU: refused\n"})
        recs = self.run_rows("[a]\nkey:bad\nexpect:[FATAL] IOMMU:2\n[b]\nsay:x\n", m)
        self.assertEqual([r["status"] for r in recs], ["pass", "skipped"])
        self.assertIn("the kernel stopped: [FATAL] IOMMU: refused", recs[1]["reason"])

    def test_a_row_that_waited_for_the_stop_from_the_whole_boot_keeps_its_verdict(self):
        for wait in ("until", "logged"):
            m = Machine(self.serial, prints={"key:bad": "[FATAL] kernel not read\n"})
            recs = self.run_rows(f"[a]\nkey:bad\n{wait}:[FATAL] kernel not read:2\n[b]\nsay:x\n", m)
            self.assertEqual([r["status"] for r in recs], ["pass", "skipped"], wait)
            open(self.serial, "w").close()

    def test_an_expect_that_fails_on_a_gone_machine_is_an_error_not_a_fail(self):
        m = Machine(self.serial, kill={"key:crash"})
        recs = self.run_rows("[a]\nkey:crash\nexpect:never:2\n[b]\nkey:y\n", m)
        self.assertEqual([r["status"] for r in recs], ["error", "skipped"])
        self.assertEqual(recs[0]["failed_step"], {"n": 2, "step": "expect:never:2"})
        self.assertIn("did not happen", recs[0]["reason"])

    def test_empty_failed_and_dead_runs_pass_no_row(self):
        rows = "[a]\nexpect:ready:2\n[b]\nexpect:done:2\n"
        empty = self.run_rows(rows, Machine(self.serial))
        self.assertEqual([r["status"] for r in empty], ["fail", "fail"])
        failed = Machine(self.serial, fail={"key:x"})
        self.assertNotIn("pass", [r["status"] for r in self.run_rows("[c]\nkey:x\n[d]\nkey:x\n", failed)])
        dead = self.run_rows("[e]\nwait:1\n[f]\nwait:1\n", Machine(self.serial), dead="TimeoutError: no socket")
        self.assertEqual([r["status"] for r in dead], ["error", "error"])
        gone = Machine(self.serial)
        gone.dead = "ConnectionResetError: monitor closed"
        self.assertEqual([r["status"] for r in self.run_rows("[g]\nwait:1\n[h]\nwait:1\n", gone)],
                         ["error", "skipped"])

    def test_a_row_folder_holding_files_of_an_earlier_run_is_refused_before_any_row(self):
        os.makedirs(os.path.join(self.dir, "b"))
        open(os.path.join(self.dir, "b", "old.png"), "w").close()
        m = Machine(self.serial)
        with self.assertRaisesRegex(RowsError, "folders of b hold files of an earlier run"):
            self.run_rows("[a]\nkey:w\n[b]\nkey:x\n", m, out=self.dir)
        self.assertEqual(m.taken, [])

    def test_no_machine_at_all_is_an_error_on_every_row(self):
        m = Machine(self.serial)
        recs = self.run_rows("[a]\nkey:w\n[b]\nkey:x\n", m, dead="TimeoutError: no socket")
        self.assertEqual([r["status"] for r in recs], ["error", "error"])
        self.assertIn("no machine came up (TimeoutError: no socket)", recs[0]["reason"])
        self.assertEqual(m.taken, [])

    def test_each_record_covers_its_own_bytes_of_the_serial_log(self):
        m = Machine(self.serial)
        recs = self.run_rows("[a]\nkey:w\n[b]\nkey:x\nkey:y\n", m)
        a, b = recs[0]["serial"], recs[1]["serial"]
        self.assertEqual((a["from"], a["to"], b["from"]), (0, len("did key:w\n"), a["to"]))
        self.assertEqual(recs[1]["serial_tail"], ["did key:x", "did key:y"])
        self.assertEqual(recs[0]["serial_tail"], ["did key:w"])

    def test_expect_looks_only_at_what_the_row_printed(self):
        m = Machine(self.serial)
        recs = self.run_rows("[a]\nkey:hello\n[b]\nkey:other\nexpect:hello:5\n[c]\nkey:hello\nexpect:hello:5\n", m)
        self.assertEqual([r["status"] for r in recs], ["pass", "fail", "pass"])
        self.assertEqual(recs[1]["failed_step"]["step"], "expect:hello:5")
        self.assertGreaterEqual(recs[1]["seconds"], 5, "it waited its seconds before failing")

    def test_a_tool_that_ends_with_a_code_ends_its_row_at_once(self):
        """074h: go-test ended with code 22 in seconds and its row waited
        out the whole 1800 s of its expect. The exit line of the row's own
        tool is the verdict, at once."""
        m = Machine(self.serial, prints={"key:ret": "[EXIT] code=22 tool.go-test\n"})
        recs = self.run_rows("[go]\ntype:go-test build\nkey:ret\nexpect:hello: ok:1800\n", m)
        self.assertEqual(recs[0]["status"], "fail")
        self.assertEqual(recs[0]["failed_step"]["step"], "expect:hello: ok:1800")
        self.assertIn("[EXIT] code=22 tool.go-test", recs[0]["reason"])
        self.assertLess(recs[0]["seconds"], 5, "it did not wait out its expect")

    def test_an_exit_of_another_tool_or_after_the_line_leaves_the_row_be(self):
        m = Machine(self.serial, prints={"key:a": "[EXIT] code=1 tool.other\n",
                                         "key:b": "hello: ok\n[EXIT] code=3 tool.go-test\n"})
        recs = self.run_rows("[a]\ntype:go-test\nkey:a\nexpect:hello: ok:30\n"
                             "[b]\ntype:go-test build\nkey:b\nexpect:hello: ok:30\n", m)
        self.assertEqual([r["status"] for r in recs], ["fail", "pass"])
        self.assertEqual(recs[0]["reason"], "did not happen", "tool.other is not the row's")
        self.assertGreaterEqual(recs[0]["seconds"], 30, "it waited its seconds")

    def test_an_exit_printed_by_an_earlier_row_is_not_this_rows(self):
        m = Machine(self.serial, prints={"key:a": "[EXIT] code=22 tool.go-test\n", "key:b": "hello: ok\n"})
        recs = self.run_rows("[a]\ntype:go-test\nkey:a\n[b]\ntype:go-test\nkey:b\nexpect:hello: ok:30\n", m)
        self.assertEqual([r["status"] for r in recs], ["pass", "pass"])

    def test_the_tools_of_a_row_are_the_first_words_it_types(self):
        self.assertEqual(tools_of(["type:go-test build", "key:ret", "type:libc-test 0", "type: "]),
                         {"go-test", "libc-test"})
        self.assertIsNone(exited("[EXIT] code=0 tool.go-test\n", {"go-test"}))
        self.assertEqual(exited("x\n[EXIT] code=4294967295 tool.go-test\n", {"go-test"}),
                         "[EXIT] code=4294967295 tool.go-test")
        self.assertIsNone(exited("[EXIT] code=22 tool.go-test-two\n", {"go-test"}))

    def test_absent_fails_a_row_that_printed_the_text_and_only_that_row(self):
        m = Machine(self.serial)
        recs = self.run_rows("[a]\nabsent:panic\nkey:panic\n[b]\nabsent:panic\nkey:fine\n", m)
        self.assertEqual([r["status"] for r in recs], ["fail", "pass"])
        self.assertEqual(recs[0]["failed_step"], {"n": 1, "step": "absent:panic"})
        self.assertIn("'panic' was printed", recs[0]["reason"])

    def test_every_row_has_a_record_in_order(self):
        rnd = random.Random(7)
        for _ in range(50):
            rows = generated(rnd)
            fail = {s for r in rows for s in r.steps if rnd.random() < 0.2 and not s.startswith(("expect", "absent"))}
            m = Machine(self.serial, fail=fail)
            recs = self.run_rows(render(rows), m)
            self.assertEqual([r["row"] for r in recs], [r.id for r in rows])
            for rec in recs:
                self.assertIn(rec["status"], ("pass", "fail", "error", "skipped"))
                self.assertEqual(rec["failed_step"] is None, rec["status"] == "pass")


class FakeQmp:
    """The monitor of a running machine, as nonos-drive's steps use it."""

    def __init__(self, shots="write"):
        self.calls, self.shots = [], shots

    def cmd(self, name, **args):
        self.calls.append(name)
        if name == "query-status":
            return {"return": {"status": "running", "running": True}}
        if name == "query-cpus-fast":
            return {"return": [{"cpu-index": 0}]}
        return {"return": f"({name})"}

    def shot(self, path):
        if self.shots == "refuse":
            Path(path).write_bytes(b"PN")
            return {"error": {"class": "GenericError", "desc": "write failed part way"}}
        if self.shots == "write":
            Path(path).write_bytes(b"PNG")
        return {"return": {}}

    def key(self, *keys, hold_ms=None):
        return {"return": {}}

    def type_text(self, text):
        pass


class RealSteps(unittest.TestCase):
    def setUp(self):
        sys.path.insert(0, os.path.join(ROOT, "userland/capsule_install/e2e"))
        from nonos_drive import step
        self.step = step
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.dir = d.name
        self.serial = os.path.join(self.dir, "serial.log")
        with open(self.serial, "w") as f:
            f.write("boot\n")

    def test_shots_and_a_timed_out_until_run_through_the_real_steps(self):
        q, ev = FakeQmp(), io.StringIO()
        rows = parse("[a]\nshot:screen\nkey:ret\n[b]\nuntil:never printed:1\n[c]\ntype:x\n")
        recs = run_rows(q, rows, self.dir, self.serial, self.step.run, ev)
        self.assertEqual([r["status"] for r in recs], ["pass", "fail", "pass"])
        self.assertEqual(recs[0]["files"], ["screen.png"])
        self.assertEqual(recs[1]["files"], ["stuck.txt"], "a timed-out until leaves the machine state behind")
        self.assertIn("query-status", q.calls)

    def test_a_failed_row_leaves_the_screen_and_the_cpus(self):
        from nonos_drive.dump import keep
        Path(self.serial).write_text("")
        out = tempfile.mkdtemp(dir=self.dir)
        with open(Path(out) / "ev", "w") as ev:
            recs = run_rows(FakeQmp(), parse("[a]\nexpect:never:0\n[b]\nwait:0\n"), out, self.serial,
                            self.step.run, ev, keep=keep)
        self.assertEqual([r["files"] for r in recs], [["failed-above.png", "failed.png", "stuck.txt"], []])

    def test_an_until_waits_for_its_line_printed_after_it_began(self):
        with open(self.serial, "a") as f:
            f.write("[lua-test] SUMMARY total 30 pass 27 fail 1\n")
        with contextlib.redirect_stdout(io.StringIO()):
            recs = run_rows(FakeQmp(), parse("[a]\nuntil:SUMMARY total:1\n"), tempfile.mkdtemp(dir=self.dir),
                            self.serial, self.step.run, io.StringIO())
        self.assertEqual(recs[0]["status"], "fail", "the summary of an earlier suite meets no until")

    def test_a_shot_refused_or_never_written_fails_its_row(self):
        for shots in ("refuse", "nothing"):
            with self.subTest(shots=shots), contextlib.redirect_stdout(io.StringIO()):
                out = tempfile.mkdtemp(dir=self.dir)
                recs = run_rows(FakeQmp(shots), parse("[a]\nshot:screen\nkey:ret\n"), out, self.serial,
                                self.step.run, io.StringIO())
                self.assertEqual((recs[0]["status"], recs[0]["failed_step"]["step"]), ("fail", "shot:screen"))


class Machines(unittest.TestCase):
    def test_the_state_of_the_machine_is_read_from_query_status(self):
        class Q:
            def __init__(self, reply=None, error=None):
                self.reply, self.error = reply, error

            def cmd(self, name):
                if self.error:
                    raise self.error
                return self.reply
        self.assertIsNone(machine_state(Q({"return": {"status": "running"}})))
        self.assertIsNone(machine_state(Q({"return": {"status": "paused"}})))
        self.assertIn("guest-panicked", machine_state(Q({"return": {"status": "guest-panicked"}})))
        self.assertIn("shutdown", machine_state(Q({"return": {"status": "shutdown"}})))
        self.assertIn("EOFError", machine_state(Q(error=EOFError("closed"))))
        self.assertIn("no status", machine_state(Q({"error": {"desc": "x"}})))


class Command(unittest.TestCase):
    def check(self, text):
        with tempfile.NamedTemporaryFile("w", suffix=".rows", delete=False) as f:
            f.write(text)
        self.addCleanup(os.unlink, f.name)
        return subprocess.run([sys.executable, os.path.join(ROOT, "tools/nonos-drive-batch"), "--rows", f.name,
                               "--check"], capture_output=True, text=True, timeout=60)

    def test_check_counts_a_good_file_and_names_the_line_of_a_bad_one(self):
        r = self.check(GOOD)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn("2 rows, 7 steps", r.stdout)
        r = self.check("[a]\nshot:../../etc/x\n")
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("line 2: shot:", r.stderr)

    def test_an_out_folder_holding_files_is_refused_before_any_boot(self):
        with tempfile.TemporaryDirectory() as d:
            open(os.path.join(d, "old.png"), "w").close()
            with tempfile.NamedTemporaryFile("w", suffix=".rows", delete=False) as f:
                f.write(GOOD)
            self.addCleanup(os.unlink, f.name)
            r = subprocess.run([sys.executable, os.path.join(ROOT, "tools/nonos-drive-batch"), "--rows", f.name,
                                "--image", "no.img", "--out", d], capture_output=True, text=True, timeout=60)
            self.assertNotEqual(r.returncode, 0)
            self.assertIn("not an empty folder", r.stderr)


if __name__ == "__main__":
    unittest.main()

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The side-by-side run over crates a stand-in cargo builds: the verdict of
one crate at a time, the whole output of a crate that fails, one build at a
time and one per crate, no more crates at once than the jobs and memory
allow, a crate that runs alone, a crate's binaries in order, and the
budget and state read from the machine."""

import contextlib
import io
import json
import os
import stat
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest import mock

from . import budget, pool, record, state

CARGO = r'''#!PYTHON
import json, os, subprocess, sys, tempfile, time
from pathlib import Path
PRELUDE = "import os, sys, time\nfrom pathlib import Path\n"
args = sys.argv[1:]
runner = json.loads(args[args.index("--config") + 1].split("=", 1)[1])
target = Path(os.environ["CARGO_TARGET_DIR"])
target.mkdir(parents=True, exist_ok=True)
name = Path.cwd().name
with open(target / "calls", "a") as f:
    f.write(f"{name} -j {args[args.index('-j') + 1]}\n")
with open(target / "args", "a") as f:
    f.write(" ".join(args) + "\n")
try:
    os.mkdir(target / "lock")
except FileExistsError:
    open(target / "overlap", "a").write(name + "\n")
plan = json.loads(Path("plan.json").read_text())
def leave(rc):
    os.rmdir(target / "lock")
    sys.exit(rc)
time.sleep(plan.get("build_s", 0))
print(plan.get("build_out", ""), flush=True)
if plan.get("build", 0):
    leave(plan["build"])
deps = target / "debug" / "deps"
deps.mkdir(parents=True, exist_ok=True)
for i, script in enumerate(plan.get("bins", [])):
    b = deps / f"{name}-{i}"
    b.write_text(f"#!{sys.executable}\n" + PRELUDE + script)
    b.chmod(0o755)
    if subprocess.run(runner + [str(b), "--quiet"]).returncode:
        leave(101)
if "doc" in plan:
    d = Path(tempfile.mkdtemp())
    (d / "rust_out").write_text(f"#!{sys.executable}\n" + PRELUDE + plan["doc"])
    (d / "rust_out").chmod(0o755)
    if subprocess.run(runner + [str(d / "rust_out")]).returncode:
        leave(101)
leave(0)
'''

# A binary that notes when it starts and ends, and how many test threads.
SLEEP = ('def note(*w):\n'
         '    with open(os.environ["EVENTS"], "a") as f:\n'
         '        f.write(" ".join(map(str, w)) + "\\n")\n'
         'note("start", Path.cwd().name, os.environ.get("RUST_TEST_THREADS"), time.time())\n'
         'time.sleep({s})\n'
         'note("end", Path.cwd().name, time.time())\n')
OK, FAIL = "sys.exit(0)\n", "sys.exit(1)\n"


def mark(suffix, text):
    """A line of a binary that appends `text` to the events file + suffix."""
    return f'open(os.environ["EVENTS"] + "{suffix}", "a").write("{text}\\n")\n'


class Tree(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name).resolve()
        bin_ = self.root / "bin"
        bin_.mkdir()
        (bin_ / "cargo").write_text(CARGO.replace("PYTHON", sys.executable))
        (bin_ / "cargo").chmod(0o755)
        self.target = self.root / "target"
        self.events = self.root / "events"
        self.env = dict(os.environ, PATH=f"{bin_}:{os.environ['PATH']}",
                        CARGO_TARGET_DIR=str(self.target), EVENTS=str(self.events))
        self.env.pop("RUST_TEST_THREADS", None)
        self.lines = []

    def tearDown(self):
        self.tmp.cleanup()

    def crate(self, name, **plan):
        d = self.root / "u" / name
        d.mkdir(parents=True)
        (d / "plan.json").write_text(json.dumps(plan))
        return d

    def run_all(self, crates, jobs=4, memory=64 << 30, tpm=(), history=None, empty=None):
        self.history = {} if history is None else history
        return pool.run_all(self.root, crates, self.env, set(tpm), jobs, memory, self.history,
                            say=self.lines.append, empty=empty)

    def verdict(self, results):
        return {r.name.split("/")[-1]: r.ok for r in results}

    def spans(self):
        """(crate, start, end, threads) of every binary that ran."""
        starts, out = {}, []
        for line in self.events.read_text().splitlines() if self.events.exists() else []:
            kind, name, *rest = line.split()
            if kind == "start":
                starts.setdefault(name, []).append((float(rest[1]), rest[0]))
            else:
                t0, threads = starts[name].pop(0)
                out.append((name, t0, float(rest[0]), threads))
        return out

    def most_at_once(self):
        points = sorted([(s, 1) for _, s, _, _ in self.spans()] + [(e, -1) for _, _, e, _ in self.spans()])
        n = top = 0
        for _, d in points:
            n += d
            top = max(top, n)
        return top


class Verdict(Tree):
    def test_each_crate_passes_or_fails_as_its_binaries_do(self):
        a = self.crate("a_proofs", bins=[OK, OK])
        b = self.crate("b_proofs", bins=[OK, "sys.exit(3)\n"])
        c = self.crate("c_proofs", bins=[])
        self.assertEqual(self.verdict(self.run_all([a, b, c])),
                         {"a_proofs": True, "b_proofs": False, "c_proofs": True})

    def test_a_failing_crate_prints_its_whole_output(self):
        lines = "".join(f"print('line-{i}')\n" for i in range(200))
        a = self.crate("a_proofs", build_out="built-once", bins=[lines + FAIL])
        self.run_all([a])
        said = "\n".join(self.lines)
        self.assertIn("FAIL u/a_proofs", said)
        for i in range(200):
            self.assertIn(f"line-{i}\n", said + "\n")
        self.assertIn("built-once", said)

    def test_a_crate_that_does_not_build_fails_with_its_output_and_runs_nothing(self):
        a = self.crate("a_proofs", build=101, build_out="error[E0425]: cannot find value",
                       bins=[SLEEP.format(s=0)])
        self.assertEqual(self.verdict(self.run_all([a])), {"a_proofs": False})
        self.assertIn("error[E0425]: cannot find value", "\n".join(self.lines))
        self.assertEqual(self.spans(), [])

    def warning(self, text, spans=True, package=None):
        package = package or self.root / "u" / "a_proofs"
        return json.dumps({"reason": "compiler-message", "package_id": f"path+file://{package}#a@0.1.0", "message": {
            "level": "warning", "rendered": text + "\n", "message": text,
            "spans": [{"file_name": "src/x.rs"}] if spans else []}})

    def test_a_warning_of_its_build_fails_the_crate_and_is_shown(self):
        a = self.crate("a_proofs", build_out=self.warning("warning: unused variable: `held`"),
                       bins=[SLEEP.format(s=0)])
        b = self.crate("b_proofs", build_out=self.warning("warning: 1 warning emitted", spans=False,
                                                          package=self.root / "u" / "b_proofs"), bins=[OK])
        self.assertEqual(self.verdict(self.run_all([a, b])), {"a_proofs": False, "b_proofs": True})
        said = "\n".join(self.lines)
        self.assertIn("warning: unused variable: `held`", said)
        self.assertIn("1 warning in the build", said)
        self.assertNotIn("{", said, "cargo's JSON is rendered, not printed")
        self.assertEqual(self.spans(), [], "a crate that warns runs no tests")

    def test_a_warning_of_a_path_dependency_is_shown_and_does_not_fail(self):
        dep = self.root / "u" / "shim"
        old = json.dumps({"reason": "compiler-message", "package_id": f"shim 0.1.0 (path+file://{dep})",
                          "message": {"level": "warning", "rendered": "warning: in the shim\n",
                                      "spans": [{"file_name": "src/s.rs"}]}})
        a = self.crate("a_proofs", build_out=self.warning("warning: in the shim", package=dep) + "\n" + old,
                       bins=[OK])
        self.assertEqual(self.verdict(self.run_all([a])), {"a_proofs": True})
        self.assertEqual(pool.package_dir(f"shim 0.1.0 (path+file://{dep})"), dep)
        self.assertIsNone(pool.package_dir("registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0"))

    def test_a_crate_the_flake_does_not_lint_whole_may_warn(self):
        nix = self.root / "tools/nix/checks.nix"
        nix.parent.mkdir(parents=True)
        nix.write_text('  lintLib = [\n    "a_proofs"\n  ];\n  lintNone = [ "b_proofs" ];\n')
        u = self.root / "u"
        a = self.crate("a_proofs", build_out=self.warning("warning: unused", package=u / "a_proofs"), bins=[OK])
        b = self.crate("b_proofs", build_out=self.warning("warning: unused", package=u / "b_proofs"), bins=[OK])
        c = self.crate("c_proofs", build_out=self.warning("warning: unused", package=u / "c_proofs"), bins=[OK])
        self.assertEqual(self.verdict(self.run_all([a, b, c])),
                         {"a_proofs": True, "b_proofs": True, "c_proofs": False})

    def test_cargo_is_asked_for_its_messages_as_json(self):
        a = self.crate("a_proofs", bins=[OK])
        self.run_all([a])
        args = Path(self.target / "args").read_text() if (self.target / "args").exists() else ""
        self.assertIn("--message-format=json", args)

    def test_a_killed_binary_fails_its_crate(self):
        a = self.crate("a_proofs", bins=["os.kill(os.getpid(), 9)\n"])
        self.assertEqual(self.verdict(self.run_all([a])), {"a_proofs": False})

    def test_a_doctest_runs_during_the_build_and_its_failure_counts(self):
        a = self.crate("a_proofs", bins=[OK], doc=mark(".doc", "doc-ran") + FAIL)
        self.assertEqual(self.verdict(self.run_all([a])), {"a_proofs": False})
        self.assertTrue(Path(f"{self.events}.doc").exists())

    def test_tests_that_could_not_run_fail_their_crate(self):
        a = self.crate("a_proofs", bins=[OK])
        with mock.patch.object(pool, "test", side_effect=RuntimeError("lost")):
            results = self.run_all([a])
        self.assertEqual(self.verdict(results), {"a_proofs": False})
        self.assertIn("did not run: RuntimeError('lost')", "\n".join(self.lines))


class Needs(Tree):
    """What a crate needs of the machine, said once by name when it is not
    there, and the crate failed, never skipped."""

    def boxed(self, crates, box, why):
        asked = []

        def refused():
            asked.append(1)
            return why
        self.history = {}
        results = pool.run_all(self.root, crates, self.env, set(), 4, 64 << 30, self.history,
                               say=self.lines.append, box=set(box), refused=refused)
        return results, asked

    def test_a_box_crate_where_namespaces_are_refused_fails_with_one_line_and_runs_nothing(self):
        a, b, c = (self.crate(f"{n}_proofs", bins=[SLEEP.format(s=0)]) for n in "abc")
        results, asked = self.boxed([a, b, c], [a, b], "unshare: write failed /proc/self/uid_map")
        self.assertEqual(self.verdict(results), {"a_proofs": False, "b_proofs": False, "c_proofs": True})
        said = "\n".join(self.lines)
        self.assertEqual(said.count("this machine refuses that (unshare: write failed /proc/self/uid_map)"), 2)
        self.assertIn("kernel.apparmor_restrict_unprivileged_userns=0", said)
        self.assertEqual([x[0] for x in self.spans()], ["c_proofs"], "no test of a box crate runs")
        self.assertEqual(asked, [1], "the machine is asked once")

    def test_a_box_crate_runs_its_tests_where_namespaces_are_allowed(self):
        a = self.crate("a_proofs", bins=[SLEEP.format(s=0)])
        results, asked = self.boxed([a], [a], None)
        self.assertEqual(self.verdict(results), {"a_proofs": True})
        self.assertEqual([x[0] for x in self.spans()], ["a_proofs"])
        self.assertEqual(asked, [1])

    def test_a_box_crate_that_does_not_build_fails_on_its_build_without_asking(self):
        a = self.crate("a_proofs", build=101, build_out="error[E0425]")
        results, asked = self.boxed([a], [a], "refused")
        self.assertEqual(self.verdict(results), {"a_proofs": False})
        self.assertEqual(asked, [])

    def test_the_machine_is_asked_by_unshare_as_the_box_maps_itself(self):
        calls = []

        def run(argv, **kw):
            calls.append(argv)
            return mock.Mock(returncode=1, stderr="unshare: write failed /proc/self/uid_map: Operation not permitted\n")
        self.assertEqual(pool.box_refused(run), "unshare: write failed /proc/self/uid_map: Operation not permitted")
        self.assertEqual(calls[0][:2], ["unshare", "--map-root-user"])
        self.assertIsNone(pool.box_refused(lambda argv, **kw: mock.Mock(returncode=0, stderr="")))
        self.assertEqual(pool.box_refused(lambda argv, **kw: mock.Mock(returncode=2, stderr="")), "unshare exited 2")

        def missing(argv, **kw):
            raise FileNotFoundError(2, "No such file or directory", "unshare")
        self.assertIn("No such file or directory", pool.box_refused(missing))

    def test_the_box_crates_are_the_flakes(self):
        nix = self.root / "tools/nix"
        nix.mkdir(parents=True)
        (nix / "checks.nix").write_text('  needsTpm = [ "u/t_proofs" ];\n'
                                       '  needsBox = [ "u/a_proofs" "u/b_proofs" ];\n')
        self.assertEqual(pool.needs_box(self.root), {self.root / "u/a_proofs", self.root / "u/b_proofs"})
        self.assertEqual(pool.needs_tpm(self.root), {self.root / "u/t_proofs"})
        self.assertEqual(pool.needs_box(self.root / "elsewhere"), set(), "no checks.nix, no box crate")

    def test_a_tpm_crate_without_its_tools_or_nix_says_what_it_needs(self):
        a = self.crate("a_proofs", bins=[OK])
        self.env["PATH"] = str(self.root / "bin")
        with mock.patch.object(pool.shutil, "which", lambda name, *a, **k: None):
            results = self.run_all([a], tpm=[a])
        self.assertEqual(self.verdict(results), {"a_proofs": False})
        said = "\n".join(self.lines)
        self.assertIn("cannot start nix", said)
        self.assertIn("runs against a software TPM, and this host has neither swtpm nor tpm2_pcrextend nor nix", said)


class Order(Tree):
    def test_one_cargo_call_per_crate_and_never_two_at_once(self):
        crates = [self.crate(f"{n}_proofs", build_s=0.2, bins=[SLEEP.format(s=0.3)]) for n in "abcd"]
        self.run_all(crates, jobs=3)
        calls = (self.target / "calls").read_text().split("\n")[:-1]
        self.assertEqual(sorted(c.split()[0] for c in calls), [f"{n}_proofs" for n in "abcd"])
        self.assertTrue(all(c.endswith("-j 3") for c in calls))
        self.assertFalse((self.target / "overlap").exists())

    def test_a_crate_binaries_run_in_order_one_at_a_time_and_stop_at_a_failure(self):
        a = self.crate("a_proofs", bins=[
            SLEEP.format(s=0.2) + mark(".n", "0"),
            SLEEP.format(s=0.2) + mark(".n", "1") + FAIL,
            mark(".n", "2")])
        self.run_all([a])
        self.assertEqual(Path(f"{self.events}.n").read_text().split(), ["0", "1"])
        self.assertEqual(self.most_at_once(), 1)

    def test_crates_test_side_by_side_up_to_the_jobs(self):
        crates = [self.crate(f"{n}_proofs", bins=[SLEEP.format(s=0.6)]) for n in "abcdef"]
        start = time.monotonic()
        self.assertTrue(all(self.verdict(self.run_all(crates, jobs=3)).values()))
        self.assertEqual(self.most_at_once(), 3)
        self.assertLess(time.monotonic() - start, 6 * 0.6)

    def test_memory_caps_the_crates_at_once(self):
        crates = [self.crate(f"{n}_proofs", bins=[SLEEP.format(s=0.4)]) for n in "abcd"]
        history = {f"u/{n}_proofs": {"cpu": 1.0, "bytes": 1 << 30} for n in "abcd"}
        self.run_all(crates, jobs=4, memory=(2 << 30) + (1 << 29), history=history)
        self.assertEqual(self.most_at_once(), 2)

    def test_no_reading_of_memory_tests_one_crate_at_a_time(self):
        crates = [self.crate(f"{n}_proofs", bins=[SLEEP.format(s=0.3)]) for n in "abc"]
        self.run_all(crates, jobs=4, memory=0)
        self.assertEqual(self.most_at_once(), 1)

    def test_a_tpm_crate_and_a_heavy_crate_run_alone_with_every_job(self):
        names = "abcdef"
        crates = [self.crate(f"{n}_proofs", bins=[SLEEP.format(s=0.4)]) for n in names]
        history = {f"u/{n}_proofs": {"cpu": 1.0, "bytes": 1 << 20} for n in names}
        history["u/c_proofs"]["cpu"] = pool.HEAVY
        with mock.patch.object(pool, "TPM_TOOLS", ()):
            self.run_all(crates, jobs=4, tpm=[crates[4]], history=history)
        spans = self.spans()
        for alone in ("c_proofs", "e_proofs"):
            (_, s, e, threads), = [x for x in spans if x[0] == alone]
            self.assertEqual(threads, "4")
            self.assertEqual([x[0] for x in spans if x[0] != alone and x[1] < e and x[2] > s], [])
        self.assertEqual({x[3] for x in spans if x[0] not in ("c_proofs", "e_proofs")}, {"1"})
        self.assertGreater(self.most_at_once(), 1)

    def test_a_crate_that_holds_a_real_time_under_a_limit_runs_alone_one_test_at_a_time(self):
        names = "abcd"
        crates = [self.crate(f"{n}_proofs", bins=[SLEEP.format(s=0.4)]) for n in names]
        (crates[1] / "tests").mkdir()
        (crates[1] / "tests" / "press.rs").write_text(
            "let t = Instant::now();\npress();\nassert!(t.elapsed() < FRAME, \"held {:?}\", t.elapsed());\n")
        # A model clock, or only a lower bound, is the same under any load.
        (crates[2] / "src").mkdir()
        (crates[2] / "src" / "model.rs").write_text("assert!(waited < Duration::from_millis(5));\n")
        (crates[3] / "src").mkdir()
        (crates[3] / "src" / "pause.rs").write_text(
            "let t = Instant::now();\nassert!(t.elapsed() >= Duration::from_millis(20));\n")
        self.assertEqual([pool.timed(c) for c in crates], [False, True, False, False])
        history = {f"u/{n}_proofs": {"cpu": 1.0, "bytes": 1 << 20} for n in names}
        self.run_all(crates, jobs=4, history=history)
        spans = self.spans()
        (_, s, e, threads), = [x for x in spans if x[0] == "b_proofs"]
        self.assertEqual(threads, "1", "a timed crate runs its own tests side by side")
        self.assertEqual([x[0] for x in spans if x[0] != "b_proofs" and x[1] < e and x[2] > s], [])
        self.assertGreater(self.most_at_once(), 1, "the other crates still run side by side")

    def test_the_failing_tests_and_their_panic_lines_are_kept_with_the_result(self):
        out = ("running 3 tests\ntest a::ok ... ok\ntest a::late ... FAILED\ntest b::wrong ... FAILED\n\n"
               "failures:\n\n---- a::late stdout ----\nnoise before\n"
               "thread 'a::late' panicked at tests/press.rs:12:5:\na press held the shell 20ms, past a frame\n"
               "note: run with `RUST_BACKTRACE=1`\n\n---- b::wrong stdout ----\n"
               "thread 'b::wrong' panicked at src/x.rs:3:9:\nassertion `left == right` failed\n  left: 1\n"
               "\nfailures:\n    a::late\n    b::wrong\n\ntest result: FAILED. 1 passed; 2 failed\n")
        self.assertEqual(pool.failures(out), [
            ("a::late", ["thread 'a::late' panicked at tests/press.rs:12:5:",
                         "a press held the shell 20ms, past a frame", "note: run with `RUST_BACKTRACE=1`"]),
            ("b::wrong", ["thread 'b::wrong' panicked at src/x.rs:3:9:", "assertion `left == right` failed",
                          "  left: 1"]),
        ])
        a = self.crate("a_proofs", bins=[f"print({out!r})\n" + FAIL])
        b = self.crate("b_proofs", bins=[OK])
        results = {r.name: r for r in self.run_all([a, b])}
        self.assertEqual([t for t, _ in results["u/a_proofs"].why], ["a::late", "b::wrong"])
        self.assertEqual(results["u/b_proofs"].why, ())

    def test_the_slowest_crate_measured_here_builds_first_after_new_ones(self):
        crates = [self.crate(f"{n}_proofs", bins=[OK]) for n in "abc"]
        history = {"u/a_proofs": {"cpu": 2.0}, "u/b_proofs": {"cpu": 9.0}}
        self.assertEqual([c.name for c in pool.order(crates, self.root, history)],
                         ["c_proofs", "b_proofs", "a_proofs"])
        self.run_all(crates, history=history)
        self.assertEqual(set(self.history), {f"u/{n}_proofs" for n in "abc"})

    def test_the_target_is_emptied_only_when_every_binary_built_has_run(self):
        crates = [self.crate(f"{n}_proofs", bins=[SLEEP.format(s=0.3)]) for n in "abc"]
        seen = []

        def empty(target):
            calls = (self.target / "calls").read_text().count("\n") if (self.target / "calls").exists() else 0
            spans = self.spans()
            seen.append((calls, len([line for line in self.lines if line.startswith("proofs:")]),
                         len(spans), len(self.events.read_text().splitlines()) if self.events.exists() else 0))
        with mock.patch.object(pool, "low", return_value=True):
            self.run_all(crates, empty=empty)
        self.assertEqual([s[:3] for s in seen], [(0, 0, 0), (1, 1, 1), (2, 2, 2)])
        self.assertEqual([s[3] for s in seen], [0, 2, 4])


class Reuse(Tree):
    """The run with the passes of passed.py: a crate held there is named and
    never built, the rest run in the pool, and only a crate that passed has
    its key kept."""

    class Passes:
        kept: list = []  # noqa: RUF012  (the one record the stand-in keeps, read by the test)

        def __init__(self, root, store, env, never=()):
            self.root = root

        def key(self, crate):
            return f"key-{crate.name}"

        def held(self, key):
            return 1.0 if key == "key-a_proofs" else None

        def keep(self, key):
            self.kept.append(key)

    def test_a_held_crate_is_not_run_and_only_a_pass_is_kept(self):
        from . import __main__ as runner
        crates = [self.crate("a_proofs", bins=[OK]), self.crate("b_proofs", bins=[OK]),
                  self.crate("c_proofs", bins=[FAIL])]
        self.Passes.kept = []
        state_dir = tempfile.mkdtemp(dir=self.root)
        env = dict(self.env, NONOS_PROOFS_TARGET=str(self.target), NONOS_PROOFS_STATE=state_dir,
                   NONOS_PROOFS_JOBS="2")
        with mock.patch.dict(os.environ, env, clear=True), mock.patch.object(runner, "Passes", self.Passes), \
                mock.patch.object(runner, "needs_tpm", return_value=set()), \
                contextlib.redirect_stdout(io.StringIO()) as out:
            rc = runner.run(self.root, crates, fresh=False)
        self.assertEqual(rc, 1)
        self.assertIn("proofs: same u/a_proofs", out.getvalue())
        self.assertIn("proofs: 2 crates to run", out.getvalue())
        self.assertNotIn("a_proofs", (self.target / "calls").read_text())
        self.assertEqual(self.Passes.kept, ["key-b_proofs"])
        self.assertIn("proofs: 2 of 3 crates pass", out.getvalue())

    def test_the_failing_test_and_its_panic_lines_come_last_beside_the_fail(self):
        from . import __main__ as runner
        out_text = ("---- a::late stdout ----\nthread 'a::late' panicked at tests/press.rs:12:5:\n"
                    "a press held the shell 20ms, past a frame\n\nfailures:\n    a::late\n")
        crates = [self.crate("a_proofs", bins=[f"print({out_text!r})\n" + FAIL]), self.crate("b_proofs", bins=[OK])]
        env = dict(self.env, NONOS_PROOFS_TARGET=str(self.target), NONOS_PROOFS_STATE=tempfile.mkdtemp(dir=self.root),
                   NONOS_PROOFS_JOBS="2")
        with mock.patch.dict(os.environ, env, clear=True), mock.patch.object(runner, "needs_tpm", return_value=set()), \
                contextlib.redirect_stdout(io.StringIO()) as out:
            runner.run(self.root, crates, fresh=True)
        tail = out.getvalue().rstrip("\n").splitlines()[-4:]
        self.assertTrue(tail[0].startswith("proofs: 1 of 2 crates pass") and tail[0].endswith("; FAIL u/a_proofs"),
                        tail)
        self.assertEqual(tail[1:], ["proofs: FAIL u/a_proofs a::late",
                                    "proofs:   thread 'a::late' panicked at tests/press.rs:12:5:",
                                    "proofs:   a press held the shell 20ms, past a frame"])


class Record(unittest.TestCase):
    def test_a_binary_in_the_target_is_written_down_and_another_runs_now(self):
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            (d / "target").mkdir()
            inside, outside = d / "target" / "t", d / "doc"
            for p, rc in ((inside, 0), (outside, 7)):
                p.write_text(f"#!{sys.executable}\nimport sys\nopen('{p}.ran', 'w')\nsys.exit({rc})\n")
                p.chmod(p.stat().st_mode | stat.S_IEXEC)
            env = dict(os.environ, CARGO_TARGET_DIR=str(d / "target"),
                       NONOS_PROOFS_RECORD=str(d / "list"), MARK="m")
            import subprocess
            run = [sys.executable, "-I", str(pool.RECORD)]
            self.assertEqual(subprocess.run(run + [str(inside), "--quiet"], env=env, check=False).returncode, 0)
            self.assertFalse(Path(f"{inside}.ran").exists())
            self.assertEqual(subprocess.run(run + [str(outside)], env=env, check=False).returncode, 7)
            self.assertTrue(Path(f"{outside}.ran").exists())
            (entry,) = [json.loads(line) for line in (d / "list").read_text().splitlines()]
            self.assertEqual(entry["argv"], [str(inside), "--quiet"])
            self.assertEqual(entry["env"]["MARK"], "m")
            self.assertNotIn(record.LIST, entry["env"])


class Machine(unittest.TestCase):
    def test_cores_and_memory_honour_the_control_group(self):
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            (d / "cpu.max").write_text("150000 100000\n")
            (d / "memory.max").write_text(str(6 << 30))
            (d / "memory.current").write_text(str(2 << 30))
            (d / "meminfo").write_text("MemTotal: 99999999 kB\nMemAvailable: 8388608 kB\n")
            with mock.patch.object(budget.os, "sched_getaffinity", return_value=set(range(8))):
                self.assertEqual(budget.cores(d), 2)
            self.assertEqual(budget.memory(d / "meminfo", d), 4 << 30)
            (d / "memory.max").write_text("max\n")
            (d / "cpu.max").write_text("max 100000\n")
            self.assertEqual(budget.memory(d / "meminfo", d), 8 << 30)
            with mock.patch.object(budget.os, "sched_getaffinity", return_value=set(range(8))):
                self.assertEqual(budget.cores(d), 8)

    def test_the_build_beside_the_tests_keeps_its_share(self):
        with mock.patch.object(budget, "memory", return_value=10 << 30), \
             mock.patch.object(budget, "cores", return_value=4):
            self.assertEqual(budget.budget({}), (4, 6 << 30))
            self.assertEqual(budget.budget({"NONOS_PROOFS_JOBS": "2"}), (2, 8 << 30))
        with mock.patch.object(budget, "memory", return_value=None):
            self.assertEqual(budget.budget({"NONOS_PROOFS_JOBS": "2"}), (2, 0))

    def test_state_is_kept_per_host_user_and_checkout_and_never_inside_it(self):
        with tempfile.TemporaryDirectory() as d:
            d = Path(d).resolve()
            one, two = d / "one", d / "two"
            env = {"XDG_CACHE_HOME": str(d / "cache")}
            a, b = state.directory(one, env), state.directory(two, env)
            self.assertNotEqual(a, b)
            self.assertTrue(a.is_relative_to(d / "cache" / "nonos-proofs"))
            with mock.patch.object(state.socket, "gethostname", return_value="elsewhere"):
                self.assertNotEqual(state.directory(one, env), a)
            with mock.patch.object(state.os, "getuid", return_value=4242):
                self.assertNotEqual(state.directory(one, env), a)
            self.assertIsNone(state.directory(one, {"NONOS_PROOFS_STATE": str(one / "target" / "s")}))
            self.assertIsNone(state.directory(one, {"XDG_CACHE_HOME": str(one)}))
            state.save(a, "times.json", {"x": {"cpu": 1.0}})
            self.assertEqual(state.load(a, "times.json"), {"x": {"cpu": 1.0}})
            (a / "times.json").write_text("{cut")
            self.assertEqual(state.load(a, "times.json"), {})
            self.assertEqual(state.load(None, "times.json"), {})


if __name__ == "__main__":
    unittest.main()

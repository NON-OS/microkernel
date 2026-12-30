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
"""The machine part of tools/nonos-drive-pair: a kept side is installed
first by the steps of the kept-install row, and a restart starts it again
on its disk only once it has powered off, each boot to a log of its own."""

import contextlib
import importlib.machinery
import importlib.util
import io
import subprocess
import sys
import tempfile
import types
import unittest
from contextlib import contextmanager
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

import nonos_test_image as ti  # noqa: E402
from nonos_smp_rig.onion import Unreachable  # noqa: E402


def script():
    loader = importlib.machinery.SourceFileLoader("drive_pair", str(ROOT / "tools/nonos-drive-pair"))
    spec = importlib.util.spec_from_loader("drive_pair", loader)
    mod = importlib.util.module_from_spec(spec)
    loader.exec_module(mod)
    return mod


class Qemu:
    def __init__(self, ends):
        self.ends = ends

    def wait(self, timeout):
        if not self.ends:
            raise subprocess.TimeoutExpired("qemu", timeout)


class Machine(unittest.TestCase):
    def setUp(self):
        self.dp = script()
        self.booted = []

    def boot(self, side, args, name):
        self.booted.append((side, tuple(args), name))
        return (f"q-{name}", f"/{side}/{name}")

    def test_a_kept_side_starts_again_on_its_disk_in_a_log_of_its_own(self):
        boots, count = {"b": (Qemu(True), None)}, {"b": 1}
        got = self.dp.started_again("b", ["b"], boots, self.boot, count)
        self.assertEqual(got, ("q-serial-2.log", "/b/serial-2.log"))
        self.assertEqual(self.booted, [("b", (*ti.KEPT_MACHINE["second"], "--lane", "iommu=intel"), "serial-2.log")])
        self.assertEqual(self.dp.started_again("b", ["b"], boots, self.boot, count)[1], "/b/serial-3.log")

    def test_a_side_that_keeps_no_disk_is_not_started_again(self):
        got = self.dp.started_again("a", ["b"], {"a": (Qemu(True), None)}, self.boot, {"a": 1})
        self.assertEqual(got, "it keeps no disk to start again from (--kept)")
        self.assertEqual(self.booted, [])

    def test_a_machine_that_has_not_powered_off_is_not_started_again(self):
        got = self.dp.started_again("b", ["b"], {"b": (Qemu(False), None)}, self.boot, {"b": 1})
        self.assertEqual(got, f"it has not powered off in {self.dp.OFF_WAIT_S} s")
        self.assertEqual(self.booted, [])

    def test_the_kept_disk_is_written_by_the_steps_of_the_kept_install_row(self):
        walked = []
        self.dp.run = lambda q, step, out, serial: walked.append((q, step)) or True
        self.assertIsNone(self.dp.installed("b", self.boot, Path("/b")))
        self.assertEqual(self.booted, [("b", ti.KEPT_MACHINE["install"], "install.log")])
        steps = list(self.dp.lines((ROOT / "tools/nonos_test_image/kept/install.steps").read_text()))
        at = steps.index(self.dp.LOCAL_STEP) + 1
        self.assertEqual(steps[at], "key:ret", "the kept rows leave setup's choice as it is")
        allowed = [*steps[:at], "key:down", "wait:2", "key:ret", *steps[at + 1:]]
        route = allowed.index(self.dp.ROUTE_STEP) + 1
        self.assertEqual(allowed[route], "key:ret", "the kept rows leave the route on its default")
        on_tor = [*allowed[:route], "key:down", "wait:2", "key:ret", *allowed[route + 1:]]
        self.assertEqual(
            [s for _, s in walked], on_tor, "the same walk, with local software switched on and the route on Tor"
        )
        rows = (ROOT / "tools/nonos_test_image/rows.toml").read_text()
        self.assertIn('steps = "tools/nonos_test_image/kept/install.steps"\nkept = "install"', rows)

    def test_an_install_that_stops_says_at_which_step(self):
        self.dp.run = lambda q, step, out, serial: not step.startswith("then:[SETUP] screen 2")
        why = self.dp.installed("b", self.boot, Path("/b"))
        self.assertRegex(why, r"\Ab: its kept disk was not written: install step \d+ 'then:\[SETUP\] screen 2")


    def test_local_software_is_switched_on_at_its_own_step_alone(self):
        local = self.dp.LOCAL_STEP
        got = self.dp.allowing(["key:ret", local, "key:ret", "then:x:1", "key:ret"])
        self.assertEqual(got, ["key:ret", local, "key:down", "wait:2", "key:ret", "then:x:1", "key:ret"])
        for wrong in ([local], [local, "key:down"], ["key:ret"], [local, "key:ret", local, "key:ret"]):
            with self.assertRaises(ValueError):
                self.dp.allowing(wrong)

    def test_the_route_is_put_on_tor_at_its_own_step_alone(self):
        route = self.dp.ROUTE_STEP
        got = self.dp.on_tor(["key:ret", route, "key:ret", "then:x:1", "key:ret"])
        self.assertEqual(got, ["key:ret", route, "key:down", "wait:2", "key:ret", "then:x:1", "key:ret"])
        for wrong in ([route], [route, "key:down"], ["key:ret"], [route, "key:ret", route, "key:ret"]):
            with self.assertRaises(ValueError):
                self.dp.on_tor(wrong)

    def test_every_rig_walk_that_runs_setup_puts_its_route_on_tor(self):
        """The rig's server is an onion service only Tor reaches, and setup's
        route is Nym by default: each side a pair walk takes through setup
        itself chooses Tor, one row down, as a kept side's install does."""
        rig = ROOT / "userland/capsule_simplex_ui/test"
        walks = sorted(rig.glob("pair*.steps"))
        self.assertTrue(walks)
        seen = 0
        for walk in walks:
            steps = list(self.dp.lines(walk.read_text()))
            for n, step in enumerate(steps):
                if step.endswith(self.dp.ROUTE_STEP):
                    seen += 1
                    pre = step[: len(step) - len(self.dp.ROUTE_STEP)]
                    want = [f"{pre}key:down", f"{pre}wait:2", f"{pre}key:ret"]
                    self.assertEqual(steps[n + 1 : n + 4], want, walk.name)
        self.assertGreaterEqual(seen, 2, "pair.steps and pair-kept.steps take a side through setup")

    def test_an_install_walk_with_no_local_software_step_boots_nothing(self):
        self.dp.allowing = lambda steps: (_ for _ in ()).throw(ValueError("no step"))
        self.dp.run = lambda q, step, out, serial: True
        why = self.dp.installed("b", self.boot, Path("/b"))
        self.assertEqual(why, "b: its kept disk was not written: no step")
        self.assertEqual(self.booted, [])


class Films(unittest.TestCase):
    def test_each_side_named_is_filmed_once_to_its_file(self):
        dp = script()
        self.assertEqual(dp.filmed(["a=one.mp4", "b=two.mp4"], ("a", "b")),
                         {"a": Path("one.mp4"), "b": Path("two.mp4")})
        self.assertEqual(dp.filmed([], ("a", "b")), {})
        for wrong in (["c=x.mp4"], ["a=x.mp4", "a=y.mp4"], ["a"], ["a="], ["b=x.mp4"]):
            with self.assertRaises(ValueError, msg=wrong):
                dp.filmed(wrong, ("a",))

    def test_a_film_of_no_machine_is_refused_before_any_machine(self):
        dp = script()
        d = Path(tempfile.mkdtemp())
        (d / "w.steps").write_text("until:desktop:60\na:key:ret\n")
        fetched = []
        dp.rig.fetched = lambda: fetched.append(1)
        said = io.StringIO()
        with contextlib.redirect_stderr(said):
            code = dp.main(["--image", "x", "--out", str(d / "o"), "--steps", str(d / "w.steps"),
                            "--record", "b=b.mp4"])
        self.assertEqual((code, fetched), (1, []))
        self.assertIn("--record b=b.mp4", said.getvalue())


    def test_a_filmed_side_boots_on_its_film_and_its_steps_caption_it(self):
        dp = script()
        d = Path(tempfile.mkdtemp())
        (d / "w.steps").write_text("a:say:hello\na:key:ret\n")

        class Rig:
            took = None

            def __init__(self, *args):
                self.folder = Path(args[2])

            def up(self, *args):
                return "smp://x"

            def down(self):
                pass

        film = types.SimpleNamespace(display=123)
        opened, started, taken = [], [], []

        @contextmanager
        def filming(root, path, workdir):
            opened.append((path, workdir))
            yield film

        def start(root, image, out, serial, args, display=None):
            started.append(display)
            return Qemu(True)

        qmp = types.SimpleNamespace(Qmp=lambda path, wait: types.SimpleNamespace(quit=lambda: None))
        dp.run = lambda q, step, folder, serial, f=None: taken.append((step, f)) or True
        with contextlib.ExitStack() as patched:
            for owner, name, value in [(dp.rig, "fetched", lambda: "program"),
                                       (dp.onion, "fetched", lambda cache, get: "tor"),
                                       (dp.onion, "Rig", Rig), (dp.onion, "times", lambda took: "up"),
                                       (dp.record, "filming", filming), (dp.record, "cut", lambda f: True),
                                       (dp.machine, "start", start), (dp.machine, "stop", lambda q: None)]:
                patched.enter_context(mock.patch.object(owner, name, value))
            patched.enter_context(mock.patch.dict(sys.modules, {"qmp": qmp}))
            patched.enter_context(contextlib.redirect_stdout(io.StringIO()))
            code = dp.main(["--image", "x", "--out", str(d / "o"), "--steps", str(d / "w.steps"),
                            "--record", "a=a.mp4"])
        self.assertEqual(code, 0)
        self.assertEqual(opened, [(Path("a.mp4"), d / "o" / "a")])
        self.assertEqual(started, [123], "the machine is shown on its film's display")
        self.assertEqual(taken, [("say:hello", film), ("key:ret", film)])


class RigSetUp(unittest.TestCase):
    """The rig is set up again, with a new Tor, when its first set-up does
    not come up, before any guest starts; each set-up's Tor log is kept."""

    def rigs(self, fails):
        made = []

        class Rig:
            def __init__(self, folder):
                self.folder, self.downs = Path(folder), 0
                (self.folder / "tor").mkdir()
                (self.folder / "tor/tor.log").write_text(f"log of set-up {len(made) + 1}\n")
                made.append(self)

            def up(self, set_up, start):
                if len(made) <= fails:
                    raise Unreachable(f"down {len(made)}")
                return "smp://x"

            def down(self):
                self.downs += 1
        return made, Rig

    def test_a_set_up_that_does_not_come_up_is_made_again_once(self):
        dp, out = script(), Path(tempfile.mkdtemp())
        made, Rig = self.rigs(1)
        with contextlib.redirect_stdout(io.StringIO()) as said:
            (address, r), why = dp.rig_up(lambda: Rig(tempfile.mkdtemp()), out)
        self.assertEqual((address, why, r), ("smp://x", None, made[1]))
        self.assertEqual([m.downs for m in made], [1, 0])
        self.assertIn("set-up 1 of 2: down 1", said.getvalue())
        self.assertEqual((out / "rig-1/tor.log").read_text(), "log of set-up 1\n")
        self.assertEqual((out / "rig-2/tor.log").read_text(), "log of set-up 2\n")

    def test_two_that_do_not_come_up_give_the_walk_up_by_the_last(self):
        dp, out = script(), Path(tempfile.mkdtemp())
        made, Rig = self.rigs(2)
        with contextlib.redirect_stdout(io.StringIO()):
            up, why = dp.rig_up(lambda: Rig(tempfile.mkdtemp()), out)
        self.assertEqual((up, why), (None, "set-up 2 of 2: down 2"))
        self.assertEqual(len(made), dp.RIG_TRIES)
        self.assertTrue((out / "rig-2/tor.log").is_file())


class Memory(unittest.TestCase):
    """Two machines and the rig fit one runner: each machine of a walk on
    two boots with less than the default, every boot after its install;
    the installer, alone, and a walk of one machine keep the default."""

    def walked(self, text, kept):
        dp = script()
        d = Path(tempfile.mkdtemp())
        (d / "w.steps").write_text(text)

        class Rig:
            took = None

            def __init__(self, *args):
                self.folder = Path(args[2])

            def up(self, *args):
                return "smp://x"

            def down(self):
                pass

        booted = []

        def start(root, image, out, serial, args, display=None):
            booted.append((Path(out).name, Path(serial).name, tuple(args)))
            return Qemu(True)

        qmp = types.SimpleNamespace(Qmp=lambda path, wait: types.SimpleNamespace(quit=lambda: None))
        dp.run = lambda q, step, folder, serial, f=None: True
        argv = ["--image", "x", "--out", str(d / "o"), "--steps", str(d / "w.steps")]
        with contextlib.ExitStack() as patched:
            for owner, name, value in [(dp.rig, "fetched", lambda: "program"),
                                       (dp.onion, "fetched", lambda cache, get: "tor"),
                                       (dp.onion, "Rig", Rig), (dp.onion, "times", lambda took: "up"),
                                       (dp.machine, "start", start), (dp.machine, "stop", lambda q: None)]:
                patched.enter_context(mock.patch.object(owner, name, value))
            patched.enter_context(mock.patch.dict(sys.modules, {"qmp": qmp}))
            patched.enter_context(contextlib.redirect_stdout(io.StringIO()))
            code = dp.main([*argv, *[x for k in kept for x in ("--kept", k)]])
        self.assertEqual(code, 0)
        return dp, booted

    def test_each_machine_of_a_walk_on_two_boots_with_less_and_the_installer_with_the_default(self):
        dp, booted = self.walked("a:key:ret\nb:restart\nb:key:ret\n", ["b"])
        mem = tuple(dp.PAIR_MEM)
        by = {(side, log): args for side, log, args in booted}
        self.assertNotIn("--mem", by[("b", "install.log")], "the installer keeps the default")
        for boot in [("a", "serial.log"), ("b", "serial.log"), ("b", "serial-2.log")]:
            args = by[boot]
            at = args.index("--mem")
            self.assertEqual(args[at:at + 2], mem, boot)
        self.assertEqual(mem, ("--mem", "6G"))

    def test_a_walk_of_one_machine_keeps_the_default(self):
        _, booted = self.walked("a:key:ret\n", [])
        self.assertEqual([b[:2] for b in booted], [("a", "serial.log")])
        self.assertNotIn("--mem", booted[0][2])


class Sides(unittest.TestCase):
    def test_a_kept_side_the_steps_do_not_name_is_refused_before_any_machine(self):
        dp = script()
        d = Path(tempfile.mkdtemp())
        (d / "w.steps").write_text("until:desktop:60\na:key:ret\n")
        fetched = []
        dp.rig.fetched = lambda: fetched.append(1)
        said = io.StringIO()
        with contextlib.redirect_stderr(said):
            code = dp.main(["--image", "x", "--out", str(d / "o"), "--steps", str(d / "w.steps"), "--kept", "b"])
        self.assertEqual(code, 1)
        self.assertEqual(fetched, [], "nothing is fetched or booted")
        self.assertIn("--kept b: the steps name no such machine", said.getvalue())


if __name__ == "__main__":
    unittest.main()

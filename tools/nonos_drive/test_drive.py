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

"""A step that times out leaves the machine's state behind, every CPU's code
read from that CPU, and a monitor that has gone costs the run nothing more.
A say: step captions a recording and only the log of a drive not filmed;
pause: is wait: by another name."""

import contextlib
import io
import sys
import tempfile
import threading
import time
import unittest
import unittest.mock
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import dump, record, step  # noqa: E402


class Machine:
    """Answers QMP as a stopped four-CPU guest would; `gone` drops the line.
    As QEMU does, it forgets a `cpu N` line at the end of its call."""

    def __init__(self, gone=False):
        self.gone = gone

    def cmd(self, name, **args):
        if self.gone:
            raise ConnectionError("QMP closed")
        if name == "query-cpus-fast":
            return {"return": [{"cpu-index": i} for i in range(4)]}
        return {"return": f"{args['command-line']} on cpu {args.get('cpu-index', 0)}"}


class Stuck(unittest.TestCase):
    def test_every_cpu_shows_its_own_code(self):
        with tempfile.TemporaryDirectory() as d:
            text = dump.dump(Machine(), Path(d)).read_text()
        self.assertIn("info registers -a on cpu 0", text)
        for cpu in range(4):
            self.assertIn(f"== cpu {cpu}: x/16i $pc\nx/16i $pc on cpu {cpu}", text)

    def test_a_monitor_that_has_gone_writes_nothing(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertIsNone(dump.dump(Machine(gone=True), Path(d)))
            self.assertFalse((Path(d) / dump.FILE).exists())

    def test_a_regs_step_names_its_file_and_the_run_goes_on(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertTrue(step.run(Machine(), "regs:kpx1", Path(d), Path(d) / "serial.log"))
            self.assertIn("info registers -a", (Path(d) / "regs-kpx1.txt").read_text())
            self.assertFalse((Path(d) / dump.FILE).exists())

    def test_only_a_step_that_timed_out_leaves_it(self):
        for seen in (True, False):
            with tempfile.TemporaryDirectory() as d, unittest.mock.patch.object(
                    step, "until", return_value=seen):
                self.assertEqual(step.run(Machine(), "until:x:1", Path(d), "s"), seen)
                self.assertEqual((Path(d) / dump.FILE).exists(), not seen)


class Until(unittest.TestCase):
    """until: waits for its text printed after the step began, so a suite
    chained after another in one boot waits for its own summary."""

    def test_a_line_printed_before_the_step_does_not_meet_it(self):
        import steps
        with tempfile.TemporaryDirectory() as d:
            serial = Path(d) / "serial.log"
            serial.write_text("SUMMARY total 30 pass 27 fail 1\n")
            self.assertFalse(steps.until(serial, "SUMMARY total", 1.5))

            def later():
                time.sleep(0.3)
                with serial.open("a") as f:
                    f.write("[ruby-test] SUMMARY total 9 pass 9 fail 0\n")
            t = threading.Thread(target=later)
            t.start()
            self.assertTrue(steps.until(serial, "SUMMARY total 9", 3))
            t.join()
            self.assertFalse(steps.until(Path(d) / "none.log", "x", 1.2))


class Untouched:
    """A machine no step should reach: any QMP call fails the test."""

    def cmd(self, name, **args):
        raise AssertionError(f"a say or pause step sent {name}")


def said(s, film=None, serial_path="s"):
    out = io.StringIO()
    with contextlib.redirect_stdout(out), tempfile.TemporaryDirectory() as d:
        ok = step.run(Untouched(), s, Path(d), str(serial_path), film)
    return ok, out.getvalue()


def filmed(d, started_ago=0.0):
    """A Film whose processes no step touches, its caption in `d`."""
    return record.Film(99, Path(d) / "caption.txt", Path(d) / "t.mp4", None, None,
                       started=time.time() - started_ago)


class Say(unittest.TestCase):
    def test_a_drive_not_filmed_only_logs_it(self):
        with unittest.mock.patch.object(step, "say") as write:
            ok, log = said("say:The boot menu: Standard, Hardened, Air-Gapped.")
        self.assertTrue(ok)
        write.assert_not_called()
        self.assertIn("say 'The boot menu: Standard, Hardened, Air-Gapped.'", log)

    def test_a_recording_gets_the_whole_text_colons_and_all(self):
        with tempfile.TemporaryDirectory() as d:
            film = filmed(d)
            self.assertTrue(said("say:Mode: amnesic, by default.", film)[0])
            self.assertEqual(film.caption.read_text(), "Mode: amnesic, by default.")

    def test_say_alone_clears_it(self):
        with tempfile.TemporaryDirectory() as d:
            film = filmed(d)
            said("say:on screen", film)
            ok, log = said("say:", film)
            self.assertTrue(ok)
            self.assertEqual(film.caption.read_text(), "")
        self.assertIn("caption cleared", log)

    def test_each_caption_is_noted_at_its_time_in_the_video(self):
        with tempfile.TemporaryDirectory() as d:
            film = filmed(d, started_ago=3725.0)
            log = said("say:The desktop.", film)[1]
            cues = (Path(d) / record.CUES).read_text()
        self.assertTrue(cues.startswith("1:02:05."), cues)
        self.assertTrue(cues.endswith("\tThe desktop.\n"), cues)
        self.assertIn("say 'The desktop.' at 1:02:05.", log)

    def test_pause_sleeps_as_wait_does(self):
        for s in ("pause:2.5", "wait:2.5"):
            with unittest.mock.patch.object(step.time, "sleep") as sleep:
                self.assertTrue(said(s)[0])
            sleep.assert_called_once_with(2.5)

    def test_after_waits_for_a_second_install_not_the_first(self):
        with tempfile.TemporaryDirectory() as d:
            serial = Path(d) / "serial.log"
            serial.write_text("[LINUX] installed\n")
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertFalse(step.run(Machine(gone=True), "after:[LINUX] installed:1", Path(d),
                                          str(serial)), "the first install's line does not count")

            def second():
                with serial.open("a") as f:
                    f.write("[LINUX] installed\n")
            threading.Timer(0.3, second).start()
            self.assertTrue(said("after:[LINUX] installed:5", serial_path=serial)[0])

    def test_an_unknown_step_still_stops_the_run(self):
        with self.assertRaises(SystemExit):
            said("sya:typo")


if __name__ == "__main__":
    unittest.main()


class Sent:
    """Keeps every input event a step sends, as QMP takes them."""

    def __init__(self):
        self.events = []

    def cmd(self, name, **args):
        if name == "input-send-event":
            self.events.extend(args["events"])
        return {"return": {}}


class Drag(unittest.TestCase):
    def test_press_and_release_send_one_button_each(self):
        q = Sent()
        for s in ("press", "abs:400,300", "abs:600,320", "release"):
            self.assertTrue(step.run(q, s, Path("."), "s"))
        buttons = [e["data"] for e in q.events if e["type"] == "btn"]
        self.assertEqual(buttons, [{"down": True, "button": "left"},
                                   {"down": False, "button": "left"}])
        self.assertEqual(q.events[0]["type"], "btn", "held before the pointer moves")
        self.assertEqual(q.events[-1]["type"], "btn", "let go after it")

    def test_a_right_button_is_named(self):
        q = Sent()
        step.run(q, "press:right", Path("."), "s")
        step.run(q, "release:right", Path("."), "s")
        self.assertEqual([e["data"]["button"] for e in q.events], ["right", "right"])


class Keys:
    """QEMU's send-key as it answers: a qcode it knows is pressed, one it
    does not is refused with its error."""

    KNOWN = {"ctrl", "grave_accent", "e", "ret"}

    def __init__(self):
        self.pressed = []

    def key(self, *names, hold_ms=80):
        bad = [n for n in names if n not in self.KNOWN]
        if bad:
            return {"error": {"class": "GenericError", "desc": f"Invalid parameter '{bad[0]}'"}}
        self.pressed.append(names)
        return {"return": {}}


class KeyStep(unittest.TestCase):
    def run_step(self, s):
        with tempfile.TemporaryDirectory() as d:
            q = Keys()
            with contextlib.redirect_stdout(io.StringIO()) as log:
                ok = step.run(q, s, Path(d), str(Path(d) / "serial.log"))
            return ok, q.pressed, log.getvalue()

    def test_a_key_qemu_knows_is_pressed(self):
        ok, pressed, _ = self.run_step("key:ctrl+grave_accent")
        self.assertTrue(ok)
        self.assertEqual(pressed, [("ctrl", "grave_accent")])

    def test_a_key_qemu_refuses_fails_the_step_and_says_so(self):
        ok, pressed, log = self.run_step("key:ctrl+grave")
        self.assertFalse(ok, "a run must not go on as if the key were pressed")
        self.assertEqual(pressed, [])
        self.assertIn("QEMU refused it", log)

    def test_a_held_key_qemu_refuses_fails_too(self):
        ok, _, _ = self.run_step("hold:grave:300")
        self.assertFalse(ok)


class Shots:
    """A monitor whose screendump writes a picture, refuses, or says yes and
    writes nothing."""

    def __init__(self, how):
        self.how = how

    def shot(self, path):
        if self.how == "refuse":
            return {"error": {"class": "GenericError", "desc": "no surface"}}
        if self.how == "write":
            Path(path).write_bytes(b"\x89PNG")
        return {"return": {}}


class ShotStep(unittest.TestCase):
    def run_shot(self, how):
        with tempfile.TemporaryDirectory() as d, contextlib.redirect_stdout(io.StringIO()) as log:
            return step.run(Shots(how), "shot:home", Path(d), str(Path(d) / "serial.log")), log.getvalue()

    def test_a_shot_qemu_wrote_is_taken(self):
        self.assertEqual(self.run_shot("write"), (True, "  shot home.png\n"))

    def test_a_shot_qemu_refused_fails_the_step_and_says_so(self):
        ok, log = self.run_shot("refuse")
        self.assertFalse(ok)
        self.assertIn("QEMU refused it: no surface", log)

    def test_a_shot_that_wrote_no_picture_fails_the_step(self):
        ok, log = self.run_shot("nothing")
        self.assertFalse(ok)
        self.assertIn("no picture was written", log)


class Walker:
    """Takes key pulses; the `arrive`th one reaches the place, which then
    says so on the serial log, as the world does."""

    def __init__(self, serial, arrive):
        self.serial, self.arrive, self.pulses = serial, arrive, []

    def key(self, *keys, hold_ms=0):
        self.pulses.append((keys, hold_ms))
        if len(self.pulses) == self.arrive:
            with self.serial.open("a") as f:
                f.write("[WORLD] near Some(Stall)\n")


class Seek(unittest.TestCase):
    def test_it_walks_until_the_place_is_reached_and_no_further(self):
        with tempfile.TemporaryDirectory() as d:
            serial = Path(d) / "serial.log"
            serial.write_text("[WORLD] near Some(Stall)\n")
            q = Walker(serial, arrive=3)
            with contextlib.redirect_stdout(io.StringIO()):
                ok = step.run(q, "seek:d+s:[WORLD] near Some(Stall):10", Path(d), str(serial))
            self.assertTrue(ok, "the line said after the step began counts")
            self.assertEqual(len(q.pulses), 3, "no pulse after the place is reached")
            self.assertEqual(q.pulses[0], (("d", "s"), 200))
            self.assertEqual(q.pulses[1], (("s", "d"), 200), "the order turns each pulse")

    def test_a_place_never_reached_fails_the_step(self):
        with tempfile.TemporaryDirectory() as d:
            serial = Path(d) / "serial.log"
            serial.write_text("")
            q = Walker(serial, arrive=0)
            with contextlib.redirect_stdout(io.StringIO()), \
                    unittest.mock.patch.object(step, "dump"):
                self.assertFalse(step.run(q, "seek:a:[WORLD] near Some(Door):1", Path(d), str(serial)))

    def test_keys_by_commas_are_taken_in_turn(self):
        with tempfile.TemporaryDirectory() as d:
            serial = Path(d) / "serial.log"
            serial.write_text("")
            q = Walker(serial, arrive=4)
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertTrue(step.run(q, "seek:d,s:[WORLD] near Some(Stall):10", Path(d), str(serial)))
            self.assertEqual([k for k, _ in q.pulses], [("d",), ("s",), ("d",), ("s",)])


class Street:
    """A figure on the street: each pulse runs it as the world would and
    logs where it is; within reach of x 470 it is at the almanac. The
    city's west end, x 14, stops it."""

    def __init__(self, serial, at):
        self.serial, self.at, self.pulses = serial, at, []

    def key(self, *keys, hold_ms=0):
        from nonos_drive.steer import KEYS, SPEED
        self.pulses.append(keys[0])
        x = max(14.0, self.at + KEYS[keys[0]][0] * SPEED * hold_ms / 1000)
        self.at = x
        near = "Some(Book)" if abs(x - 470.0) < 22.0 else "None"
        with self.serial.open("a") as f:
            f.write(f"[WORLD] near {near} at x {x:.1f}, z 0.0\n")


class Goto(unittest.TestCase):
    def run_from(self, x):
        with tempfile.TemporaryDirectory() as d:
            serial = Path(d) / "serial.log"
            serial.write_text(f"[WORLD] keys held 0000 at x {x:.1f}, z 0.0\n")
            q = Street(serial, x)
            with contextlib.redirect_stdout(io.StringIO()):
                ok = step.run(q, "goto:470,0:[WORLD] near Some(Book):30", Path(d), str(serial))
            return ok, q.pulses

    def test_it_runs_east_to_a_place_from_where_the_figure_is(self):
        ok, pulses = self.run_from(112.0)
        self.assertTrue(ok)
        self.assertEqual(set(pulses), {"d"}, "east is the right key")

    def test_it_runs_west_to_a_place_past_it(self):
        ok, pulses = self.run_from(700.0)
        self.assertTrue(ok)
        self.assertEqual(set(pulses), {"a"}, "west is the left key")

    def test_the_way_left_picks_the_key(self):
        from nonos_drive.steer import ranked
        self.assertEqual(ranked(10.0, 0.0)[0], "d")
        self.assertEqual(ranked(-10.0, 0.0)[0], "a")

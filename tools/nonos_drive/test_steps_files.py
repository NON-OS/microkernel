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
"""Check drive step syntax and the unlock sequence in drive and media files.

Media scenes expand parameters and dispatch additional commands before
calling the drive runner. The film suite checks those command names.
"""

import re
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MEDIA_SCENES = ROOT / "tools/nonos-media/scenes"
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from qmp import keys_for  # noqa: E402

sys.path.insert(0, str(ROOT / "tools"))
from nonos_drive import pair  # noqa: E402

KEY = re.compile(r"^[a-z0-9_]+(\+[a-z0-9_]+)*$")
SECS = re.compile(r"^\d+(\.\d+)?$")
WAITS = ("until", "after", "then")
PLAIN = ("say", "shot", "regs", "unplug", "link", "plug", "goto", "seek", "move", "abs", "power")
MOUSE = ("click", "press", "release")


def steps_files():
    """The steps files under tools/ and userland/, build output left out: a
    search, not git, so the sandboxed static checks find the same files."""
    found = []
    for top in ("tools", "userland"):
        found += [p for p in (ROOT / top).rglob("*.steps") if "target" not in p.parts]
    return sorted(found)


def steps(path):
    """The steps as nonos-drive args.py reads a --steps file."""
    lines = (l.strip() for l in path.read_text().splitlines())
    return [l for l in lines if l and not l.startswith("#")]


def problem(step):
    """What is wrong with one step, or None. A step of a pair walk names its
    machine first (a: or b:), and its own grab and restart steps are read as
    nonos_drive/pair.py reads them."""
    side = pair.SIDE.match(step)
    if side:
        step = pair.NAME.sub("x", side.group(2))
        if step == "restart":
            return None
        if step.startswith("grab:"):
            try:
                pair.grab_parts(step)
            except pair.PairError as why:
                return str(why)
            return None
    kind, sep, arg = step.partition(":")
    if kind in ("wait", "pause"):
        return None if SECS.match(arg) else "not a number of seconds"
    if kind in ("upto", "ends"):
        texts, _, secs = arg.rpartition(":")
        ok = all(texts.split("|")) and SECS.match(secs)
        return None if ok else "not TEXT|TEXT:SECS"
    if kind == "within":
        texts, _, secs = arg.rpartition(":")
        ok = len(texts.split("|")) == 2 and all(texts.split("|")) and SECS.match(secs)
        return None if ok else "not FIRST|SECOND:SECS"
    if kind in WAITS:
        return None if arg else "nothing to wait for"
    if kind == "key":
        return None if KEY.match(arg) else "not a key name"
    if kind in ("keydown", "keyup"):
        return None if KEY.match(arg) and "+" not in arg else "not one key name"
    if kind == "none":
        text, _, secs = arg.rpartition(":")
        return None if text and SECS.match(secs) else "not TEXT:SECS"
    if kind == "hold":
        keys, _, ms = arg.rpartition(":")
        return None if KEY.match(keys) and ms.isdigit() else "not KEYS:MS"
    if kind == "reply":
        texts, _, words = arg.rpartition(":")
        if not texts or not all(texts.split("|")) or not words:
            return "not QUESTION|END:WORDS"
        arg = words
    if kind in ("type", "reply"):
        try:
            for ch in arg:
                keys_for(ch)
        except (KeyError, ValueError):
            return "a character no key types"
        return None
    if kind == "rounds":
        done, _, rest = arg.partition(":")
        most, _, body = rest.partition(":")
        if not done or not most.isdigit() or int(most) < 1 or not body:
            return "not DONE:MOST:STEP;STEP"
        subs = body.split(";")
        if any(s.startswith("rounds:") for s in subs):
            return "a round holds no rounds"
        return next((f"{s!r}: {why}" for s in subs if (why := problem(s))), None)
    if kind == "desktop":
        return None if arg == "" or SECS.match(arg) else "not a number of seconds"
    if kind == "logged":
        text, _, secs = arg.rpartition(":")
        return None if arg and (not SECS.match(secs) or text) else "nothing to look for"
    if kind == "place":
        text, _, where = arg.rpartition(":")
        ok = not arg or text and re.fullmatch(r"-?\d+,-?\d+", where)
        return None if sep and ok else "not TEXT:X,Y"
    if kind in MOUSE:
        return None if arg in ("", "right") else "not a mouse button"
    if kind in PLAIN:
        return None if sep else "no argument"
    return f"unknown kind {kind!r}"


class PairSteps(unittest.TestCase):
    def test_a_step_of_a_pair_walk_is_read_after_the_machine_it_names(self):
        self.assertIsNone(problem("a:key:ctrl+n"))
        self.assertIsNone(problem("b:type:{LINK}"))
        self.assertIsNone(problem("b:restart"))
        self.assertIsNone(problem("a:grab:LINK:invitation: (\\S+):30"))
        self.assertEqual(problem("a:key:Ctrl N"), "not a key name")
        self.assertIn("a grab takes NAME:REGEX", problem("a:grab:link:(x)"))
        self.assertIn("keeps no group", problem("b:grab:LINK:x"))
        self.assertEqual(problem("c:key:ret"), "unknown kind 'c'")
        self.assertEqual(problem("restart"), "unknown kind 'restart'")


class StepsFiles(unittest.TestCase):
    def test_there_are_files(self):
        self.assertGreater(len(steps_files()), 5)

    def test_every_step_parses(self):
        for path in (path for path in steps_files() if MEDIA_SCENES not in path.parents):
            for i, s in enumerate(steps(path)):
                with self.subTest(file=path.name, step=i):
                    self.assertIsNone(problem(s), f"{path}: {s!r}")

    def test_the_desktop_is_unlocked_and_the_offer_dismissed(self):
        for path in steps_files():
            ss = steps(path)
            for i, s in enumerate(ss):
                if not s.startswith("until:name=desktop_shell"):
                    continue
                after = [x for x in ss[i + 1:i + 9] if not x.startswith(("shot:", "say:"))]
                with self.subTest(file=str(path.relative_to(ROOT))):
                    if after[1].startswith("desktop:"):
                        # The kept disk: the install set no passphrase, and
                        # the step fails if a lock screen is up all the same.
                        self.assertEqual(after[0].partition(":")[0], "wait", after)
                        continue
                    if after[0].startswith("then:[SHELL] lock passphrase: asked:"):
                        # An installed disk with none set asks for one: the
                        # same word twice, then kept on that disk.
                        kinds = [x.partition(":")[0] for x in after[:7]]
                        self.assertEqual(kinds, ["then", "type", "key", "wait", "type", "key", "then"], after)
                        self.assertEqual((after[1], after[2], after[5]), (after[4], "key:ret", "key:ret"))
                        self.assertTrue(after[6].startswith("then:[SHELL] lock passphrase: kept on disk:"), after)
                        continue
                    if after[3].startswith("then:[SHELL] lock screen: refused:"):
                        # A wrong passphrase first, refused with the screen up,
                        # then the right one lets the desktop in.
                        kinds = [x.partition(":")[0] for x in after[:7]]
                        self.assertEqual(kinds, ["then", "type", "key", "then", "type", "key", "then"], after)
                        self.assertTrue(after[0].startswith("then:[SHELL] lock screen up:"), after)
                        self.assertNotEqual(after[1], after[4], "the wrong one differs from the right one")
                        self.assertTrue(after[6].startswith("then:[SHELL] lock screen: unlocked:"), after)
                        continue
                    if after[1].startswith("typed:"):
                        # Typed at the pace of a person (nonos-media typist.py):
                        # the line carries its own Enter, between the same two lines.
                        self.assertTrue(after[0].startswith("then:[SHELL] lock screen up:"), after)
                        self.assertTrue(after[2].startswith("then:[SHELL] lock screen: unlocked:"), after)
                        self.assertEqual(after[3], "key:esc", "the install offer")
                        continue
                    kinds = [x.partition(":")[0] for x in after[:5]]
                    self.assertIn(kinds, (["wait", "type", "key", "wait", "key"],
                                          ["then", "type", "key", "then", "key"]), after)
                    self.assertEqual(after[2], "key:ret")
                    if kinds[0] == "then":
                        self.assertTrue(after[0].startswith("then:[SHELL] lock screen up:"), after)
                        self.assertTrue(after[3].startswith("then:[SHELL] lock screen: unlocked:"), after)
                    else:
                        self.assertGreaterEqual(float(after[3][5:]), 30, "the hash needs about 30 s")
                    self.assertEqual(after[4], "key:esc", "the install offer")

    def test_a_line_net_core_may_say_during_setup_is_waited_for_with_seen(self):
        """The lease and the no-card line come as soon as the stack starts,
        often while setup still runs: an until: after setup misses them."""
        early = ("[NET-CORE] lease ", "[NET-CORE] no network card started")
        files = steps_files() + [ROOT / "benchmarks/no-card/no-card.steps"]
        for path in files:
            ss = steps(path)
            setup = [i for i, s in enumerate(ss) if s.startswith("until:name=desktop_shell")]
            for s in ss[setup[0] + 1:] if setup else []:
                kind, _, arg = s.partition(":")
                if kind in ("until", "then", "after") and arg.startswith(early):
                    self.fail(f"{path.relative_to(ROOT)}: {s!r} after setup; use logged:")

    def test_the_shared_walk_waits_for_each_screen_in_order(self):
        """Where setup is walked by its lines, each screen is waited for in
        the order Setup says them (capsule_setup_wizard/src/server/
        screen_said.rs), none skipped or doubled. A walk that only proves
        setup is up again stops there: nothing but a picture follows."""
        names = ["keyboard", "time zone", "name", "host", "lock", "mode", "network", "route",
                 "privacy", "appearance", "qwen", "apps", "local software", "review"]
        walked = 0
        for path in steps_files():
            ss = steps(path)
            if "then:[SETUP] keyboard held:1800" not in ss:
                continue
            walked += 1
            said = [s for s in ss if s.startswith("then:[SETUP] screen ")]
            with self.subTest(file=str(path.relative_to(ROOT))):
                want = [f"then:[SETUP] screen {n} of 14: {names[n - 1]}:" for n in range(2, 15)]
                stops = said and all(s.startswith("shot:") for s in ss[ss.index(said[-1]) + 1:])
                self.assertEqual([s.rsplit(":", 1)[0] + ":" for s in said], want[:len(said)] if stops else want)
                for s in said:
                    self.assertGreaterEqual(int(s.rsplit(":", 1)[1]), 120, s)
        self.assertGreater(walked, 40)

    def test_an_app_the_desktop_opened_is_ended_in_process_manager(self):
        """The desktop starts the apps a name typed at the Terminal opens, and
        the Terminal ends only what it started (capsule_terminal/src/command/
        builtin/nox/kill_target_refused.rs): a row ends such an app as a
        person can, in Process Manager, found by name, Enter, then k twice."""
        ended = 0
        for path in steps_files():
            ss = steps(path)
            with self.subTest(file=str(path.relative_to(ROOT))):
                for s in ss:
                    _, _, name = s.partition("type:kill ")
                    self.assertFalse(s.startswith("type:kill ") and not name.isdigit(), s)
                for i, s in enumerate(ss):
                    if s != "key:ctrl+alt+esc" or not ss[i + 3:i + 4][0].startswith("type:/"):
                        continue
                    ended += 1
                    self.assertTrue(ss[i + 1].startswith("then:Processes: window open at:"), ss[i + 1])
                    self.assertEqual(ss[i + 4:i + 6], ["key:ret", "type:kk"], ss[i:i + 7])
                    self.assertTrue(ss[i + 6].startswith("until:[WIN-CLOSE] "), ss[i + 6])
                    self.assertEqual(ss[i + 7], "key:esc", "Process Manager closed after")
        self.assertGreater(ended, 10)

    def test_a_resumed_suite_waits_for_its_verdict(self):
        """A drive that types `NAME resume` ends waiting for the SUMMARY line,
        so a suite the Terminal never started fails the drive."""
        for path in steps_files():
            ss = steps(path)
            resumes = [i for i, s in enumerate(ss)
                       if s.startswith("type:") and s.endswith(" resume")
                       or s.startswith("rounds:") and " resume;" in s + ";"]
            if not resumes:
                continue
            with self.subTest(file=str(path.relative_to(ROOT))):
                rest = ss[resumes[-1] + 1:]
                self.assertTrue(any(s.startswith(("until:SUMMARY", "ends:SUMMARY")) for s in rest), path)

    def test_a_step_out_of_shape_is_caught(self):
        for bad in ("wait:soon", "key:Ctrl+C", "hold:ret", "jump:1", "until:", "then:", "click:middle", "type:\x01",
                    "rounds:SUMMARY:0:wait:1", "rounds::3:wait:1", "rounds:SUMMARY:3:",
                    "rounds:SUMMARY:3:wait:1;jump:1", "rounds:S:3:rounds:S:3:wait:1", "desktop:soon", "logged:",
                    "place:474,204", "place:[WIN-OPEN] x:474", "place"):
            self.assertIsNotNone(problem(bad), bad)


if __name__ == "__main__":
    unittest.main()

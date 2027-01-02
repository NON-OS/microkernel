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
"""A pair walk: the prelude walked on both machines, the body in order on
the machine each step names, a value grabbed from one machine's log since
its step before and typed on the other, and the first step that does not
happen named with its machine."""

import re
import sys
import tempfile
import time
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import pair  # noqa: E402

LINK = "simplex:/invitation#/?v=2-7&smp=smp%3A%2F%2Fabc"


class Clock:
    def __init__(self):
        self.now = 0.0

    def time(self):
        return self.now

    def sleep(self, secs):
        self.now += secs


class Machines:
    """Two machines whose serial logs are files; `take` logs each step it
    is given and, for a key step, what the machine says in answer."""

    def __init__(self, answers=None, fail=None):
        d = Path(tempfile.mkdtemp())
        self.serial = {s: d / f"{s}.log" for s in "ab"}
        for p in self.serial.values():
            p.write_text("")
        self.answers, self.fail, self.taken = answers or {}, fail, []

    def machines(self):
        return {s: (s, str(p)) for s, p in self.serial.items()}

    def take(self, q, step, out, serial):
        self.taken.append((q, step))
        if (q, step) == self.fail:
            return False
        if (q, step) in self.answers:
            with open(serial, "a") as f:
                f.write(self.answers[(q, step)] + "\n")
        return True


STEPS = ["until:desktop:60", "key:ret",
         "a:key:ctrl+n",
         "a:grab:LINK:\\[SIMPLEX\\] invitation: (\\S+):30",
         "b:type:{LINK}", "b:key:ret",
         "b:then:connected:60"]


class Parse(unittest.TestCase):
    def test_the_prelude_is_every_line_before_a_machine_is_named(self):
        prelude, body = pair.parse(STEPS)
        self.assertEqual(prelude, ("until:desktop:60", "key:ret"))
        self.assertEqual(body[0], ("a", "key:ctrl+n"))
        self.assertEqual(body[-1], ("b", "then:connected:60"))

    def test_a_walk_that_names_no_machine_or_goes_back_to_both_is_refused(self):
        with self.assertRaisesRegex(pair.PairError, "names a machine"):
            pair.parse(["key:ret"])
        with self.assertRaisesRegex(pair.PairError, "step 2"):
            pair.parse(["a:key:ret", "key:ret"])

    def test_a_grab_needs_a_name_in_capitals_and_a_group(self):
        for bad in ("a:grab:link:(x)", "a:grab:LINK:x", "a:grab:LINK:", "a:grab:LINK:(:9"):
            with self.assertRaises(pair.PairError, msg=bad):
                pair.parse([bad])
        name, pattern, secs = pair.grab_parts("grab:LINK:at (\\S+):45")
        self.assertEqual((name, pattern.pattern, secs), ("LINK", "at (\\S+)", 45.0))
        self.assertEqual(pair.grab_parts("grab:X:(a:b)")[1:], (re.compile("(a:b)"), pair.GRAB_WAIT_S))

    def test_a_name_nothing_grabbed_is_refused(self):
        self.assertEqual(pair.filled("type:{LINK}!", {"LINK": "x"}), "type:x!")
        with self.assertRaisesRegex(pair.PairError, "nothing grabbed LINK"):
            pair.filled("type:{LINK}", {})


class Walk(unittest.TestCase):
    def test_the_link_one_machine_shows_is_typed_on_the_other(self):
        m = Machines({("a", "key:ctrl+n"): f"[SIMPLEX] invitation: {LINK}",
                      ("b", "key:ret"): "connected"})
        ok, why = pair.walk(m.machines(), STEPS, {"a": "A", "b": "B"}, m.take, Clock())
        self.assertEqual((ok, why), (True, None))
        self.assertIn(("b", f"type:{LINK}"), m.taken)
        self.assertEqual(sorted(t for t in m.taken[:4]), [("a", "key:ret"), ("a", "until:desktop:60"),
                                                         ("b", "key:ret"), ("b", "until:desktop:60")])
        self.assertEqual([t for t in m.taken[4:]], [("a", "key:ctrl+n"), ("b", f"type:{LINK}"),
                                                    ("b", "key:ret"), ("b", "then:connected:60")])

    def test_a_grab_reads_only_its_own_machine(self):
        m = Machines({("b", "key:ret"): f"[SIMPLEX] invitation: {LINK}"})
        steps = ["b:key:ret", "a:grab:LINK:invitation: (\\S+):5", "b:type:{LINK}"]
        ok, why = pair.walk(m.machines(), ["wait:0"] + steps, {"a": "A", "b": "B"}, m.take, Clock())
        self.assertFalse(ok)
        self.assertEqual(why, "a: step 2: grab LINK: no line matched in 5 s")
        self.assertNotIn(("b", f"type:{LINK}"), m.taken)

    def test_a_grab_reads_from_its_machines_step_before(self):
        m = Machines({("a", "key:x"): "said: old", ("a", "key:y"): "said: new"})
        steps = ["wait:0", "a:key:x", "a:key:y", "a:grab:V:said: (\\S+):5", "b:type:{V}"]
        self.assertEqual(pair.walk(m.machines(), steps, {"a": "A", "b": "B"}, m.take, Clock()), (True, None))
        self.assertIn(("b", "type:new"), m.taken)
        self.assertNotIn(("b", "type:old"), m.taken)

    def test_a_line_still_being_printed_is_not_grabbed(self):
        log = Path(tempfile.mkdtemp()) / "a.log"
        log.write_text(f"[SIMPLEX] invitation: {LINK[:9]}")

        class Printing(Clock):
            def sleep(self, secs):
                super().sleep(secs)
                if self.now == secs:
                    with open(log, "a") as f:
                        f.write(LINK[9:] + "\n")

        self.assertEqual(pair.grab(str(log), 0, re.compile("invitation: (\\S+)"), 5, Printing()), LINK)
        log.write_text("invitation: cut")
        self.assertIsNone(pair.grab(str(log), 0, re.compile("invitation: (\\S+)"), 5, Clock()))

    def test_a_line_from_the_prelude_is_not_grabbed(self):
        m = Machines({("a", "key:ret"): "said: early"})
        ok, _ = pair.walk(m.machines(), ["key:ret", "a:grab:V:said: (\\S+):3", "b:type:{V}"],
                          {"a": "A", "b": "B"}, m.take, Clock())
        self.assertFalse(ok)

    def test_the_first_step_that_does_not_happen_is_named_and_ends_the_walk(self):
        m = Machines({("a", "key:ctrl+n"): f"[SIMPLEX] invitation: {LINK}"}, fail=("b", "key:ret"))
        ok, why = pair.walk(m.machines(), STEPS, {"a": "A", "b": "B"}, m.take, Clock())
        self.assertEqual((ok, why), (False, "b: prelude step 2 'key:ret' did not happen"))
        self.assertFalse(any(s == "key:ctrl+n" for _, s in m.taken))

    def test_a_body_step_that_does_not_happen_names_its_machine(self):
        m = Machines({("a", "key:ctrl+n"): f"[SIMPLEX] invitation: {LINK}"}, fail=("b", "then:connected:60"))
        ok, why = pair.walk(m.machines(), STEPS, {"a": "A", "b": "B"}, m.take, Clock())
        self.assertEqual((ok, why), (False, "b: step 5 'then:connected:60' did not happen"))

    def test_the_value_is_not_printed(self):
        import io
        from contextlib import redirect_stdout
        m = Machines({("a", "key:ctrl+n"): f"[SIMPLEX] invitation: {LINK}", ("b", "key:ret"): "connected"})
        said = io.StringIO()
        with redirect_stdout(said):
            pair.walk(m.machines(), STEPS, {"a": "A", "b": "B"}, m.take, Clock())
        self.assertNotIn(LINK, said.getvalue())
        self.assertIn(f"grab LINK: {len(LINK)} characters", said.getvalue())

    def test_what_is_given_is_known_from_the_prelude_on(self):
        m = Machines()
        ok, _ = pair.walk(m.machines(), ["type:{SMP}", "a:type:{SMP}"], {"a": "A", "b": "B"}, m.take, Clock(),
                          given={"SMP": "smp://k@10.0.2.102:5223"})
        self.assertTrue(ok)
        self.assertEqual(m.taken.count(("a", "type:smp://k@10.0.2.102:5223")), 2)
        self.assertEqual(m.taken.count(("b", "type:smp://k@10.0.2.102:5223")), 1)

    def test_the_prelude_walks_both_machines_at_once(self):
        started = []

        def take(q, step, out, serial):
            started.append(q)
            if step == "slow":
                time.sleep(0.3)
                return started.count("a") > 0 and started.count("b") > 0
            return True
        m = Machines()
        ok, _ = pair.walk(m.machines(), ["slow", "a:wait:0"], {"a": "A", "b": "B"}, take, Clock())
        self.assertTrue(ok)


class Restart(unittest.TestCase):
    """A machine started again on the disk it keeps (pair.walk restart)."""

    def test_a_restart_takes_the_machine_started_again_and_reads_its_log_from_the_start(self):
        m = Machines()
        again = Path(tempfile.mkdtemp()) / "b2.log"
        again.write_text("[SIMPLEX] chat: hello again\n")
        asked = []

        def restart(side):
            asked.append(side)
            return ("b2", str(again))
        steps = ["until:desktop:60", "b:key:ctrl+q", "b:restart", "b:grab:SAW:chat: (\\S+ \\S+):5", "b:type:{SAW}"]
        ok, why = pair.walk(m.machines(), steps, {"a": "A", "b": "B"}, m.take, Clock(), restart=restart)
        self.assertEqual((ok, why), (True, None))
        self.assertEqual(asked, ["b"])
        self.assertIn(("b2", "type:hello again"), m.taken, "the steps after it go to the machine started again")
        self.assertNotIn(("b", "type:hello again"), m.taken)

    def test_a_restart_that_cannot_be_says_why_by_name(self):
        m = Machines()
        ok, why = pair.walk(m.machines(), ["k", "a:restart"], {"a": "A", "b": "B"}, m.take, Clock(),
                            restart=lambda side: "it has not powered off in 120 s")
        self.assertEqual((ok, why), (False, "a: step 1: restart: it has not powered off in 120 s"))

    def test_a_walk_that_starts_no_machine_again_refuses_a_restart(self):
        m = Machines()
        ok, why = pair.walk(m.machines(), ["k", "b:restart"], {"a": "A", "b": "B"}, m.take, Clock())
        self.assertEqual((ok, why), (False, "b: step 1: restart: this walk starts no machine again"))


class Alone(unittest.TestCase):
    """A walk whose steps name machine a alone (pair.sides)."""

    def test_the_sides_are_those_the_body_names(self):
        self.assertEqual(pair.sides(STEPS), ("a", "b"))
        self.assertEqual(pair.sides(["until:desktop:60", "a:key:ret", "a:restart"]), ("a",))
        with self.assertRaises(pair.PairError):
            pair.sides(["until:desktop:60"])

    def test_a_walk_of_one_machine_walks_its_prelude_and_body_on_it_alone(self):
        m = Machines()
        alone = {"a": m.machines()["a"]}
        ok, why = pair.walk(alone, ["until:desktop:60", "a:key:ret"], {"a": "A"}, m.take, Clock())
        self.assertEqual((ok, why), (True, None))
        self.assertEqual(m.taken, [("a", "until:desktop:60"), ("a", "key:ret")])


class TheSimplexPairWalk(unittest.TestCase):
    """userland/capsule_simplex_ui/test/pair.steps, the two-machine row: it
    reads as a pair walk, its grab takes the link from the window's line,
    and every name it types is grabbed before or given by the rig."""

    STEPS = ROOT / "userland/capsule_simplex_ui/test/pair.steps"

    def steps(self):
        from nonos_test_image.rows import lines
        return lines(self.STEPS.read_text())

    def test_it_reads_as_a_pair_walk_with_both_sides(self):
        prelude, body = pair.parse(self.steps())
        self.assertIn("until:[TERM-OPEN] SimpleX opened:60", prelude)
        self.assertEqual({side for side, _ in body}, {"a", "b"})

    def test_its_grab_takes_the_link_and_nothing_after_it(self):
        _, body = pair.parse(self.steps())
        grabs = [s for _, s in body if s.startswith("grab:")]
        self.assertEqual(len(grabs), 1)
        name, pattern, _ = pair.grab_parts(grabs[0])
        self.assertEqual(name, "LINK")
        m = re.search(pattern, f"[SIMPLEX] invitation: {LINK}")
        self.assertEqual(m.group(1), LINK)
        self.assertIsNone(re.search(pattern, "[SIMPLEX] message received"))

    def test_every_name_is_grabbed_before_it_is_typed_or_given(self):
        _, body = pair.parse(self.steps())
        known = {"SMP"}
        for side, s in body:
            for used in pair.NAME.findall(s):
                self.assertIn(used, known, f"{side}:{s}")
            if s.startswith("grab:"):
                known.add(pair.grab_parts(s)[0])

    def test_both_take_the_rigs_server_before_the_link_is_made(self):
        _, body = pair.parse(self.steps())
        link = next(n for n, (_, s) in enumerate(body) if s == "key:ctrl+n")
        set_on = {side for side, s in body[:link] if s == "type:/server {SMP}"}
        self.assertEqual(set_on, {"a", "b"})

    def test_what_one_side_does_the_other_sees(self):
        _, body = pair.parse(self.steps())
        sent = [(n, side) for n, (side, s) in enumerate(body) if s.startswith("then:[SIMPLEX] message sent")]
        self.assertGreaterEqual(len(sent), 2)
        for n, side in sent:
            seen = next(((o, s) for o, s in body[n + 1:] if s.startswith("then:[SIMPLEX] message received")), None)
            self.assertIsNotNone(seen)
            self.assertNotEqual(seen[0], side, "received on the side that sent it")
        deleter = next(side for side, s in body if s == "key:delete")
        gone = [side for side, s in body if s.startswith("then:[SIMPLEX] message deleted by contact")]
        self.assertEqual(len(gone), 1)
        self.assertNotEqual(gone[0], deleter)
        self.assertEqual({side for side, s in body if s.startswith("then:[SIMPLEX] contact joined")}, {"a", "b"})

    def test_its_window_lines_carry_no_text_it_typed(self):
        _, body = pair.parse(self.steps())
        typed = [s[len("type:"):] for _, s in body if s.startswith("type:") and "{" not in s]
        waited = [s for _, s in body if s.startswith(("then:", "until:"))]
        for t in typed:
            for w in waited:
                self.assertNotIn(t, w)


LOCAL = "then:[SETUP] screen 13 of 14: local software:300"
ALLOW = [LOCAL, "key:down", "wait:2", "key:ret"]
ASKED = "[SETUP] kept from an earlier boot; the consent kept no longer holds, asking"
GIVEN = "then:[SETUP] consent given again and kept on this disk:120"


def walk_of(rel):
    from nonos_test_image.rows import lines
    return list(lines((ROOT / rel).read_text()))


def at(steps, wanted, start=0):
    return next(n for n in range(start, len(steps)) if steps[n] == wanted)


class TheSimplexWalksGiveSetupsConsent(unittest.TestCase):
    """The core is software installed here: every SimpleX walk that installs
    it switches setup's "Also software installed here" on, one row down,
    as a person does; a disk the stick wrote asks again at its first start
    and is answered the same way; and the one walk of the refusal leaves
    it as it stands and holds that no second install begins."""

    def test_each_walk_from_the_stick_switches_it_on(self):
        for rel, side in [("userland/capsule_linux/test/simplex-stick.steps", ""),
                          ("userland/capsule_simplex_ui/test/pair.steps", ""),
                          ("userland/capsule_simplex_ui/test/pair-kept.steps", "a:")]:
            steps = walk_of(rel)
            n = at(steps, side + LOCAL)
            self.assertEqual(steps[n:n + 4], [side + s for s in ALLOW], rel)

    def test_each_kept_disk_answers_the_ask_again_before_its_desktop(self):
        for rel, side in [("tools/nonos_test_image/kept/first-hour.steps", ""),
                          ("userland/capsule_simplex_ui/test/pair-kept.steps", "b:"),
                          ("userland/capsule_simplex_ui/test/pair-kept-both.steps", "a:"),
                          ("userland/capsule_simplex_ui/test/pair-kept-both.steps", "b:")]:
            steps = walk_of(rel)
            asked = next(n for n, s in enumerate(steps) if s.startswith(side) and ASKED in s)
            down = at(steps, side + "key:down", asked)
            self.assertEqual(steps[down:down + 3], [side + "key:down", side + "wait:2", side + "key:ret"], rel)
            self.assertEqual(steps[down + 3], side + GIVEN, rel)
            first_desktop = next(n for n, s in enumerate(steps) if s.startswith(side)
                                 and ("desktop_shell" in s or "lock passphrase: asked" in s))
            self.assertGreater(first_desktop, down + 3, rel)

    def test_the_refusal_walk_leaves_it_and_no_second_install_begins(self):
        steps = walk_of("userland/capsule_linux/test/simplex-stick-refused.steps")
        n = at(steps, LOCAL)
        self.assertEqual(steps[n + 1], "key:ret")
        self.assertNotIn("key:down", steps[n + 1:n + 3])
        stick = walk_of("userland/capsule_linux/test/simplex-stick.steps")
        opened = "until:[TERM-OPEN] SimpleX opened:60"
        same = stick[:at(stick, opened) + 1]
        same[at(same, LOCAL):at(same, LOCAL) + 4] = [LOCAL, "key:ret"]
        self.assertEqual(steps[:len(same)], same, "simplex-stick's walk but for that step")
        said = steps.index("logged:[SIMPLEX] stopped: setup runs only NONOS software:120")
        self.assertLess(steps.index("logged:so the install stops here; nothing of it is written:900"), said)
        quiet = [s for s in steps[said:] if s.startswith("none:")]
        self.assertEqual(quiet, ["none:[LINUX] installing:60"])


class TheKeptChatWalk(unittest.TestCase):
    """userland/capsule_simplex_ui/test/pair-kept.steps: b keeps its chats,
    reads a message, powers off, starts again on its disk and finds them
    kept, and the contact made before still brings a message in."""

    STEPS = "userland/capsule_simplex_ui/test/pair-kept.steps"

    def body(self):
        prelude, body = pair.parse(walk_of(self.STEPS))
        self.assertEqual(prelude, (), "each machine starts its own way")
        return list(body)

    def test_only_b_starts_again_once_after_it_powered_off(self):
        body = self.body()
        again = [n for n, (side, s) in enumerate(body) if s == "restart"]
        self.assertEqual(len(again), 1)
        n = again[0]
        self.assertEqual(body[n][0], "b")
        self.assertEqual(body[n - 1], ("b", "then:[POWER] leave::300"))
        self.assertIn(("b", "key:power"), body[:n])

    def test_b_keeps_its_chats_before_it_powers_off(self):
        body = self.body()
        off = body.index(("b", "key:power"))
        keep = body.index(("b", "type:/keep"))
        self.assertLess(keep, off)
        before = [s for side, s in body[keep:off] if side == "b"]
        self.assertIn("then:[SIMPLEX] chats kept:120", before)
        self.assertIn("then:[SIMPLEX] chats saved:300", before)
        self.assertIn("then:[SIMPLEX] message received:600", before)

    def test_after_the_restart_the_chats_are_found_kept_and_a_message_comes_in(self):
        body = self.body()
        n = body.index(("b", "restart"))
        after = [s for side, s in body[n:] if side == "b"]
        kept, ready = after.index("then:[SIMPLEX] chats kept:600"), after.index("then:[SIMPLEX] core ready:900")
        self.assertLess(kept, ready, "its chats are found before the core is up")
        self.assertIn("then:[SIMPLEX] chats saved:120", after)
        self.assertNotIn("type:/keep", after, "kept from the start before, not kept again")
        self.assertFalse(any("lock passphrase: asked" in s for s in after), "the passphrase is the one kept")
        sent = [i for i, (side, s) in enumerate(body[n:]) if (side, s) == ("a", "then:[SIMPLEX] message sent:120")]
        self.assertEqual(len(sent), 1)
        self.assertEqual(body[n + sent[0] + 1], ("b", "then:[SIMPLEX] message received:900"))

    def test_its_row_keeps_b(self):
        sys.path.insert(0, str(ROOT / "tools"))
        from nonos_test_image import pairs
        rows = {p.id: p for p in pairs.load((ROOT / pairs.REGISTRY).read_text())}
        self.assertEqual(rows["simplex-kept-chat"].steps, self.STEPS)
        self.assertEqual(rows["simplex-kept-chat"].kept, ("b",))


class TheCoresFirstStartIsGivenAName(unittest.TestCase):
    """A core with no profile ends without listening, so the window asks for
    a name: every walk that installs it waits for that line, types a name
    and Enter, and only then for the core ready; a start on a kept home has
    a profile and is asked for none."""

    WALKS = ["userland/capsule_linux/test/simplex-stick.steps",
             "userland/capsule_simplex_ui/test/pair.steps",
             "userland/capsule_simplex_ui/test/pair-kept.steps",
             "userland/capsule_simplex_ui/test/pair-kept-both.steps",
             "tools/nonos_test_image/kept/first-hour.steps"]

    def test_each_install_is_followed_by_the_name_and_then_the_core(self):
        for rel in self.WALKS:
            steps = walk_of(rel)
            installs = [n for n, s in enumerate(steps) if s.endswith("then:[LINUX] installed:900")]
            self.assertTrue(installs, rel)
            for n in installs:
                side = steps[n][:-len("then:[LINUX] installed:900")]
                mine = [s[len(side):] for s in steps[n + 1:] if s.startswith(side) and
                        (side or not pair.SIDE.match(s))][:4]
                self.assertEqual(mine[0], "then:[SIMPLEX] name asked:600", f"{rel}:{n}")
                self.assertTrue(mine[1].startswith("type:") and len(mine[1]) > len("type:"), f"{rel}:{n}")
                self.assertEqual(mine[2:], ["key:ret", "then:[SIMPLEX] core ready:900"], f"{rel}:{n}")

    def test_the_core_ready_is_never_awaited_before_its_name_on_a_first_start(self):
        for rel in self.WALKS:
            steps = walk_of(rel)
            for side in ("", "a:", "b:"):
                mine = [s[len(side):] for s in steps if s.startswith(side) and (side or not pair.SIDE.match(s))]
                if "restart" in mine:
                    mine = mine[:mine.index("restart")]
                ready = [i for i, s in enumerate(mine) if s.startswith("then:[SIMPLEX] core ready")]
                asked = [i for i, s in enumerate(mine) if s.startswith("then:[SIMPLEX] name asked")]
                if ready:
                    self.assertTrue(asked and asked[0] < ready[0], f"{rel} {side or 'prelude'}")

    def test_a_start_on_a_kept_home_is_asked_no_name(self):
        steps = walk_of("userland/capsule_simplex_ui/test/pair-kept.steps")
        after = steps[steps.index("b:restart"):]
        self.assertFalse([s for s in after if "name asked" in s])


class TheChatKeptOnBothSides(unittest.TestCase):
    """userland/capsule_simplex_ui/test/pair-kept-both.steps, the walk to be
    filmed: a message each way, both machines powered off and started again
    on the homes they keep, the chat found there, and a message each way
    again over the contact made before."""

    STEPS = "userland/capsule_simplex_ui/test/pair-kept-both.steps"

    def body(self):
        prelude, body = pair.parse(walk_of(self.STEPS))
        self.assertEqual(prelude, ())
        return list(body)

    def messages(self, body):
        """(sender, receiver) of each message, in order."""
        out = []
        for n, (side, s) in enumerate(body):
            if s == "then:[SIMPLEX] message sent:120":
                got = next(o for o, t in body[n + 1:] if t.startswith("then:[SIMPLEX] message received"))
                out.append((side, got))
        return out

    def test_each_side_keeps_then_powers_off_and_starts_again_once(self):
        body = self.body()
        for side in "ab":
            mine = [s for o, s in body if o == side]
            self.assertEqual(mine.count("restart"), 1, side)
            n = mine.index("restart")
            self.assertEqual(mine[n - 1], "then:[POWER] leave::300", side)
            self.assertLess(mine.index("type:/keep"), mine.index("key:power"), side)
            after = mine[n:]
            self.assertLess(after.index("then:[SIMPLEX] chats kept:600"),
                            after.index("then:[SIMPLEX] core ready:900"), side)
            self.assertFalse([s for s in after if "name asked" in s or s == "type:/keep"], side)

    def test_a_message_goes_each_way_before_and_after_both_start_again(self):
        body = self.body()
        last_restart = max(n for n, (_, s) in enumerate(body) if s == "restart")
        first_off = min(n for n, (_, s) in enumerate(body) if s == "key:power")
        before, after = self.messages(body[:first_off]), self.messages(body[last_restart:])
        self.assertEqual(before, [("a", "b"), ("b", "a")])
        self.assertEqual(after, [("a", "b"), ("b", "a")])

    def test_it_is_typed_into_the_real_window_and_captioned_for_its_film(self):
        body = self.body()
        typed = [s for _, s in body if s.startswith("type:hello") or s.startswith("type:again")]
        self.assertEqual(len(typed), 4)
        self.assertTrue([s for side, s in body if side == "a" and s.startswith("say:")])
        self.assertEqual(body[-1], ("a", "say:"), "the caption is cleared at the end")

    def test_its_row_keeps_both_and_its_job_walks_it(self):
        from nonos_test_image import pairs
        rows = {p.id: p for p in pairs.load((ROOT / pairs.REGISTRY).read_text())}
        self.assertEqual(rows["simplex-kept-both"].steps, self.STEPS)
        self.assertEqual(rows["simplex-kept-both"].kept, ("a", "b"))


if __name__ == "__main__":
    unittest.main()

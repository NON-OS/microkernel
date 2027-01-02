# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The wallet-fork row without an image or a node: every case has steps or
a reason, every step is one nonos_drive takes, each proof judged on what a
machine would leave, the backup held by the restore after it, the node put
back before a case is judged, a step that does not happen failing its own
case only, and the row red by name when no public node serves the fork.

    python3 -I tools/wallet_e2e/test_row.py"""

import io
import os
import re
import sys
import tempfile
import unittest
from contextlib import redirect_stdout, redirect_stderr
from pathlib import Path
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cases  # noqa: E402
import row  # noqa: E402
import row_node  # noqa: E402
import row_steps as rs  # noqa: E402

# The kinds tools/nonos_drive/step.py takes, and the keys these steps name.
KINDS = {"within", "then", "rounds", "upto", "ends", "after", "until", "desktop", "logged",
         "none", "wait", "pause", "say", "shot", "key", "hold", "type"}
KEYS = {"tab", "ret", "esc", "left", "pgdn", "f6", "r", "power", "ctrl", "alt", "shift", "t", "v",
        "grave_accent", "backspace"}
CREATED = "0x" + "12" * 20


class Relay:
    up, delay = True, 0.0


class Machine:
    """Takes steps as a machine would, and leaves what the wallet would:
    the accounts read, the clipboard printed, the payments on the fork."""

    def __init__(self, heard, fail_at=None):
        self.heard, self.fail_at, self.text, self.taken = heard, fail_at, "", []
        self.sent, self.block, self.case = [], 100, None

    def __call__(self, steps):
        for s in steps:
            self.taken.append(s)
            # A call of the pool is reviewed once its job is done.
            if s.startswith(("then:job pool deposit: done", "then:job pool prove: done")):
                self.heard.answered()
                self.heard.sent.append("0xc0")
            if s.startswith("shot:case-"):
                self.case = int(s[len("shot:case-"):])
                if self.case == self.fail_at:
                    return False, self.text
        return True, self.text

    def read(self, case):
        reads = {1: [CREATED], 3: [CREATED], 4: [rs.DEPOSIT], 6: [rs.DEPOSIT],
                 10: [rs.DEPOSIT], 15: [rs.SECOND_SETTLE]}
        self.heard.reads.extend(reads.get(case, []))

    def leave(self, case, w):
        if case == 3:
            self.text += "[shield 9 ms] job pool sync: starting\n[shield 10 ms] job pool sync: done\n"
        if case == 5:
            self.text += f"[ROW-CLIP] nox1qqqqqqqq 2004\n[ROW-CLIP] {rs.DEPOSIT} 42\n"


def mined(machine):
    def sent_from(port, account, since):
        return [t for b, t in machine.sent if b > since and account == rs.DEPOSIT]
    return sent_from


class Steps(unittest.TestCase):
    def test_every_case_has_steps_or_a_reason(self):
        for c in cases.CASES:
            step = rs.STEPS[c["case"]]
            self.assertTrue(step.get("steps") and step.get("proof")
                            or step.get("not_here"), c["case"])
        self.assertEqual(set(rs.STEPS), {c["case"] for c in cases.CASES})

    def test_every_step_is_one_the_drive_takes(self):
        every = rs.FIRST + rs.OFF + rs.AGAIN + rs.clip()
        for step in rs.STEPS.values():
            every += step.get("steps", [])
        for s in every:
            if s in (rs.MARK, rs.RESTART, rs.READ, rs.QUIET, rs.STILL, rs.LOOKED, rs.OWN, rs.REVIEWED[0],
                     rs.CONFIRMED[0], rs.SETTLED[0]):
                continue
            kind, _, arg = s.partition(":")
            self.assertIn(kind, KINDS, s)
            if kind in ("key", "hold"):
                names = arg.rpartition(":")[0] if kind == "hold" else arg
                self.assertTrue(set(names.split("+")) <= KEYS, s)
            if kind == "hold":
                self.assertGreater(int(arg.rpartition(":")[2]), 1500, "past the 1.5 s of send/hold.rs")

    def test_the_words_case_reads_the_settle_account_by_a_look_on_the_dev_chain(self):
        steps = rs.STEPS["restore from the words, same addresses on both sides"]["steps"]
        self.assertEqual(steps[-len(rs.LOOK):], rs.LOOK, "after the dev chain is picked")
        self.assertEqual(rs.LOOK[-2:], [rs.LOOKED, rs.STILL], "and it ends before the next case")
        w = row.Walk(row_node.Heard())
        w.marks = [(0, 0), (0, 0), (1, 0)]
        w.heard.reads[:] = [rs.DEPOSIT]
        self.assertIn(rs.SETTLE, rs.proof_words(w, (0, 0), 0, "")[1], "still asked for")

    def test_a_restart_comes_only_first(self):
        for name, step in rs.STEPS.items():
            self.assertNotIn(rs.RESTART, step.get("steps", [])[1:], name)

    def test_the_presses_count_from_the_first(self):
        self.assertEqual(rs.press(2), ["key:tab"] * 3 + ["key:ret", "wait:3"])
        self.assertEqual(rs.last(1)[:3], ["key:tab", "key:left", "key:left"])

    def test_the_steps_of_the_row_cut_a_case(self):
        self.assertEqual(row.segments([rs.MARK, "a", rs.MARK, rs.QUIET, "b"]),
                         [([], rs.MARK), (["a"], rs.MARK), ([], rs.QUIET), (["b"], None)])
        self.assertEqual(row.segments([rs.RESTART, "a"]), [([rs.RESTART, "a"], None)],
                         "a restart is the drive's")

    def test_the_keys_the_screens_are_played_with_are_these(self):
        kept = Path(rs.__file__).with_name("row_keys.txt").read_text()
        self.assertEqual(kept, rs.keys_text(),
                         "python3 tools/wallet_e2e/row_steps.py > tools/wallet_e2e/row_keys.txt")


class Waits(unittest.TestCase):
    def test_a_read_counts_only_past_the_mark(self):
        w, slept = row.Walk(row_node.Heard()), []
        w.heard.reads.append(CREATED)
        self.assertFalse(row.was_read(w, 1, 3, slept.append))
        self.assertEqual(slept, [1, 1, 1])
        self.assertTrue(row.was_read(w, 0, 3, slept.append))

    def test_a_review_counts_once_its_answer_went_back_past_the_mark(self):
        w, slept = row.Walk(row_node.Heard()), []
        w.heard.answered()
        self.assertFalse(row.reviewed(w, 1, 3, slept.append))
        self.assertEqual(slept, [1, 1, 1])
        self.assertTrue(row.reviewed(w, 0, 3, slept.append))

    def test_a_payment_is_buried_once_the_node_mined_it(self):
        w, slept, asked, pool = row.Walk(row_node.Heard()), [], [], ["0x1", "0x1", "0x0"]

        def rpc(method, *params, port):
            asked.append(method)
            return {"pending": pool.pop(0), "queued": "0x0"} if method == "txpool_status" else None
        with mock.patch.object(row.image, "rpc", rpc):
            self.assertFalse(row.buried(w, 3, slept.append))
            self.assertEqual(asked, [], "nothing was sent, so nothing is mined")
            w.heard.sent.append("0x01")
            slept.clear()
            self.assertTrue(row.buried(w, 9, slept.append))
            self.assertEqual(slept, [1, 1], "it waits for the node to mine it")
            self.assertEqual(asked.count("evm_mine"), row.DEEP)
            self.assertFalse(row.buried(w, 2, slept.append), "the same one is not buried twice")
        self.assertEqual(asked.count("evm_mine"), row.DEEP)

    def test_every_payment_before_is_made_final_once_the_node_holds_none(self):
        w, slept, asked, pool = row.Walk(row_node.Heard()), [], [], ["0x1", "0x0"]

        def rpc(method, *params, port):
            asked.append(method)
            return {"pending": pool.pop(0), "queued": "0x0"} if method == "txpool_status" else None
        with mock.patch.object(row.image, "rpc", rpc):
            self.assertFalse(row.deep(w, 1, slept.append), "a payment still waits for its block")
            self.assertNotIn("evm_mine", asked)
            self.assertTrue(row.deep(w, 9, slept.append), "no payment of this case is asked for")
        self.assertEqual(asked.count("evm_mine"), row.DEEP)

    def test_the_first_wallet_is_removed_once_its_payments_are_final(self):
        steps = rs.STEPS["the second wallet receives it"]["steps"]
        self.assertLess(steps.index("row:deep:300"), steps.index(f"type:{rs.WORDS}"))

    def test_the_blocks_mined_are_those_the_wallet_counts(self):
        rule = (row.ROOT / "userland/capsule_wallet_nonos/src/wallet/send/sent.rs").read_text()
        self.assertIn(f"pub const CONFIRMATIONS: u64 = {row.DEEP};", rule)

    def test_each_pool_call_is_buried_before_the_reading_after_it(self):
        for name in ("deposit into the pool", "withdraw", "the second wallet receives it",
                     "private send to a second wallet, from the settle account"):
            steps = rs.STEPS[name]["steps"]
            after = [i for i, s in enumerate(steps) if s == "then:job pool sync: starting:600"]
            self.assertTrue(after, name)
            for i in after:
                self.assertEqual(steps[i - 1], "row:buried:300", name)

    def test_each_hold_of_a_pool_call_waits_for_its_review(self):
        for name in ("deposit into the pool", "withdraw", "the second wallet receives it",
                     "private send to a second wallet, from the settle account"):
            steps = rs.STEPS[name]["steps"]
            # A removal is held with its button focused, and reviews nothing.
            holds = [i for i, s in enumerate(steps)
                     if s.startswith("hold:") and steps[i - 2] != "key:left"]
            self.assertTrue(holds, name)
            for i in holds:
                before = steps[:i]
                at = len(before) - before[::-1].index(rs.REVIEWED[0]) - 1
                self.assertTrue(before[at - 1].startswith("then:job pool "), name)
                self.assertEqual(before[at + 1], "wait:30", "the code of the pool is read in first")
                start = len(before) - before[::-1].index(rs.MARK) - 1
                self.assertLess(start, at, "the mark comes before the press that asks")
                self.assertIn("key:ret", before[start:at], name)
                self.assertNotIn("hold:ret:2500", before[start:at], "one hold to each review")

    def test_the_shield_is_quiet_once_no_job_follows_the_last(self):
        sync = "[shield 1 ms] job pool sync: starting\n[shield 2 ms] job pool sync: done\n"
        owed = "[shield 3 ms] job pool owed: starting\n"
        logs = [sync] * 5 + [sync + owed] * 5 + [sync + owed + "[shield 4 ms] job pool owed: failed\n"] * 90
        asked = []

        def drive(steps):
            asked.append(steps)
            return True, logs[len(asked) - 1]
        self.assertTrue(row.quiet(drive, 100, lambda s: None))
        self.assertEqual(len(asked), 10 + row.QUIET_S + 1, "the job that followed is waited for")
        self.assertFalse(row.quiet(lambda s: (True, sync + owed), 50, lambda s: None))

    def test_a_look_has_ended_once_no_further_account_is_read(self):
        w, slept = row.Walk(row_node.Heard()), []

        def rest(secs):
            slept.append(secs)
            if len(slept) < 200:
                one = len(slept) if len(slept) <= 20 else 1
                w.heard.call({"method": "eth_getBalance", "params": [f"0x{one:040x}", "latest"]})
        self.assertFalse(row.still(w, 50, rest))
        slept.clear()
        w.heard = row_node.Heard()
        self.assertTrue(row.still(w, 190, rest), "its own account read again is no look")
        self.assertEqual(len(slept), 20 + row.STILL_S + 1)

        def paced(secs):
            slept.append(secs)
            if len(slept) % 10 == 0 and len(slept) <= 200:
                one = len(slept) // 10
                w.heard.call({"method": "eth_getBalance", "params": [f"0x{one:040x}", "latest"]})
        slept.clear()
        self.assertTrue(row.still(w, 300, paced))
        self.assertEqual(len(slept), 200 + row.STILL_S + 1, "the same accounts looked at once more")

    def test_the_look_is_pressed_only_while_the_settle_account_is_unread(self):
        w, pressed, slept = row.Walk(row_node.Heard()), [], []
        w.heard.reads[:] = [rs.SETTLE]

        def drive(steps):
            pressed.append((len(slept), steps))
            return True, ""

        def rest(secs):
            slept.append(secs)
            if len(slept) == 20:
                w.heard.reads.append(CREATED)
            if len(slept) == 200:
                w.heard.reads.append(rs.SETTLE)
        self.assertFalse(row.looked(w, drive, 1, 50, rest), "one read before the mark is not it")
        self.assertEqual(pressed, [], "a look under way is let be")
        slept.clear()
        w.heard.reads[:] = [rs.SETTLE]
        self.assertTrue(row.looked(w, drive, 1, 900, rest))
        self.assertEqual(len(slept), 200)
        self.assertEqual(pressed, [(20 + 1 + row.STILL_S, rs.last()), (20 + 2 + 2 * row.STILL_S, rs.last())])
        pressed.clear()
        self.assertTrue(row.looked(w, drive, 1, 900, rest))
        self.assertEqual(pressed, [], "it was read: nothing is pressed")
        w.heard.reads[:] = []
        w.heard.owes(1)
        self.assertFalse(row.looked(w, drive, 0, 150, lambda s: None))
        self.assertEqual(pressed, [], "an answer is owed, so the look is not over")

    def test_a_look_goes_on_while_the_node_owes_an_answer(self):
        w, slept = row.Walk(row_node.Heard()), []
        w.heard.owes(1)

        def rest(secs):
            slept.append(secs)
            if len(slept) == 150:
                w.heard.owes(-1)
        self.assertFalse(row.still(w, 120, rest))
        slept.clear()
        self.assertTrue(row.still(w, 300, rest))
        self.assertEqual(len(slept), 150 + row.STILL_S)

    def test_the_restored_wallet_is_waited_for_by_its_own_account(self):
        steps = rs.STEPS["wipe, then restore from the backup file"]["steps"]
        self.assertEqual(steps[-1], rs.OWN)
        w, slept = row.Walk(row_node.Heard()), []
        w.created = CREATED
        w.heard.reads[:] = [CREATED]

        def rest(secs):
            slept.append(secs)
            w.heard.reads.append(CREATED if len(slept) == 9 else "0x" + "22" * 20)
        self.assertFalse(row.again(w, 1, 5, rest), "another account is not it")
        slept.clear()
        self.assertTrue(row.again(w, 1, 20, rest))
        self.assertEqual(len(slept), 9)

    def test_a_long_wait_keeps_the_desktop_awake(self):
        keys = []

        def drive(steps):
            keys.extend(steps)
            return True, "[shield 1 ms] job pool sync: starting\n"
        with mock.patch.object(row.time, "sleep", lambda s: None):
            rest = row.Awake(drive)
            self.assertFalse(row.quiet(drive, row.KEEP_AWAKE_S - 1, rest))
            self.assertEqual(keys, [], "a short wait sends nothing")
            self.assertFalse(row.was_read(row.Walk(row_node.Heard()), 0, 1, rest))
            self.assertEqual(keys, ["key:shift"], "one wait goes on from the last")

    def test_every_wait_of_a_case_keeps_the_desktop_awake(self):
        sent = []

        def drive(steps):
            sent.extend(steps)
            return True, "[shield 1 ms] job pool sync: starting\n"
        w = row.Walk(row_node.Heard())
        for own in ("row:quiet:300", "row:read:300", "row:review:300", "row:buried:300",
                    "row:deep:300"):
            sent.clear()
            with mock.patch.object(row.time, "sleep", lambda s: None), \
                    mock.patch.object(row.image, "rpc", lambda *a, port: {"pending": "0x1"}), \
                    mock.patch.object(row_node, "head", lambda port: 0):
                row.one_case(1, "one", {"steps": [own]}, w, drive)
            self.assertEqual(sent.count("key:shift"), 2, own)

    def test_a_receipt_not_there_yet_is_asked_for_less_and_less(self):
        asked, slept = [], []
        with mock.patch.object(row_node, "rpc", lambda *a: asked.append(a)):
            self.assertEqual(row_node.mined(1, "0x1", 60, slept.append), {})
        self.assertEqual(slept, [1, 2, 4, 8, 15, 15, 15])
        with mock.patch.object(row_node, "rpc", lambda *a: {"status": "0x1"}):
            self.assertEqual(row_node.mined(1, "0x1", 60, slept.append), {"status": "0x1"})


class Walking(unittest.TestCase):
    def walk(self, fail_at=None, sent=()):
        heard = row_node.Heard()
        m = Machine(heard, fail_at)
        m.sent = list(sent)
        relay = Relay()
        w = row.Walk(heard, relay)
        order = []

        def drive(steps):
            done, text = m(steps)
            if "key:r" in steps:
                m.read(int(order[-1][:2]))
            # The look for further accounts reads the settle account.
            if steps == rs.last() and order[-1].startswith("04"):
                heard.reads.append(rs.SETTLE)
            if steps and steps[-1].startswith("shot:case-"):
                m.leave(m.case, w)
            return done, m.text

        rpc_calls = []
        with tempfile.TemporaryDirectory() as out, \
                mock.patch.object(row_node, "head", lambda port: m.block), \
                mock.patch.object(row_node, "sent_from", mined(m)), \
                mock.patch.object(row.time, "sleep", lambda s: None), \
                mock.patch.object(row.image, "rpc", lambda *a, **k: rpc_calls.append(a[0]) or (
                    {"eth_getTransactionReceipt": {"status": "0x1"},
                     "txpool_status": {"pending": "0x0", "queued": "0x0"}}.get(a[0], "0x1"))):
            lines = row.walk(w, drive, Path(out), say=order.append)
            md = (Path(out) / "results.md").read_text()
        return lines, md, relay, rpc_calls, m

    def verdicts(self, lines):
        return {l[8:].partition(" (")[0]: l[:7].strip() for l in lines}

    def test_a_walk_with_no_payments_fails_the_payments_and_passes_the_rest(self):
        lines, md, relay, calls, _ = self.walk()
        v = self.verdicts(lines)
        self.assertEqual(len(lines), len(cases.CASES))
        for name in ("create a wallet, 24 words with the LONEWOLF tag",
                     "save an encrypted backup of the words",
                     "wipe, then restore from the backup file",
                     "restore from the words, same addresses on both sides",
                     "receive on both sides", "Activity on both sides after a restart", "node down"):
            self.assertEqual(v[name], "PASS", name)
        self.assertEqual(v["send ETH, NOX and USDC"], "FAIL")
        self.assertEqual(v["slow node"], "FAIL")
        said = {name: [l for l in lines if name in l][0] for name in v}
        self.assertEqual(v["deposit into the pool"], "FAIL")
        self.assertIn("0 deposits from", said["deposit into the pool"])
        self.assertEqual(v["withdraw"], "FAIL")
        self.assertIn(f"0 settles from {rs.SETTLE}", said["withdraw"])
        for name in ("private send to a second wallet, from the settle account",
                     "the second wallet receives it"):
            self.assertEqual(v[name], "FAIL")
            self.assertIn("0 settles from", said[name])
        self.assertEqual(v["two nodes that disagree"], "NOT RUN")
        self.assertTrue(relay.up and relay.delay == 0.0, "the node put back after each case")
        self.assertIn("evm_setAutomine", calls)
        self.assertIn("| receive on both sides | PASS |", md)

    def test_the_payments_on_the_fork_pass_their_cases(self):
        nox = rs.transfer(row_node.NOX, rs.PAYEE, 10**18)
        usdc = rs.transfer(row_node.USDC, rs.PAYEE, 10**6)
        sent = [(101, (rs.PAYEE, 10**16, "0x", True, 0)), (101, (nox[0], 0, nox[1], True, 1)),
                (101, (usdc[0], 0, usdc[1], True, 2))]
        heard = row_node.Heard()
        w = row.Walk(heard, Relay())
        m = Machine(heard)
        m.sent = sent
        with mock.patch.object(row_node, "sent_from", mined(m)):
            self.assertEqual(rs.proof_send(w, (0, 0), 100, "")[0], "PASS")
            m.sent = sent[:2]
            verdict, why = rs.proof_send(w, (0, 0), 100, "")
            self.assertEqual(verdict, "FAIL")
            self.assertIn("USDC", why)
            m.sent = [(101, (rs.PAYEE, 10**15, "0x", True, 4)), (102, (rs.PAYEE, 10**15, "0x", True, 5))]
            self.assertEqual(rs.proof_stuck(w, (0, 0), 100, "")[0], "PASS")
            m.sent = m.sent + [(103, (rs.PAYEE, 10**15, "0x", True, 6))]
            self.assertEqual(rs.proof_stuck(w, (0, 0), 100, "")[0], "FAIL")
            # What the relay carried in the case is said with a payment short.
            heard.sent[:] = ["0xaa", "0xc3038080", "0xc3048080"]
            m.sent = [(101, (rs.PAYEE, 10**15, "0x", True, 3))]
            verdict, why = rs.proof_stuck(w, (0, 1, 0), 100, "")
            self.assertEqual(verdict, "FAIL")
            self.assertIn("the relay carried 2 to the node, nonces [3, 4]", why)
            m.sent = []
            self.assertIn("the relay carried 3 to the node", rs.proof_slow(w, (0, 0, 0), 100, "")[1])

    def test_a_step_that_did_not_happen_fails_its_case_and_the_walk_goes_on(self):
        lines, _, _, _, m = self.walk(fail_at=3)
        v = self.verdicts(lines)
        self.assertEqual(v["wipe, then restore from the backup file"], "FAIL")
        self.assertEqual(v["save an encrypted backup of the words"], "FAIL",
                         "the backup is held by the restore after it")
        self.assertEqual(len(lines), len(cases.CASES))
        self.assertIn("shot:case-15", m.taken, "the cases after it are walked")

    def test_a_case_cut_short_by_a_step_keeps_its_shot(self):
        heard, taken = row_node.Heard(), []

        def drive(steps):
            """As nonos_drive: each step in turn, none past one that fails."""
            for s in steps:
                taken.append(s)
                if s == "key:r":
                    return False, ""
            return True, ""
        step = {"steps": ["key:tab", "key:r", "wait:3"], "proof": lambda *a: ("PASS", "")}
        with mock.patch.object(row_node, "head", lambda port: 100):
            verdict, why = row.one_case(7, "a case", step, row.Walk(heard, Relay()), drive)
        self.assertEqual(verdict, "FAIL")
        self.assertIn("its shot", why)
        self.assertEqual(taken[-1], "shot:case-07", "the shot the verdict points at")
        self.assertNotIn("wait:3", taken, "nothing after the step that failed")
        self.assertEqual(taken.count("shot:case-07"), 1)

    def test_a_wallet_that_reads_after_its_wipe_is_not_restored(self):
        heard = row_node.Heard()
        w = row.Walk(heard)
        w.created = CREATED
        heard.reads[:] = [CREATED, CREATED]
        w.marks, w.serial_marks = [(1, 0), (2, 0)], [0, 0]
        verdict, why = rs.proof_file(w, (0, 0), 0, rs.OPENED)
        self.assertEqual(verdict, "FAIL")
        self.assertIn("still read", why)

    def test_a_wallet_that_was_never_removed_is_not_restored(self):
        w = row.Walk(row_node.Heard())
        w.created = CREATED
        w.heard.reads[:] = [CREATED, CREATED]
        before = "[shield 1 ms" + rs.OPENED
        w.marks, w.serial_marks = [(1, 0), (1, 0)], [0, len(before)]
        verdict, why = rs.proof_file(w, (0, 0), 0, before)
        self.assertEqual(verdict, "FAIL")
        self.assertIn("never removed", why)
        self.assertEqual(rs.proof_file(w, (0, 0), 0, before + before)[0], "PASS")

    def test_enter_holds_the_removal_with_its_button_focused(self):
        at = [i for i, s in enumerate(rs.REMOVE) if s.startswith("hold:")]
        self.assertEqual(len(at), 2)
        for i in at:
            self.assertEqual(rs.REMOVE[i - 4:i], ["key:tab", "key:left", "key:left", "wait:3"])

    def test_a_copy_of_another_account_fails_receive(self):
        w = row.Walk(row_node.Heard())
        text = f"[ROW-CLIP] nox1abc 2000\n[ROW-CLIP] {rs.PAYEE} 42\n"
        self.assertEqual(rs.proof_receive(w, (0, 0), 0, text)[0], "FAIL")
        self.assertEqual(rs.proof_receive(w, (0, 0), 0, text.replace(rs.PAYEE, rs.DEPOSIT))[0], "PASS")


class Pool(unittest.TestCase):
    """The pool cases are judged by the pool's own calls on the fork, and
    the fork is held to what they read before any machine starts."""

    POOL = row_node.pool_pin()[0]

    def walk_with(self, sent, balances=None):
        w = row.Walk(row_node.Heard(), Relay())

        def sent_from(port, account, since):
            return [t for a, b, t in sent if a == account and b > since]

        def rpc(port, method, *params):
            assert method == "eth_getBalance"
            return hex((balances or {}).get(params[1], 0))
        return w, mock.patch.multiple(row_node, sent_from=sent_from, rpc=rpc)

    def test_the_pin_read_is_the_wallets(self):
        self.assertEqual(row_node.pool_pin(), (self.POOL, 26_627_829))
        self.assertLess(26_627_829, int(row.fork.FORK_BLOCK), "the fork holds the pool")

    def test_a_deposit_and_its_insert_pass_and_either_alone_fails(self):
        pay = (rs.DEPOSIT, 101, (self.POOL, 5 * 10**15, rs.PAY + "00", True, 0))
        insert = (rs.SETTLE, 102, (self.POOL, 0, rs.SETTLE_CALL + "00", True, 0))
        for sent, verdict in (([pay, insert], "PASS"), ([pay], "FAIL"), ([insert], "FAIL")):
            w, patched = self.walk_with(sent)
            with patched:
                self.assertEqual(rs.proof_deposit(w, (0, 0), 100, "")[0], verdict, sent)
        other = (rs.DEPOSIT, 101, (self.POOL, 4 * 10**15, rs.PAY + "00", True, 0))
        w, patched = self.walk_with([other, insert])
        with patched:
            self.assertEqual(rs.proof_deposit(w, (0, 0), 100, "")[0], "FAIL", "another amount")

    def test_a_withdrawal_passes_only_when_the_third_account_holds_its_amount_more(self):
        settle = (rs.SETTLE, 101, (self.POOL, 0, rs.SETTLE_CALL + "00", True, 1))
        w, patched = self.walk_with([settle], {"0x64": 7, "latest": 3 * 10**15 + 7})
        with patched:
            self.assertEqual(rs.proof_withdraw(w, (0, 0), 100, "")[0], "PASS")
        w, patched = self.walk_with([settle], {"0x64": 0, "latest": 0})
        with patched:
            self.assertEqual(rs.proof_withdraw(w, (0, 0), 100, "")[0], "FAIL")

    def test_all_of_the_deposit_leaves_the_pool_before_its_wallet_is_removed(self):
        self.assertEqual(rs.PAID_IN, rs.SENT_ON + rs.TAKEN_OUT)
        names = [c["case"] for c in cases.CASES]
        second = names.index("the second wallet receives it")
        for name in ("private send to a second wallet, from the settle account", "withdraw",
                     "stuck payment and its replacement"):
            self.assertLess(names.index(name), second, name)

    def test_a_private_send_is_one_settle_that_ran(self):
        settle = (rs.SETTLE, 101, (self.POOL, 0, rs.SETTLE_CALL + "00", True, 1))
        reverted = (rs.SETTLE, 101, (self.POOL, 0, rs.SETTLE_CALL + "00", False, 1))
        for sent, verdict in (([settle], "PASS"), ([], "FAIL"), ([reverted], "FAIL"),
                              ([settle, settle], "FAIL")):
            w, patched = self.walk_with(sent)
            with patched:
                self.assertEqual(rs.proof_private_send(w, (0, 0), 100, "")[0], verdict, sent)

    def test_the_second_wallet_is_judged_by_what_it_takes_out_itself(self):
        def judged(account=rs.SECOND_SETTLE, got=2 * 10**15, reads=(), marks=2):
            settle = (account, 101, (self.POOL, 0, rs.SETTLE_CALL + "00", True, 0))
            w, patched = self.walk_with([settle], {"0x64": 0, "latest": got})
            w.heard.reads[:] = list(reads)
            w.marks = [(len(reads), 0, 0)] * marks
            with patched:
                return rs.proof_second(w, (0, 0), 100, "")[0]
        self.assertEqual(judged(), "PASS")
        self.assertEqual(judged(account=rs.SETTLE), "FAIL", "the first wallet paid it")
        self.assertEqual(judged(got=10**15), "FAIL", "another amount")
        self.assertEqual(judged(reads=[rs.SECOND_SETTLE]), "FAIL", "opened before the first was removed")
        self.assertEqual(judged(marks=1), "FAIL", "never got past the removal")

    def test_the_wallet_of_the_words_is_removed_by_its_words(self):
        steps = rs.STEPS["the second wallet receives it"]["steps"]
        typed = [s for s in steps if s.startswith("type:")]
        self.assertEqual(typed[:2], [f"type:{rs.WORDS}", f"type:{rs.SECOND_WORDS}"])
        self.assertEqual(len([s for s in steps if s.startswith("hold:")]), 3)

    def test_a_fork_without_the_pool_or_with_short_holders_is_red_before_any_machine(self):
        def fork_with(code, nox, usdc, payee="0x"):
            def rpc(method, *params, port=None):
                if method == "eth_getCode":
                    return payee if params[0] in (rs.THIRD, rs.FOURTH) else code
                held = nox if params[0]["to"] == row.image.NOX else usdc
                return hex(held)
            return mock.patch.object(row.image, "rpc", rpc)
        enough = (3 * row.FUND_NOX, 3 * row.FUND_USDC)
        with fork_with("0x6080", *enough):
            self.assertIsNone(row.ready())
        with fork_with("0x", *enough):
            self.assertIn("no code at the pool", row.ready())
        with fork_with("0x6080", 3 * row.FUND_NOX - 1, 3 * row.FUND_USDC):
            self.assertIn("NOX holder", row.ready())
        with fork_with("0x6080", 3 * row.FUND_NOX, 0):
            self.assertIn("USDC holder", row.ready())
        with fork_with("0x6080", *enough, payee="0xef0100" + "8a" * 20):
            self.assertIn("has code", row.ready())

    def test_a_fund_payment_that_does_not_run_is_said_as_the_forks(self):
        def rpc(method, *params, port=None):
            return {"status": "0x0"} if method == "eth_getTransactionReceipt" else "0xab"
        with mock.patch.object(row.image, "rpc", rpc), \
                mock.patch.object(row_node, "mined", lambda port, h: {"status": "0x0"}):
            with self.assertRaisesRegex(row.fork.Down, "did not run on the fork"):
                row.pay(row.image.NOX, row.image.NOX_HOLDER, rs.DEPOSIT, 1, 8555)

    def test_the_row_runs_no_devnet_set_the_wallet_does_not_read(self):
        text = Path(row.__file__).read_text()
        self.assertNotIn("devnet.py", text.split('"""', 2)[2])


class NoNode(unittest.TestCase):
    def test_the_row_is_red_by_name_when_no_node_serves_the_fork(self):
        with tempfile.TemporaryDirectory() as out, \
                mock.patch.object(row.fork, "port_free", lambda p: True), \
                mock.patch.object(row_node, "fork_from",
                                  side_effect=row_node.NoNode("no public mainnet node served the fork: a: x")), \
                redirect_stderr(io.StringIO()) as err:
            status = row.main(["--out", out, "--image", "x.img"])
            said = (Path(out) / "results.txt").read_text()
        self.assertEqual(status, 1)
        self.assertRegex(said, r"^FAIL +wallet-fork \(no public mainnet node served the fork: a: x\)")
        self.assertIn("no public mainnet node", err.getvalue())

    def test_the_dry_run_says_every_case_and_starts_nothing(self):
        with redirect_stdout(io.StringIO()) as said, \
                mock.patch.object(row_node, "fork_from", side_effect=AssertionError("a node started")):
            self.assertEqual(row.main(["--dry-run", "--node", "https://n.example/key"]), 0)
        text = said.getvalue()
        self.assertIn("through any of: n.example", text)
        self.assertNotIn("/key", text)
        self.assertEqual(len(re.findall(r"^\d\d ", text, re.M)), len(cases.CASES))



class Clip(unittest.TestCase):
    def test_the_terminal_is_raised_before_the_clipboard_is_read_into_it(self):
        steps = rs.clip()
        self.assertEqual(steps[:2], ["key:ctrl+alt+t", "then:[APP] Terminal: window raised:60"])
        self.assertTrue(steps[2].startswith("type:cpython"))

    def test_the_paste_is_the_one_the_terminal_takes_while_a_program_runs(self):
        keys = (Path(row.__file__).parents[2] / "userland/capsule_terminal/src/event/clip.rs").read_text()
        self.assertIn("'v' if state.fg_running", keys)
        self.assertIn("MOD_CTRL | MOD_SHIFT", keys)
        self.assertIn("key:ctrl+shift+v", rs.clip())

if __name__ == "__main__":
    unittest.main()

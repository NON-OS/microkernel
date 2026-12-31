# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The public nodes behind the fork as one: a request goes on to the next
node until one answers it whole, and a node that did not is asked last for
a while. No node is asked for real.

    python3 -I tools/wallet_e2e/test_row_public.py"""

import json
import os
import sys
import unittest
import urllib.request

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import row_public  # noqa: E402

A, B = "https://a.example/key", "https://b.example"
OK = b'{"jsonrpc":"2.0","id":1,"result":"0x1"}'


def error(code, text="pruned history unavailable"):
    return json.dumps({"jsonrpc": "2.0", "id": 1, "error": {"code": code, "message": text}}).encode()


class Nodes(unittest.TestCase):
    def public(self, answers):
        """Public over A and B, each answering from its list, the last again."""
        self.asked, self.at, self.slept = [], 0.0, []

        def ask(url, body):
            self.asked.append(url)
            said = answers[url].pop(0) if len(answers[url]) > 1 else answers[url][0]
            if isinstance(said, Exception):
                raise said
            return said
        p = row_public.Public([A, B], ask, self.slept.append, lambda: self.at)
        self.addCleanup(p.close)
        return p

    def test_the_first_node_that_answers_is_enough(self):
        p = self.public({A: [OK], B: [OK]})
        self.assertEqual(p.answer(b"{}"), OK)
        self.assertEqual(self.asked, [A])

    def test_a_refusal_of_any_kind_goes_on_to_the_next_node(self):
        for said in (error(4444), OSError("HTTP Error 429"), b"<html>", b'"text"',
                     b"[" + OK + b"," + error(-32000) + b"]"):
            p = self.public({A: [said], B: [OK]})
            self.assertEqual(p.answer(b"{}"), OK, said)
            self.assertEqual(self.asked, [A, B])

    def test_a_node_that_refused_is_asked_last_until_it_rested(self):
        p = self.public({A: [error(4444), OK], B: [OK]})
        p.answer(b"{}")
        p.answer(b"{}")
        self.assertEqual(self.asked, [A, B, B])
        self.at = row_public.REST_S + 1.0
        p.answer(b"{}")
        self.assertEqual(self.asked[-1], A)

    def test_all_refusing_are_asked_again_later_and_the_refusal_is_given_back(self):
        p = self.public({A: [error(4444)], B: [OSError("down")]})
        self.assertEqual(p.answer(b"{}"), error(4444))
        self.assertEqual(len(self.asked), 2 * row_public.ROUNDS)
        self.assertEqual(self.slept, list(range(1, row_public.ROUNDS + 1)))
        self.assertIn("a.example: ", p.said())
        self.assertIn("b.example: down", p.said())
        self.assertNotIn("/key", p.said(), "a node is named by its host")

    def test_a_call_nobody_knows_is_not_asked_of_the_next_node(self):
        p = self.public({A: [error(row_public.UNKNOWN, "no such method")], B: [OK]})
        self.assertEqual(p.answer(b"{}"), error(row_public.UNKNOWN, "no such method"))
        self.assertEqual(self.asked, [A])

    def test_it_is_one_node_on_this_machine(self):
        p = self.public({A: [OSError("down")], B: [OK]})
        self.assertTrue(p.url.startswith("http://127.0.0.1:"))
        with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(p.url, b"{}") as r:
            self.assertEqual(r.read(), OK)
        self.assertEqual(p.counts(), "a.example 0, b.example 1")


if __name__ == "__main__":
    unittest.main()

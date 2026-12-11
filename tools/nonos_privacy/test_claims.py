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
"""PV7: claims with and without a measurement beside them, and the uses that are not claims."""

import argparse
import contextlib
import io
import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from nonos_privacy import claims  # noqa: E402
from nonos_privacy.claims_text import unbacked  # noqa: E402


def flagged(text, words_only=False):
    return [(line, words) for line, _, words in unbacked(text, words_only)[0]]


class Claims(unittest.TestCase):
    def test_unbacked_claims_are_found(self):
        self.assertEqual(flagged("NONOS is private.\n"), [(1, ["private"])])
        self.assertEqual(flagged("Intro.\n\nThe desktop is Secure and safe to\nuse daily. Fine.\n"),
                         [(3, ["secure"])])
        self.assertEqual(flagged("There is no telemetry. It is fast.\n"), [(1, ["no telemetry"])])
        self.assertEqual(flagged("- Browsing is anonymous\n- next item\n"), [(1, ["anonymous"])])

    def test_a_measurement_beside_the_claim_passes(self):
        self.assertEqual(flagged("Traffic is anonymous: 0 of 4210 frames left the Tor route.\n"), [])
        self.assertEqual(flagged("The disk is private. 99.7% of 262144 blocks read as noise.\n"), [])
        self.assertEqual(flagged("No tracking leaves the box, see receipts/pv1/egress.txt.\n"), [])
        self.assertEqual(flagged("It leaves no trace. Measured by `PV6`.\n"), [])
        self.assertEqual(flagged("It is safe. Checked by `test_no_mac_leaks`.\n"), [])
        self.assertEqual(flagged("It is private. It has 3 reasons. It is safe.\n"), [(1, ["private"]), (1, ["safe"])])

    def test_the_next_sentence_only(self):
        self.assertEqual(flagged("It is private. Nice. 4 frames.\n"), [(1, ["private"])])

    def test_never_allowed_words_fail_with_numbers(self):
        self.assertEqual(flagged("Unbreakable: 100% of 12 tests pass.\n"), [(1, ["unbreakable"])])
        text = "It is quantum-proof and private.\n"
        self.assertEqual(flagged(text), [(1, ["private", "quantum-proof"])])
        self.assertEqual(flagged(text, words_only=True), [(1, ["quantum-proof"])])
        self.assertEqual(flagged("It is private.\n", words_only=True), [])

    def test_negations_are_not_claims(self):
        self.assertEqual(flagged("The product is never called private, secure or safe.\n"), [])
        self.assertEqual(flagged("This build is not secure.\n"), [])
        self.assertEqual(flagged("Nothing is called secure, safe, unbreakable or quantum-proof.\n"), [])
        self.assertEqual(flagged("It is not fast; it is private.\n"), [(1, ["private"])])

    def test_code_quotes_terms_and_license_are_not_claims(self):
        self.assertEqual(flagged("```\nsecure = true  # private\n```\nPlain text.\n"), [])
        self.assertEqual(flagged("Never write `secure` or `private` in a title.\n"), [])
        self.assertEqual(flagged("Write `it is safe` nowhere.\n"), [])
        self.assertEqual(flagged("The private key is sealed. Boot with Secure Boot or Safe Mode.\n"), [])
        self.assertEqual(flagged("Fine.\n<pre>\nprivate\n</pre>\n<p>Done.</p>\n"), [])
        boiler = ("This program is distributed in the hope that it will be useful, but WITHOUT ANY\n"
                  "WARRANTY; it is not private. A safe guess.\n")
        self.assertEqual(flagged(boiler), [])

    def test_memory_and_kernel_terms_are_not_claims(self):
        for term in ("A futex takes the private flag.", "A VMD has a private PCI domain.",
                     "An anonymous mapping of 1 TiB.", "Anonymous memory of the driver's own.",
                     "Secure zeroing runs on exit.", "The Secure Enclave is closed.",
                     "Signing needs the private seed.", "A private or link-local address is refused.",
                     "A frame is private to one process.", "The anonymous device proof needs a TPM.",
                     "The safe value is empty.", "Air-gapped, safe and recovery profiles refuse it."):
            self.assertEqual(flagged(term + "\n"), [], term)
        # The same words as claims about the system still need their measurement.
        for claim in ("NONOS is private.", "Your traffic is anonymous.", "The desktop is secure.",
                      "It is private to you.", "Browsing is safe."):
            self.assertNotEqual(flagged(claim + "\n"), [], claim)

    def test_whole_words_only(self):
        self.assertEqual(flagged("Unsafe blocks, privately held, a safety net, thread-safe code.\n"), [])


class Run(unittest.TestCase):
    def pv7(self, *argv):
        ap = argparse.ArgumentParser()
        claims.add(ap.add_subparsers())
        args = ap.parse_args(["pv7", *argv])
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            code = args.func(args)
        return code, out.getvalue()

    def test_walk_report_and_exit_codes(self):
        with tempfile.TemporaryDirectory() as d:
            Path(d, "a.md").write_text("# Title\n\nNONOS is " + "very " * 40 + "private.\n")
            Path(d, "b.html").write_text("<p>Traffic is anonymous: 0 of 9 frames leaked.</p>\n")
            Path(d, "c.rs").write_text("// it is secure\n")
            code, out = self.pv7(d)
            self.assertEqual(code, 1, out)
            line = [x for x in out.splitlines() if "a.md:3: private: " in x][0]
            self.assertTrue(line.endswith("..."))
            self.assertLessEqual(len(line.split("private: ", 1)[1]), 160)
            self.assertIn("[pv7] FAIL 1 of 2 claims", out)
            os.remove(os.path.join(d, "a.md"))
            code, out = self.pv7(d)
            self.assertEqual(code, 0, out)
            self.assertIn("[pv7] PASS 1 claims", out)
            code, out = self.pv7(os.path.join(d, "missing.md"))
        self.assertEqual(code, 2)
        self.assertIn("cannot read input", out)


if __name__ == "__main__":
    unittest.main()

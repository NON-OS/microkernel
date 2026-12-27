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
"""What the seal fetches, judged before its first long step
(tools/nonos_seal/needs.py): every input missing is named in one list, a
release stops on it and a development seal goes on; the source contents
are judged by the run that makes them, every package it could not have
named; Kali's index is asked for only when Kali packages are listed; and
the seal asks before it packs a toolchain or builds anything."""

import os
import sys
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_linux_sources.ensure import Failed  # noqa: E402
from nonos_seal import keys, market, needs  # noqa: E402


def fails(*packages):
    def ensure(out, absent_ok=False):
        raise Failed([f"{p}: no cache, content branch or producer gives it; it is built elsewhere" for p in packages])
    return ensure


class Needs(unittest.TestCase):
    def setUp(self):
        seed = mock.patch.object(keys, "OPERATOR_SEED", __file__)
        seed.start()
        self.addCleanup(seed.stop)
        self.asked = []

    def reach(self, down=()):
        def r(url):
            self.asked.append(url)
            return "HTTP Error 404: Not Found" if any(d in url for d in down) else None
        return r

    def test_all_there_is_an_empty_list(self):
        got = needs.missing(True, "/s", "mirror:80", which=lambda t: "/bin/" + t, reach=self.reach(),
                            ensure=lambda out, absent_ok=False: [], names=["kali.nmap"], stick=lambda: [])
        self.assertEqual(got, [])
        self.assertTrue(any("kali" in u for u in self.asked))

    def test_every_missing_input_is_named_at_once(self):
        with mock.patch.object(keys, "OPERATOR_SEED", "/no/seed"):
            got = needs.missing(True, "/s", "mirror:80", which=lambda t: None if t == "b3sum" else t,
                                reach=self.reach(("community", "kali")), names=["kali.nmap"],
                                ensure=fails("darkfi-drk", "simplex-chat"), keeps=lambda: False, stick=lambda: [])
        joined = "\n".join(got)
        for said in ("b3sum: not on PATH", "operator seed /no/seed", "Alpine v3.20 community index",
                     "Kali's index", "source content darkfi-drk:", "source content simplex-chat:"):
            self.assertIn(said, joined)
        self.assertEqual(len(got), 6, got)

    def test_a_seal_that_keeps_the_signed_catalogues_needs_no_input_of_theirs(self):
        with mock.patch.object(keys, "OPERATOR_SEED", "/no/seed"):
            got = needs.missing(True, "/s", "mirror:80", which=lambda t: t, reach=self.reach(("",)),
                                names=["kali.nmap"], ensure=fails("darkfi-drk"), keeps=lambda: True, stick=lambda: [])
        self.assertEqual((got, self.asked), ([], []))

    def test_a_seal_with_the_seed_signs_anew_and_needs_them_all(self):
        got = needs.missing(True, "/s", "mirror:80", which=lambda t: t, reach=self.reach(), names=[],
                            ensure=fails("darkfi-drk"), keeps=lambda: True, stick=lambda: [])
        self.assertEqual(len(got), 1, got)

    def test_the_seal_and_this_judge_keep_by_one_rule(self):
        with mock.patch.object(market.market_logos, "kept", return_value=True) as kept:
            self.assertFalse(market.keeps(), "a seal with the seed signs")
            with mock.patch.object(keys, "OPERATOR_SEED", "/no/seed"):
                self.assertTrue(market.keeps())
                self.assertEqual(needs.missing(True, which=lambda t: t, reach=self.reach(), stick=lambda: []), [])
        kept.assert_called_with(market.INDEX, market.CATALOGUE, keys.OPERATOR_PUB)
        self.assertIn("if keeps():", (ROOT / "tools/nonos_seal/market.py").read_text())

    def test_kali_is_asked_only_when_kali_is_listed(self):
        needs.missing(True, which=lambda t: t, reach=self.reach(), names=["nano"], stick=lambda: [])
        self.assertFalse(any("kali" in u for u in self.asked))

    def test_no_source_content_is_judged_without_a_mirror(self):
        got = needs.missing(True, "", "", which=lambda t: t, reach=self.reach(), names=[], ensure=fails("x"), stick=lambda: [])
        self.assertEqual(got, [])

    def test_a_release_stops_and_a_development_seal_goes_on(self):
        with self.assertRaises(SystemExit) as stop:
            needs.require(["a: gone", "b: gone"], release=True)
        self.assertIn("2 inputs", str(stop.exception))
        self.assertIn("    a: gone\n    b: gone", str(stop.exception))
        needs.require(["a: gone"], release=False)
        needs.require([], release=True)

    def test_the_seal_asks_before_its_first_long_step(self):
        text = (ROOT / "tools/nonos_seal/__main__.py").read_text()
        self.assertLess(text.index("needs.require(needs.missing("), text.index("toolchains.pack("))
        self.assertLess(text.index("needs.require(needs.missing("), text.index('nix_build(step, "linux-userland")'))



class Stick(unittest.TestCase):
    """The files of the Qwen tier the stick carries: named with the inputs
    before any long step, and read from the checkout when the image is
    packed, fetched there only when one is not."""

    SPEC = [("target/models/files/q.gguf", 4, "0" * 64)]

    def test_each_file_wanting_is_named_with_the_inputs(self):
        from nonos_qwen_tier import stick
        with mock.patch.object(stick, "wanting", lambda root, tier=stick.TIER, deep=True: self.SPEC):
            got = needs.missing(False, which=lambda t: t)
        self.assertEqual(got, [stick.line(*self.SPEC[0])])
        with mock.patch.object(stick, "wanting", lambda root, tier=stick.TIER, deep=True: []):
            self.assertEqual(needs.missing(False, which=lambda t: t), [])

    def test_the_image_takes_the_files_and_fetches_only_one_not_there(self):
        from nonos_qwen_tier import stick
        from nonos_seal import media

        class Step:
            ran = []

            def run(self, *argv, **kw):
                self.ran.append(argv)
        for wanting, fetched in ((self.SPEC, True), ([], False)):
            Step.ran = []
            with mock.patch.object(stick, "wanting", lambda root, tier=stick.TIER, deep=True, w=wanting: w):
                files = media.tier_files(Step())
            self.assertEqual(files, [rel for rel, _, _ in stick.files(media.STICK_TIER)])
            self.assertEqual(bool(Step.ran), fetched, Step.ran)
            if fetched:
                self.assertEqual(Step.ran[0][:3], ("python3", "tools/nonos-qwen-tier.py", "fetch"))

if __name__ == "__main__":
    unittest.main()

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

"""The proofs of the check. Each rule is shown to pass the file as it is and to
catch a fallback planted in that same file, the way one would be written, so
a rule that stopped matching cannot pass quietly. Run with
`python3 -m unittest nonos_anon_fail_closed.test_fail_closed` from tools/."""

import os
import shutil
import tempfile
import unittest

from .__main__ import check, run
from .rust import arms, cut, functions

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def source(path):
    with open(os.path.join(REPO, path), encoding="utf-8") as f:
        return f.read()


class Planted(unittest.TestCase):
    def planted(self, path, old, new, words):
        text = source(path)
        self.assertEqual(check(path, text), [], f"{path} as it is")
        self.assertEqual(text.count(old), 1, f"{old!r} once in {path}")
        found = check(path, text.replace(old, new))
        self.assertTrue(any(words in w for _, _, w in found), f"{words!r} not in {found}")

    def test_a_tor_default_that_becomes_nym_is_caught(self):
        self.planted("userland/nonos_route_link/src/pick.rs",
                     "(Choice::Tor, _) => Route::Down(TOR_DOWN),",
                     "(Choice::Tor, _) => Route::Nym(nym),",
                     "an arm on Choice::Tor answers Route::Nym")

    def test_a_tor_default_that_becomes_direct_is_caught(self):
        self.planted("userland/nonos_route_link/src/pick.rs",
                     "(Choice::Tor, _) => Route::Down(TOR_DOWN),",
                     "(Choice::Tor, _) => Route::Direct,",
                     "an arm on Choice::Tor answers Route::Direct")

    def test_tor_not_running_that_waits_on_nym_is_caught(self):
        self.planted("userland/capsule_linux/src/linux/net/guest_route.rs",
                     "Route::Down(why) if why == TOR_DOWN => Path::Wait(Net::Tor, why),",
                     "Route::Down(why) if why == TOR_DOWN => Path::Nym(nym),",
                     "answers Path::Nym")

    def test_the_fetcher_going_direct_when_tor_is_unavailable_is_caught(self):
        self.planted("userland/capsule_model_fetch/src/get/tor.rs",
                     "return Err(Refusal::tor_unavailable(why));",
                     "let _ = why; return Ok(Route::Direct);",
                     "fn ready hears Wait::Unavailable and names Route::Direct")

    def test_a_refused_page_that_goes_direct_is_caught(self):
        self.planted("userland/capsule_browser/src/browser/net/mixnet/way.rs",
                     "Route::Down(why) => Way::Refused(why),",
                     "Route::Down(_) => Way::Direct,",
                     "an arm on Route::Down answers Way::Direct")

    def test_a_tor_refusal_read_as_nym_words_and_routed_is_caught(self):
        self.planted("userland/nonos_route_link/src/refusal.rs",
                     '"Tor is unavailable"',
                     '{ let _ = Route::Nym(0); "Tor is unavailable" }',
                     "names Route::Nym")

    def test_a_stream_rerouted_after_tor_refused_it_is_caught(self):
        self.planted("userland/capsule_linux/src/linux/net/routed/step.rs",
                     "Tried::Refused(errno, why) => fail(e, errno, why),",
                     "Tried::Refused(..) => { e.phase = Phase::Route { again: now }; Outcome::Same }",
                     "Phase::Route is set outside")

    def test_a_stream_moved_to_nym_outside_the_route_read_is_caught(self):
        self.planted("userland/capsule_linux/src/linux/net/routed/step.rs",
                     "Tried::Refused(errno, why) => fail(e, errno, why),",
                     "Tried::Refused(..) => { (e.socks, e.phase) = (None, Phase::Nym { opening: o, stream: s }); Outcome::Same }",
                     "Phase::Nym is set outside")

    def test_a_direct_download_asked_for_by_the_code_is_caught(self):
        self.planted("userland/capsule_app_store/src/store/route_direct.rs",
                     "pub fn installs(route: Route) -> Route {",
                     'pub const ASK: &[u8] = b"@direct";\npub fn installs(route: Route) -> Route {',
                     "@direct is asked for outside the person's own choice")


class Labels(unittest.TestCase):
    def test_a_label_the_code_no_longer_has_fails(self):
        path = "userland/capsule_browser/src/browser/net/mixnet/way.rs"
        root = tempfile.mkdtemp()
        try:
            os.makedirs(os.path.join(root, os.path.dirname(path)))
            with open(os.path.join(root, path), "w", encoding="utf-8") as f:
                f.write(source(path).replace("Way::Direct | Way::Refused(_) => Network::Direct",
                                             "Way::Direct => Network::Direct,\n"
                                             "            Way::Refused(_) => Network::Tor"))
            found, read = run(root)
            self.assertEqual(read, 1)
            self.assertEqual([w for _, _, w in found],
                             ["fn network is listed as a label but no longer has such an arm"])
        finally:
            shutil.rmtree(root)


class Reading(unittest.TestCase):
    """Only code counts: a word in a comment or a string builds nothing."""

    BODY = '''
fn f<'a>(x: &'a str) -> u8 {
    // Route::Direct in a comment
    /* nested /* Route::Nym */ still a comment Route::Direct */
    let s = "Route::Direct in a string";
    let r = r#"Route::Nym "quoted" in a raw string"#;
    let c = '"';
    match E_UNAVAILABLE { _ => 0 }
}
'''

    def test_comments_and_strings_build_nothing(self):
        self.assertEqual(check("userland/x/src/lib.rs", self.BODY), [])

    def test_the_cut_keeps_every_offset(self):
        self.assertEqual(len(cut(self.BODY)), len(self.BODY))
        self.assertEqual(cut(self.BODY).count("\n"), self.BODY.count("\n"))

    def test_code_after_a_char_and_a_lifetime_is_still_read(self):
        body = self.BODY.replace("match E_UNAVAILABLE { _ => 0 }",
                                 "match E_UNAVAILABLE { _ => { let _ = Route::Direct; 0 } }")
        self.assertTrue(check("userland/x/src/lib.rs", body))

    def test_functions_and_arms_are_found_by_their_braces(self):
        code = cut("fn a() { match x { A => { 1 } B(y) if y > 0 => 2, _ => 3 } }\nfn b();\n")
        self.assertEqual([f[0] for f in functions(code)], ["a"])
        self.assertEqual([(p.strip(), e.strip()) for p, e, _ in arms(code)],
                         [("A", "{ 1 }"), ("B(y) if y > 0", "2"), ("_", "3")])


if __name__ == "__main__":
    unittest.main()

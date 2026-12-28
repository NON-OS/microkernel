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

"""Each line a row of the test image waits for or forbids is one a source
of the image prints (printed.py): the rules over a small tree made here,
then every row of rows.toml over the tree itself."""

import json
import tempfile
import unittest
from pathlib import Path

from . import printed
from .rows import Row

ROOT = Path(__file__).resolve().parents[2]


def tree(files, enabled=(), capsules=()):
    """A tree at a new folder: `files` {path: text}, a profile that enables
    `enabled`, the catalogue `capsules` [(folder, feature)]."""
    d = Path(tempfile.mkdtemp())
    files = {
        "Cargo.toml": "[features]\nnonos-group = [\"nonos-capsule-kept\"]\nnonos-capsule-kept = []\n"
                      "nonos-capsule-gone = []\n",
        "tools/nix/profiles.json": json.dumps({"standard": {"dev": {"enabled": list(enabled)}}}),
        "tools/nix/capsules.json": json.dumps([{"dir": c, "feature": f} for c, f in capsules]),
        **files,
    }
    for path, text in files.items():
        (d / path).parent.mkdir(parents=True, exist_ok=True)
        (d / path).write_text(text)
    return d


def row(*steps, judge=(), features=(), path="userland/app/test/a.steps"):
    return Row(id="a", steps=path, body=tuple(steps), judge=tuple(judge), features=tuple(features))


def missing(files, *steps, judge=(), enabled=(), capsules=(), features=()):
    d = tree(files, enabled, capsules)
    return [t for _, _, t in printed.missing(d, [row(*steps, judge=judge, features=features)])]


class Units(unittest.TestCase):
    def test_a_line_one_string_prints_holds_and_a_changed_word_does_not(self):
        src = {"userland/app/src/a.rs": 'say("[APP] window up at {}x{}", w, h);\n'}
        self.assertEqual(missing(src, "until:[APP] window up at:60"), [])
        self.assertEqual(missing(src, "until:[APP] window upp at:60"), ["[APP] window upp at"])

    def test_a_placeholder_takes_no_word_but_a_whole_string(self):
        src = {"userland/app/src/a.rs": 'say("[APP] {} opened", name);\nconst N: &str = "Calculator";\n'}
        self.assertEqual(missing(src, "until:[APP] Calculator opened:60"), [])
        self.assertEqual(missing(src, "until:[APP] Calcqlator opened:60"), ["[APP] Calcqlator opened"])
        self.assertEqual(missing(src, "until:[APP] 0x1f opened:60"), [])

    def test_a_tag_and_a_number_are_free_but_not_the_lines_own(self):
        src = {"userland/app/src/a.rs": 'Line::new(b"NET").text(b"lease ").num(n);\nconst T: &str = "DISK";\n'
                                        'say("took a long while", t);\n'}
        self.assertEqual(missing(src, "until:[NET] lease 42:60"), [])
        self.assertEqual(missing(src, "until:[DISK] took a long while:60"), [])
        self.assertEqual(missing(src, "until:[DISK] took:60"), ["[DISK] took"])
        self.assertEqual(missing(src, "until:[DISK] [NET] ok:60"), ["[DISK] [NET] ok"])

    def test_a_number_may_follow_a_string_read_to_its_end(self):
        src = {"userland/app/src/a.rs": 'say("blocks read ");\n'}
        self.assertEqual(missing(src, "until:blocks read 512:60"), [])
        self.assertEqual(missing(src, "until:blocks read many:60"), ["blocks read many"])

    def test_a_placeholder_takes_one_whole_string_only(self):
        src = {"userland/app/src/a.rs": 'say("say {} now", x);\nconst A: &str = "alpha";\nconst B: &str = "beta";\n'}
        self.assertEqual(missing(src, "until:say alpha now:60"), [])
        self.assertEqual(missing(src, "until:say alpha beta now:60"), ["say alpha beta now"])

    def test_two_strings_join_and_three_do_not(self):
        src = {"userland/app/src/a.rs": 'a("first part ");\nb("second part ");\nc("third part");\n'}
        self.assertEqual(missing(src, "until:first part second part :60"), [])
        self.assertEqual(missing(src, "until:first part second part third part:60"),
                         ["first part second part third part"])

    def test_a_chain_of_line_calls_is_one_string(self):
        src = {"userland/app/src/a.rs": 'const AREA: &[u8] = b"WIN";\nfn closed() {\n'
                                        '    let l = Line::new(AREA).text(name).text(b" closed: pid ");\n'
                                        '    l.num(pid).text(b" window ").num(w)\n}\n'}
        self.assertEqual(missing(src, "until:[WIN] 7 closed: pid 3 window 1:60"), [])

    def test_byte_escapes_read_as_utf8_and_continued_strings_join(self):
        src = {"userland/app/src/a.rs": 'say(b"handed to N\\xC3\\x98NOS");\nsay("one \\\n    two");\n'}
        self.assertEqual(missing(src, "until:handed to NØNOS:60", "until:one two:60"), [])

    def test_only_sources_of_the_image_print(self):
        src = {"userland/app_proofs/src/a.rs": 'say("only a proof says this");\n',
               "userland/app/tests/a.rs": 'say("only a host test says this");\n',
               "userland/app/check.py": 'print("only a host script says this")\n',
               "userland/capsule_gone/src/a.rs": 'say("only a capsule left out says this");\n',
               "userland/capsule_kept/src/a.rs": 'say("a capsule the profile carries says this");\n'}
        caps = (("userland/capsule_gone", "nonos-capsule-gone"), ("userland/capsule_kept", "nonos-capsule-kept"))
        steps = ["until:only a proof says this:9", "until:only a host test says this:9",
                 "until:only a host script says this:9", "until:only a capsule left out says this:9",
                 "until:a capsule the profile carries says this:9"]
        self.assertEqual(missing(src, *steps, enabled=["nonos-group"], capsules=caps), [s[6:-2] for s in steps[:4]])
        self.assertEqual(missing(src, steps[3], enabled=["nonos-group"], capsules=caps,
                                 features=["nonos-capsule-gone"]), [])

    def test_a_typed_program_prints(self):
        steps = 'type:cpython -c "print(\'[KEPT] marker\')"\nuntil:[KEPT] marker:9\n'
        d = tree({"userland/app/test/a.steps": steps})
        rows = [row('type:cpython -c "print(\'[KEPT] marker\')"', "until:[KEPT] marker:9")]
        self.assertEqual(printed.missing(d, rows), [])

    def test_a_run_of_the_linux_personality_prints_nothing_to_the_log(self):
        typed = 'type:linux perl -e \'print "[LANE] marker\\n"\''
        d = tree({"userland/app/test/a.steps": typed + "\nuntil:[LANE] marker:9\n",
                  "userland/capsule_linux/src/a.rs": 'say("[LINUX] personality marker");\n'})
        rows = [row(typed, "until:[LANE] marker:9", "until:[LINUX] personality marker:9")]
        self.assertEqual([t for _, _, t in printed.missing(d, rows)], ["[LANE] marker", "[LINUX] personality marker"])
        installs = [row("type:market install linux.app", typed, "until:[LINUX] personality marker:9")]
        self.assertEqual(printed.missing(d, installs), [])

    def test_every_kind_of_wait_and_judge_is_read(self):
        got = printed.expected([row("then:A one:9", "upto:B one|B two:9", "rounds:C done:3:9", "none:D gone:9",
                                    "logged:E said:9", "expect:F seen:9", "key:ret", "wait:4",
                                    judge=["line:G line", "none:H none", "most:2:I most", "regex:J.*", "summary"])])
        self.assertEqual([t for _, _, t in got],
                         ["A one", "B one", "B two", "C done", "D gone", "E said", "F seen", "G line", "H none",
                          "I most"])

    def test_a_table_entry_holds_only_while_its_pieces_are_there(self):
        d = tree({"userland/app/src/a.rs": 'put(b"[CENSUS] ");\n'})
        table = {"[CENSUS] made": [("userland/app/src/a.rs", 'put(b"[CENSUS] ");')]}
        self.assertEqual(printed.built("[CENSUS] made", d, table), [("userland/app/src/a.rs", 1)])
        table["[CENSUS] made"].append(("userland/app/src/a.rs", 'put(b" gone");'))
        self.assertIsNone(printed.built("[CENSUS] made", d, table))

    def test_a_forbidden_line_nothing_prints_is_kept_only_as_a_guard(self):
        src = {"userland/app/src/a.rs": 'say("the new wording");\n'}
        self.assertEqual(missing(src, judge=["none:the old wording"]), ["the old wording"])
        guards = dict(printed.GUARDS)
        try:
            printed.GUARDS["the old wording"] = [("userland/app/src/a.rs", "the new wording")]
            self.assertEqual(missing(src, judge=["none:the old wording"]), [])
            self.assertEqual(missing(src, judge=["line:the old wording"]), ["the old wording"])
        finally:
            printed.GUARDS.clear()
            printed.GUARDS.update(guards)


    def test_a_source_changed_between_calls_is_read_again(self):
        d = tree({"userland/app/src/a.rs": 'say("[APP] window up");\n'})
        steps = [row("until:[APP] window up:60")]
        self.assertEqual(printed.missing(d, steps), [])
        (d / "userland/app/src/a.rs").write_text('say("[APP] window gone away");\n')
        self.assertEqual([t for _, _, t in printed.missing(d, steps)], ["[APP] window up"])
        (d / "userland/app/src/b.rs").write_text('say("[APP] window up");\n')
        self.assertEqual(printed.missing(d, steps), [])


class Rows(unittest.TestCase):
    def test_every_row_waits_for_and_forbids_lines_the_image_prints(self):
        self.assertEqual(printed.missing(ROOT), [], "(row, step, line) no source of the test image prints")

    def test_every_line_the_tables_name_is_still_put_together_so(self):
        stale = [t for t in printed.BUILT if printed.built(t, ROOT) is None]
        stale += [t for t in printed.GUARDS if printed.built(t, ROOT, printed.GUARDS) is None]
        self.assertEqual(stale, [])

    def test_the_cpython_line_is_what_cpython_computes(self):
        import hashlib
        import zlib
        said = f"{json.dumps({1: 2})} {zlib.crc32(b'1')} {hashlib.sha256(b'2').hexdigest()}"
        self.assertIn(said, printed.BUILT)


if __name__ == "__main__":
    unittest.main()

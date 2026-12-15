# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The --dev call rule of dev_probe_calls.py on the parts test_dev_probe.py
leaves: the call is the cc-test line exactly, not any line that names
cc-test, and in the build of the toolchain, not in any other file; a line
of C that starts with # is code, not a comment; a new file the tree does
not track yet is read; --dev spelled by the shell (quotes, backslashes) or
made at run time, after the mode word in any spelling, by the check named
in any variable, over continued lines, and CHECK set by any other form, are
refused, each under a planted revert too."""

import tempfile
import unittest
from pathlib import Path

from nonos_llvm import dev_probe_calls as calls
from nonos_llvm import dev_probe_rules as rules

CC_TEST = 'program x86_64 "$B/bin/cc-test" "$MUSL" --dev'
CALL = 'bash "$CHECK" program x86_64 "$B/bin/clang" '
CC = 'x86_64 "$B/bin/cc-test" "$MUSL" '
MODE = ('PROGRAM.search(BARE.sub("", line))', "PROGRAM.search(line)")
QUOTES = ('BARE = re.compile(r"[\\"\'\\\\]")', 'BARE = re.compile(r"[\\"\']")')
# A spelling of --dev counted as a second call, and the revert of
# dev_probe_calls.py that misses it.
COUNTED = (('\\\n\t"$MUSL" ${D:---dev}', ("(?<!\\w)--dev", "(?<![\\w-])--dev")),
           ('"$MUSL" "--de"v', ('WORD.findall(BARE.sub("", line))', "WORD.findall(line)")),
           ('"$MUSL" -""-dev', ('WORD.findall(BARE.sub("", line))', "WORD.findall(line)")),
           ('"$MUSL" --de\\v', QUOTES), ('"$MUSL" -\\-dev', QUOTES), ('"$MUSL" --d\\ev', QUOTES))
# A call in program mode with a word made at run time, and the revert that
# takes it: the mode word quoted or split, the check by any variable, the
# command continued over lines.
RUN_TIME = ((CALL + '"$MUSL" "$DEV"', ("return fourth_problems(files)", "return []")),
            (CALL + '"$MUSL" $DEV > x', ("return fourth_problems(files)", "return []")),
            (CALL + '"$MUSL" "$DEV', ('["(unreadable)"] * 4', "[]")),
            ('bash "$CHECK" "program" ' + CC + '"${X}"', MODE),
            ("bash \"$CHECK\" prog'ram' " + CC + '"$X"', MODE),
            ('bash "$C" program ' + CC + '"$X"', ('words[i - 1].startswith("$")', 'words[i - 1] == "$CHECK"')),
            ('bash "$CHECK" \\\n  program ' + CC + '"$X"', ('line.endswith("\\\\")', "False")))
SETS = ("declare CHECK=\"$ROOT/tools/evil\"", "typeset -x CHECK=true", "read -r CHECK < x", "printf -v CHECK x")


def planted(old, new):
    """dev_probe_calls.py with `old` replaced by `new`, as a module."""
    text = Path(calls.__file__).read_text()
    assert text.count(old) == 1, old
    space = {"__name__": "planted"}
    exec(compile(text.replace(old, new), "planted", "exec"), space)
    return space


class DevCalls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.files = rules.tree()

    def test_the_call_is_the_cc_test_line_exactly(self):
        self.assertEqual(calls.call_problems(self.files), [])
        build = self.files[rules.BUILD]
        self.assertEqual(build.count(CC_TEST), 1)
        for new in ('program x86_64 "$B/bin/cc-test" "$OTHER" --dev',
                    'program aarch64 "$B/bin/cc-test" "$MUSL" --dev',
                    'program x86_64 "$B/bin/cc-test" "$MUSL" "$B/bin/clang" --dev',
                    'program x86_64 "$B/bin/cc-test-x" "$MUSL" --dev'):
            files = {**self.files, rules.BUILD: build.replace(CC_TEST, new)}
            self.assertEqual(len(calls.dev_calls(files)), 1, new)
            self.assertTrue(calls.call_problems(files), new)

    def test_the_exact_line_moved_to_another_file_is_refused(self):
        build = self.files[rules.BUILD]
        line = next(l for l in build.splitlines(keepends=True) if CC_TEST in l)
        for other in ("userland/nonos_wasm/build.sh", "tools/nonos_llvm/moved.sh"):
            files = {**self.files, rules.BUILD: build.replace(line, ""),
                     other: self.files.get(other, "") + line}
            self.assertEqual(calls.dev_calls(files), [(other, line.strip())], other)
            self.assertTrue(calls.call_problems(files), other)

    def test_a_hash_line_of_c_is_code(self):
        path = "userland/nonos_llvm/cc/mark.c"
        for line in ('#define ARGS "program", "x86_64", exe, musl, "--dev"\n', '# define DEV "--dev"\n'):
            files = {**self.files, path: self.files[path] + line}
            self.assertEqual(len(calls.dev_calls(files)), 2, line)
            self.assertTrue(calls.call_problems(files), line)

    def test_dev_spelled_by_the_shell_is_counted_and_each_revert_caught(self):
        for word, (old, new) in COUNTED:
            files = {**self.files, "userland/nonos_go/x.sh": CALL + word + "\n"}
            self.assertEqual(len(calls.dev_calls(files)), 2, word)
            self.assertTrue(calls.call_problems(files), word)
            self.assertEqual(len(planted(old, new)["dev_calls"](files)), 1, word)

    def test_dev_made_at_run_time_is_refused_and_each_revert_caught(self):
        for line, (old, new) in RUN_TIME:
            files = {**self.files, "userland/nonos_go/x.sh": line + "\n"}
            self.assertEqual(len(calls.dev_calls(files)), 1, line)
            self.assertTrue(calls.call_problems(files), line)
            self.assertEqual(planted(old, new)["call_problems"](files), [], line)
        go = 'bash "$CHECK" program "$ARCH" "$W/go" --traps "$HERE/t.txt" > "$W/log"\n'
        self.assertEqual(calls.call_problems({**self.files, "userland/nonos_go/x.sh": go}), [])

    def test_check_set_in_any_form_is_refused(self):
        old = 're.search(r"(?<![$\\w{])CHECK\\b", line)'
        for line in SETS:
            files = {**self.files, rules.BUILD: self.files[rules.BUILD] + line + "\n"}
            self.assertTrue(calls.call_problems(files), line)
        files = {**self.files, rules.BUILD: self.files[rules.BUILD] + SETS[0] + "\n"}
        before = planted(old, 're.match(r"(?:export\\s+|readonly\\s+)?CHECK=", line)')
        self.assertEqual(before["call_problems"](files), [])

    def test_a_new_untracked_file_is_read(self):
        with tempfile.NamedTemporaryFile("w", dir=rules.ROOT / "tools/nonos_llvm", suffix=".sh") as f:
            f.write('bash "$CHECK" program x86_64 out/x m --dev\n')
            f.flush()
            name = str(Path(f.name).relative_to(rules.ROOT))
            files = rules.tree()
            self.assertIn(name, files)
            self.assertTrue(calls.call_problems(files))
        self.assertNotIn(name, rules.tree())


if __name__ == "__main__":
    unittest.main()

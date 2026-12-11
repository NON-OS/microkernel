# NONOS Operating System (AGPL-3.0-or-later)
"""check-apostrophe-s.py on upstream text: the vendored tree it names, with
an UPSTREAM.md that records a tag and a commit, skips the files directly in
it that its upstream-files block names, and only those; the same record in
any other directory, or short of a tag or a commit, skips nothing."""

import importlib.util
import os
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = importlib.util.spec_from_file_location("apos", os.path.join(HERE, "check-apostrophe-s.py"))
apos = importlib.util.module_from_spec(SPEC)
with patch.object(sys, "path", [HERE, *sys.path]):
    SPEC.loader.exec_module(apos)

source = sys.modules["apostrophe_source"]

RECORD = """# Engine, as vendored

| Release tag | `v1.2.0` |
| Commit | `{commit}` |

```upstream-files
engine.c
table.h
```
"""
COMMIT = "d7215b0ad3fc2c562e8317fd9bca058fd4863804"
LINE = "/* the engine\x27s own comment */"


class Upstream(unittest.TestCase):
    def tree(self, record):
        root = tempfile.mkdtemp()
        os.makedirs(os.path.join(root, "lib/vendor/sub/deep"))
        with open(os.path.join(root, "lib/vendor/UPSTREAM.md"), "w") as f:
            f.write(record)
        source.listed.cache_clear()
        return root

    def found(self, root, paths, vendored=("lib/vendor",)):
        lines = [(p, LINE) for p in paths]
        return [f.split(":")[0] for f in apos.findings([], lines, root, vendored)]

    def test_named_upstream_files_are_skipped_and_ours_are_not(self):
        root = self.tree(RECORD.format(commit=COMMIT))
        ours = ["lib/vendor/eval_shim.c", "lib/vendor/sub/table.h", "lib/other.c",
                "lib/vendor/patches/0001-fix.patch.c"]
        got = self.found(root, ["lib/vendor/engine.c", "lib/vendor/table.h"] + ours)
        self.assertEqual(got, ours)

    def test_a_record_outside_the_vendored_trees_skips_nothing(self):
        root = self.tree(RECORD.format(commit=COMMIT))
        paths = ["lib/vendor/engine.c", "lib/vendor/table.h"]
        self.assertEqual(self.found(root, paths, vendored=("userland/nonos_qjs/vendor",)), paths)
        self.assertEqual(source.VENDORED, ("userland/nonos_qjs/vendor",))

    def test_a_record_without_a_tag_or_a_commit_skips_nothing(self):
        paths = ["lib/vendor/engine.c", "lib/vendor/table.h"]
        for record in (RECORD.format(commit="not a commit"), RECORD.replace("`v1.2.0`", "none")):
            self.assertEqual(self.found(self.tree(record), paths), paths)

    def test_the_record_itself_is_checked(self):
        root = self.tree(RECORD.format(commit=COMMIT))
        line = [("lib/vendor/UPSTREAM.md", "the engine\x27s tag")]
        got = list(apos.findings([], line, root, ("lib/vendor",)))
        self.assertEqual(len(got), 1)


class PythonStrings(unittest.TestCase):
    def test_literal_quote_marks_do_not_hide_a_multiline_string(self):
        src = b"marker = '\x22\x22\x22'\n\x22\x22\x22\n    the capsule\x27s word.\n\x22\x22\x22\n"
        self.assertEqual(source.quoted(src), {2, 3, 4})

    def test_addition_with_two_plus_signs_keeps_the_hunk_open(self):
        src = b"++ value\n\x22\x22\x22\n    the capsule\x27s word.\n\x22\x22\x22\n"
        diff = ("diff --git a/input.py b/input.py\n+++ b/input.py\n@@ -0,0 +1,4 @@\n"
                + "\n".join("+" + line for line in src.decode().splitlines()) + "\n")
        with patch.object(source.subprocess, "run", side_effect=[
            subprocess.CompletedProcess([], 0, stdout=diff),
            subprocess.CompletedProcess([], 0, stdout=src),
        ]):
            result = list(apos.findings([], apos.added_lines("base")))
        self.assertEqual(result, ["input.py: the capsule\x27s word."])

    def test_unreadable_python_head_fails_closed(self):
        src = b"\x22\x22\x22unterminated"
        with patch.object(source.subprocess, "run", return_value=subprocess.CompletedProcess([], 0, stdout=src)):
            with self.assertRaisesRegex(ValueError, "input.py: cannot read Python string ranges"):
                source.head_strings("input.py")


if __name__ == "__main__":
    unittest.main()


class Bytes(unittest.TestCase):
    """A unit that adds a file git reads as text but which is not UTF-8 (a
    fuzz seed) is checked like any other: the lines of its other files are
    read, and the seed gives no finding and no traceback."""

    def unit(self, files):
        root = tempfile.mkdtemp()
        git = ["git", "-C", root, "-c", "user.name=t", "-c", "user.email=t@t",
               "-c", "commit.gpgsign=false"]
        subprocess.run(["git", "init", "-q", root], check=True)
        subprocess.run(git + ["commit", "-q", "--allow-empty", "-m", "base"], check=True)
        for name, data in files.items():
            with open(os.path.join(root, name), "wb") as f:
                f.write(data)
        subprocess.run(git + ["add", "."], check=True)
        subprocess.run(git + ["commit", "-q", "-m", "fuzz: seeds"], check=True)
        return root

    def run_in(self, root):
        cwd = os.getcwd()
        os.chdir(root)
        try:
            with patch("sys.stdout", new_callable=__import__("io").StringIO) as out:
                code = apos.main(["check", "HEAD~1"])
            return code, out.getvalue()
        finally:
            os.chdir(cwd)

    def test_a_seed_alone_passes(self):
        code, out = self.run_in(self.unit({"seed": b"ab\xef\xbfcd\xffef\n"}))
        self.assertEqual((code, out), (0, ""))

    def test_a_possessive_beside_a_seed_is_found(self):
        root = self.unit({"seed": b"ab\xef\xbfcd\n", "doc.md": b"the prover\x27s key\n"})
        code, out = self.run_in(root)
        self.assertEqual(code, 1)
        self.assertIn("doc.md: the prover\x27s key", out)

# NONOS Operating System (AGPL-3.0-or-later)
"""check-apostrophe-s.py on upstream text: the vendored tree it names, with
an UPSTREAM.md that records a tag and a commit, skips the files directly in
it that its upstream-files block names, and only those; the same record in
any other directory, or short of a tag or a commit, skips nothing."""

import importlib.util
import os
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = importlib.util.spec_from_file_location("apos", os.path.join(HERE, "check-apostrophe-s.py"))
apos = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(apos)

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
        apos.listed.cache_clear()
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
        self.assertEqual(apos.VENDORED, ("userland/nonos_qjs/vendor",))

    def test_a_record_without_a_tag_or_a_commit_skips_nothing(self):
        paths = ["lib/vendor/engine.c", "lib/vendor/table.h"]
        for record in (RECORD.format(commit="not a commit"), RECORD.replace("`v1.2.0`", "none")):
            self.assertEqual(self.found(self.tree(record), paths), paths)

    def test_the_record_itself_is_checked(self):
        root = self.tree(RECORD.format(commit=COMMIT))
        line = [("lib/vendor/UPSTREAM.md", "the engine\x27s tag")]
        got = list(apos.findings([], line, root, ("lib/vendor",)))
        self.assertEqual(len(got), 1)


if __name__ == "__main__":
    unittest.main()

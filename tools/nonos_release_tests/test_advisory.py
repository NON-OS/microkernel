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
"""A security advisory is held to the history it names (REL-2): the fix on
main, the affected versions without it, the update with it, and the audit
item closed by the fix commit. Each test makes a small repository: v1, the
fix, v2."""

import importlib.util
import os
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = importlib.util.spec_from_file_location("advisory_check", os.path.join(HERE, "..", "..", "nonos-ci", "advisory_check.py"))
advisory = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(advisory)

NAME = "NONOS-SA-2027-001.md"


def text(fix, affected="v1", update="v2", item="NKA-2027-001", severity="high", ident="NONOS-SA-2027-001"):
    return (f"# {ident}: a title\n\n| Field | Value |\n|---|---|\n| Published | 2027-01-15 |\n"
            f"| Severity | {severity} |\n| Affected | {affected} |\n| Fixed in | {fix} |\n"
            f"| Update to | {update} |\n| Audit item | {item} |\n| Credit | none |\n\n"
            "## Impact\nmeasured.\n\n## Fix\nthe test.\n\n## Update\ntake v2.\n")


class Advisory(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = self.tmp.name
        env = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@t", GIT_COMMITTER_NAME="t",
                   GIT_COMMITTER_EMAIL="t@t", GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1")

        def g(*a):
            return subprocess.run(["git", *a], cwd=self.root, env=env, check=True, capture_output=True, text=True).stdout.strip()
        g("init", "-q", "-b", "main")
        g("commit", "-q", "--allow-empty", "-m", "base")
        g("tag", "v1")
        g("commit", "-q", "--allow-empty", "-m", "kernel: the fix\n\nFixes: NKA-2027-001")
        self.fix = g("rev-parse", "HEAD")
        g("tag", "v2")
        g("commit", "-q", "--allow-empty", "-m", "later")

    def tearDown(self):
        self.tmp.cleanup()

    def check(self, body, name=NAME):
        return advisory.problems(name, body, self.root, "main")

    def test_a_complete_advisory_holds(self):
        self.assertEqual(self.check(text(self.fix)), [])
        self.assertEqual(self.check(text(self.fix, item="none")), [])

    def test_an_affected_version_that_holds_the_fix_is_refused(self):
        self.assertIn("Affected v2 already holds the fix", self.check(text(self.fix, affected="v1, v2")))

    def test_an_update_without_the_fix_is_refused(self):
        self.assertEqual(len(self.check(text(self.fix, update="v1"))), 1)
        self.assertEqual(len(self.check(text(self.fix, update="v9"))), 1)

    def test_a_short_or_unknown_fix_is_refused(self):
        self.assertEqual(len(self.check(text(self.fix[:12]))), 1)
        self.assertEqual(len(self.check(text("0" * 40))), 1)

    def test_an_audit_item_the_fix_does_not_close_is_refused(self):
        self.assertEqual(len(self.check(text(self.fix, item="NKA-2027-002"))), 1)

    def test_the_heading_must_name_the_file(self):
        self.assertEqual(len(self.check(text(self.fix, ident="NONOS-SA-2027-002"))), 1)

    def test_a_missing_field_or_section_is_refused(self):
        self.assertIn("no Severity field", self.check(text(self.fix).replace("| Severity | high |\n", "")))
        self.assertIn("no Fix section, or an empty one", self.check(text(self.fix).replace("the test.", "")))

    def test_an_unknown_severity_is_refused(self):
        self.assertEqual(len(self.check(text(self.fix, severity="severe"))), 1)


if __name__ == "__main__":
    unittest.main()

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
"""deps.py: the forms of DEPS are evaluated and nothing else is run; each
entry is a pinned git commit or a cipd package; a condition is taken for
the build host."""

import unittest

from nonos_dart import deps, fake_tree


class Load(unittest.TestCase):
    def test_the_fake_deps(self):
        env, entries = deps.load(fake_tree.DEPS % fake_tree.REVS)
        by = {e["path"]: e for e in entries}
        self.assertEqual(env["dart_root"], "sdk")
        self.assertEqual(by["third_party/zlib"]["url"],
                         "https://chromium.googlesource.com/chromium/src/third_party/zlib.git")
        self.assertEqual(by["third_party/zlib"]["rev"], "1" * 40)
        self.assertEqual(by["third_party/pkg/http"]["rev"], "3" * 40)
        self.assertEqual(by["third_party/flute"]["condition"], "checkout_flute")
        self.assertEqual(by["buildtools/linux-x64/clang"]["type"], "cipd")
        self.assertIsNone(by["buildtools/linux-x64/clang"]["rev"])

    def test_a_call_is_never_run(self):
        with self.assertRaisesRegex(deps.DepsError, "Call"):
            deps.load('vars = {}\ndeps = {"sdk/a": open("/etc/passwd").read()}')

    def test_a_var_that_is_not_there_is_refused(self):
        with self.assertRaisesRegex(deps.DepsError, "names no var"):
            deps.load('vars = {}\ndeps = {"sdk/a": Var("git") + "/a@' + "1" * 40 + '"}')

    def test_a_git_entry_not_pinned_to_a_commit_is_refused(self):
        with self.assertRaisesRegex(deps.DepsError, "not pinned to a commit"):
            deps.load('deps = {"sdk/a": "https://x/a.git@main"}')
        with self.assertRaisesRegex(deps.DepsError, "not pinned to a commit"):
            deps.load('deps = {"sdk/a": "https://x/a.git"}')

    def test_an_entry_outside_the_root_is_refused(self):
        with self.assertRaisesRegex(deps.DepsError, "not under sdk/"):
            deps.load('deps = {"other/a": "https://x/a.git@' + "1" * 40 + '"}')

    def test_another_dep_type_is_refused(self):
        with self.assertRaisesRegex(deps.DepsError, "is not git or cipd"):
            deps.load('deps = {"sdk/a": {"dep_type": "gcs"}}')

    def test_no_deps_is_refused(self):
        with self.assertRaisesRegex(deps.DepsError, "no deps"):
            deps.load("vars = {}")


class Holds(unittest.TestCase):
    def test_conditions_of_the_build_host(self):
        env = {"checkout_flute": False, "download_reclient": True}
        self.assertTrue(deps.holds(None, env))
        self.assertTrue(deps.holds("host_os == 'linux' and host_cpu == 'x64'", env))
        self.assertTrue(deps.holds("host_os == linux", env))
        self.assertFalse(deps.holds("host_os == mac", env))
        self.assertFalse(deps.holds("checkout_flute", env))
        self.assertTrue(deps.holds("not checkout_flute", env))
        self.assertTrue(deps.holds("checkout_flute or download_reclient", env))
        self.assertTrue(deps.holds("host_os != 'win'", env))
        self.assertFalse(deps.holds("download_reclient and checkout_win", env))

    def test_an_unknown_name_alone_is_refused(self):
        with self.assertRaisesRegex(deps.DepsError, "is no var"):
            deps.holds("download_everything", {})

    def test_another_form_is_refused(self):
        with self.assertRaisesRegex(deps.DepsError, "not a form of a condition"):
            deps.holds("host_os in ['linux']", {})


if __name__ == "__main__":
    unittest.main()

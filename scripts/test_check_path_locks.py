#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""check_path_locks against small trees built here: a lock that lists a
path dependency passes, one that drops it fails, and a git package of the
same name as a path crate neither hides nor stands in for it.

    python3 -m unittest scripts/test_check_path_locks.py
"""
import pathlib
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import check_path_locks  # noqa: E402

GIT = 'source = "git+https://example.invalid/pool.git?rev=1#1"\n'


def tree(root: pathlib.Path, lock_hd: str) -> pathlib.Path:
    """app depends on hd by path; hd depends on hash by path."""
    for name, deps in (("app", '[dependencies]\nhd = { path = "../hd" }\n'),
                       ("hd", '[dependencies]\nhash = { path = "../hash" }\n'), ("hash", "")):
        (root / name).mkdir()
        (root / name / "Cargo.toml").write_text(f'[package]\nname = "{name}"\n' + deps)
    lock = root / "app" / "Cargo.lock"
    lock.write_text('[[package]]\nname = "app"\ndependencies = ["hd"]\n\n'
                    '[[package]]\nname = "hash"\n\n' + lock_hd)
    return lock


class PathLocks(unittest.TestCase):
    def check(self, lock_hd: str) -> list:
        with tempfile.TemporaryDirectory() as d:
            return check_path_locks.check(tree(pathlib.Path(d), lock_hd))

    def test_a_lock_listing_the_path_dependency_passes(self):
        self.assertEqual(self.check('[[package]]\nname = "hd"\ndependencies = ["hash"]\n'), [])

    def test_a_lock_dropping_the_path_dependency_fails(self):
        bad = self.check('[[package]]\nname = "hd"\n')
        self.assertEqual(len(bad), 1)
        self.assertIn("hd does not list its path dependency hash", bad[0])

    def test_a_git_package_of_the_same_name_after_it_does_not_hide_it(self):
        both = '[[package]]\nname = "hd"\ndependencies = ["hash"]\n\n[[package]]\nname = "hd"\n' + GIT
        self.assertEqual(self.check(both), [])

    def test_a_git_package_of_the_same_name_does_not_stand_in_for_it(self):
        bad = self.check('[[package]]\nname = "hd"\n' + GIT)
        self.assertEqual(len(bad), 1)
        self.assertIn("no package hd", bad[0])


if __name__ == "__main__":
    unittest.main()

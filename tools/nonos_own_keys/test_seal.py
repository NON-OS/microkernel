# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The seal and the development keys of make image: it refuses to sign with
them, by their place or as a copy, and says which file it is."""

import os
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import nonos_own_keys as own
from nonos_seal import keys


class Refused(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(d.name)
        Path(own.FOLDER).mkdir()
        Path(own.FOLDER, "signing_key_v1.bin").write_bytes(b"\1" * 32)
        Path(own.FOLDER, "device_policy_p256.pem").write_bytes(b"own policy")
        for path in (keys.SIGNING_KEY, keys.DEVICE_POLICY, keys.ENROLL_KEY):
            Path(path).parent.mkdir(parents=True, exist_ok=True)
            Path(path).write_bytes(b"release " + path.encode())

    def said(self):
        with self.assertRaises(SystemExit) as e:
            keys.refuse_own()
        return str(e.exception)

    def test_the_seal_names_the_same_folder(self):
        self.assertEqual(keys.OWN_KEYS, own.FOLDER)

    def test_the_keys_of_a_release_pass(self):
        with mock.patch.dict(os.environ, {"NONOS_OWN_KEYS": "0"}):
            self.assertIsNone(keys.refuse_own())

    def test_a_key_of_the_folder_is_refused(self):
        with mock.patch.object(keys, "SIGNING_KEY", f"{own.FOLDER}/signing_key_v1.bin"):
            self.assertIn("a development key of make image", self.said())
        with mock.patch.object(keys, "ENROLL_KEY", f"{own.FOLDER}/not-made-yet"):
            self.assertIn("not-made-yet", self.said(), "the place alone is enough")

    def test_a_link_to_one_and_a_copy_of_one_are_refused(self):
        os.unlink(keys.SIGNING_KEY)
        os.symlink(os.path.abspath(f"{own.FOLDER}/signing_key_v1.bin"), keys.SIGNING_KEY)
        self.assertIn(keys.SIGNING_KEY, self.said())
        os.unlink(keys.SIGNING_KEY)
        Path(keys.DEVICE_POLICY).write_bytes(b"own policy")
        said = self.said()
        self.assertIn(keys.DEVICE_POLICY, said)
        self.assertNotIn("own policy", said)

    def test_the_build_mode_of_an_own_image_is_refused(self):
        with mock.patch.dict(os.environ, {"NONOS_OWN_KEYS": "1"}):
            self.assertIn("an image of your own", self.said())

    def test_the_first_check_of_a_seal_asks(self):
        with mock.patch.object(keys, "refuse_own", side_effect=SystemExit("asked")), self.assertRaisesRegex(SystemExit, "asked"):
            keys.guard(release=True)


if __name__ == "__main__":
    unittest.main()

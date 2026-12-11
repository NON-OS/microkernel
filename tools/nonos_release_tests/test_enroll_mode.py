# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Seal preflight owns proof selection before keys are handled."""

import os
import unittest
from unittest.mock import patch

from nonos_seal import keys


@patch.object(keys.subprocess, "run")
@patch.object(keys, "enrollment")
class EnrollmentModeTests(unittest.TestCase):
    def test_preflight_refuses_inherited_path_only_mode(self, enrollment, git):
        git.return_value.stdout = ""
        for release in (False, True):
            with self.subTest(release=release), patch.dict(os.environ, {"NONOS_ENROLL_PATHS": "1"}):
                with self.assertRaisesRegex(SystemExit, "selected profile"):
                    keys.guard(release)
                enrollment.assert_not_called()
                git.assert_not_called()

    def test_preflight_keeps_full_proof_mode(self, enrollment, git):
        git.return_value.stdout = ""
        with patch.dict(os.environ, {"NONOS_ENROLL_PATHS": "0"}):
            keys.guard(True)
        enrollment.assert_called_once_with(True)
        git.assert_called_once()

    def test_staging_accepts_mode_selected_after_preflight(self, enrollment, git):
        git.return_value.stdout = ""
        with patch.dict(os.environ, {"NONOS_ENROLL_PATHS": "1"}):
            keys.guard()
        enrollment.assert_not_called()
        git.assert_called_once()

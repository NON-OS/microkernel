# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Exercise the full suite link inputs without compiling one program per case."""

import shlex
import subprocess
import tempfile
import unittest
from pathlib import Path

LINK_INPUTS = Path(__file__).resolve().parents[2] / "userland/nonos_libcxx/test/link-inputs.sh"


class LinkLists(unittest.TestCase):
    def test_collection_and_response_file_do_not_expand_large_argv(self):
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work) / ('suite with "quotes" and \\ slash ' + 'x' * 180)
            folder = folder / ("nested " + "x" * 180)
            folder.mkdir(parents=True)
            results = Path(work) / "built.txt"
            paths = []
            expected = []
            for index in reversed(range(6400)):
                name = f"case_{index:05d}"
                obj = folder / f"{name}.o"
                obj.touch()
                row = f"std/{name}\t{name}\t0\n"
                obj.with_suffix(".line").write_text(row)
                paths.append(str(obj))
                expected.append(row)

            subprocess.run(["bash", LINK_INPUTS, folder, results], check=True)

            self.assertEqual(results.read_text(), "".join(sorted(expected)))
            self.assertEqual(
                shlex.split((folder / "link.rsp").read_text()),
                sorted(paths),
            )

    def test_refuses_when_no_case_compiled(self):
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            result = subprocess.run(
                ["bash", LINK_INPUTS, folder, folder / "built.txt"],
                capture_output=True, text=True,
            )
            self.assertEqual(result.returncode, 1)
            self.assertIn("no case compiled", result.stderr)

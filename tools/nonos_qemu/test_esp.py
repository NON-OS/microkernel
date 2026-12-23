# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""An image of your own boots from what make image packed: the EFI system
partition as it stands beside the data disk with the store, on the machine and
in the folder asked for."""

import contextlib
import io
import os
import sys
import tempfile
import unittest
import unittest.mock

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from nonos_qemu import __main__ as launcher, x86  # noqa: E402


class Esp(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.dir = d.name
        self.esp, self.data = os.path.join(d.name, "esp"), os.path.join(d.name, "data.img")
        os.mkdir(self.esp)
        with open(self.data, "wb") as f:
            f.write(b"store")
        self.vars = os.path.join(d.name, "vars.fd")
        open(self.vars, "wb").close()

    def run_(self, *argv):
        """The QEMU line of a boot, or the words it was refused with."""
        said = io.StringIO()
        env = {"OVMF": "code.fd", "OVMF_VARS": self.vars}
        with unittest.mock.patch.object(sys, "argv", ["nonos-qemu", *argv]), unittest.mock.patch.dict(os.environ, env), \
                unittest.mock.patch.object(x86, "launch", lambda cmd, *_: self.lines.append(cmd) or 0), \
                contextlib.redirect_stderr(said), contextlib.redirect_stdout(io.StringIO()):
            self.lines = []
            try:
                launcher.main()
            except SystemExit as e:
                if not self.lines:
                    return f"{said.getvalue()}{e.code}"
        return " ".join(self.lines[0])

    def test_it_starts_the_partition_and_the_store_as_they_stand(self):
        state = os.path.join(self.dir, "state")
        line = self.run_("--esp", self.esp, "--data-disk", self.data, "--state", state, "--lane", "iommu=intel", "--lane", "data=ahci")
        self.assertIn(f"file=fat:rw:{self.esp}", line)
        self.assertIn(f"file={self.data},if=none,id=vd0", line)
        self.assertIn("-device ide-hd,bus=ide.2,serial=NONOS-DATA,drive=vd0", line)
        self.assertIn("-device intel-iommu,intremap=on", line)
        self.assertIn(os.path.join(state, "OVMF_VARS.fd"), line)
        with open(self.data, "rb") as f:
            self.assertEqual(f.read(), b"store", "nothing is laid on it")

    def test_a_part_that_is_missing_is_named(self):
        self.assertIn("go together", self.run_("--esp", self.esp))
        gone = self.run_("--esp", self.esp + "x", "--data-disk", self.data, "--state", self.dir)
        self.assertIn("make image packs it", gone)
        for word in (["--stick"], ["--fresh"], ["--image", "a.img"], ["--model", "auto"]):
            self.assertIn("as it stands", self.run_("--esp", self.esp, "--data-disk", self.data, *word), word)


if __name__ == "__main__":
    unittest.main()

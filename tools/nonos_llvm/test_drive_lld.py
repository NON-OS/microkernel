# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The link job of cc-test runs ld.lld in its process (userland/nonos_llvm/
cc/drive.cpp). lld recovers from a fatal error only inside crash recovery;
without it, lld ends the whole process. userland/nonos_rustc/test/
link_proof.sh runs the same call with lld 21.1.8 and a cut object."""

import unittest
from pathlib import Path

DRIVE = Path(__file__).resolve().parents[2] / "userland/nonos_llvm/cc/drive.cpp"


class DriveLld(unittest.TestCase):
    def test_lld_runs_inside_crash_recovery(self):
        src = DRIVE.read_text()
        call = src.index("lld::Result r = lld::lldMain(")
        self.assertLess(src.index("llvm::CrashRecoveryContext::Enable();"), call)
        self.assertLess(call, src.index("llvm::CrashRecoveryContext::Disable();"))
        self.assertLess(call, src.index("lld_can_run = r.canRunAgain;"))


if __name__ == "__main__":
    unittest.main()

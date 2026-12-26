# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Each rule of nonos_own_keys and of the seal about it, broken (mutants.json), must fail
their suites:
each mutant is applied to a copy of the package, whose unmutated copy must
pass, and a mutant that no longer applies exactly once fails too, so none
rots into testing nothing."""

import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
MUTANTS = json.loads((HERE / "mutants.json").read_text())


def suite(tree: Path) -> int:
    try:
        return subprocess.run([sys.executable, "-B", "-m", "unittest", "nonos_own_keys.test_keys", "nonos_own_keys.test_seal"],
                              cwd=tree / "tools", stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                              check=False, timeout=120).returncode
    except subprocess.TimeoutExpired:
        return 1


@unittest.skipUnless(shutil.which("openssl"), "test_keys, which kills most of them, needs openssl")
class Mutants(unittest.TestCase):
    def test_each_mutant_applies_once_and_the_suite_kills_it(self):
        with tempfile.TemporaryDirectory() as d:
            tree = Path(d)
            for name in ("nonos_own_keys", "nonos_seal"):
                shutil.copytree(ROOT / "tools" / name, tree / "tools" / name, ignore=shutil.ignore_patterns("__pycache__"))
            for name in ("tools/nonos-own-keys", ".gitignore", "mk/00-config.mk", "nonos-bootloader/build_trust/key_class.rs",
                         "nonos-data/trust/keys/kernel_signing_ed25519.pub", "nonos-data/trust/keys/kernel_mldsa65.pub"):
                (tree / name).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(ROOT / name, tree / name)
            subprocess.run(["git", "init", "-q", tree], check=True)
            self.assertEqual(suite(tree), 0, "the unmutated copy fails")
            stale, survivors = [], []
            for m in MUTANTS:
                path = tree / m["file"]
                text = path.read_text()
                if text.count(m["old"]) != 1:
                    stale.append(m["name"])
                    continue
                path.write_text(text.replace(m["old"], m["new"]))
                survivors += [m["name"]] if suite(tree) == 0 else []
                path.write_text(text)
            self.assertEqual((stale, survivors), ([], []), "(no longer apply once, survive)")


if __name__ == "__main__":
    unittest.main()

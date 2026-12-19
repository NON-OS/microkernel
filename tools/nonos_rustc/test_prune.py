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
import hashlib
import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

from nonos_rustc import pins, procmacro, prune

LOCK = """version = 4

[[package]]
name = "app"
version = "0.1.0"
dependencies = [{deps}]
"""


def vendored(root, name, body, lib="[lib]\npath = \"src/lib.rs\"\n"):
    """vendor/NAME-1.0.0 of crate `name` with lib.rs `body`, a tests/ cargo
    reads only to test it, the [lib] cargo publish writes unless `lib` says
    otherwise, and the checksums of a cargo vendor; returns the lock entry."""
    top = root / "vendor" / f"{name}-1.0.0"
    for rel, text in (("Cargo.toml", f'[package]\nname = "{name}"\nversion = "1.0.0"\nedition = "2021"\n\n{lib}'),
                      ("src/lib.rs", body), ("tests/t.rs", "#[test]\nfn t() {}\n")):
        (top / rel).parent.mkdir(parents=True, exist_ok=True)
        (top / rel).write_text(text)
    files = {r: hashlib.sha256((top / r).read_bytes()).hexdigest() for r in ("Cargo.toml", "src/lib.rs", "tests/t.rs")}
    sum_ = hashlib.sha256(name.encode()).hexdigest()
    (top / ".cargo-checksum.json").write_text(json.dumps({"files": files, "package": sum_}))
    return (f'\n[[package]]\nname = "{name}"\nversion = "1.0.0"\n'
            f'source = "registry+https://github.com/rust-lang/crates.io-index"\nchecksum = "{sum_}"\n')


def workspace(root):
    """A crate that takes `used` everywhere and `win` on Windows alone,
    both vendored as vendor.py leaves them."""
    (root / "src").mkdir(parents=True)
    (root / "src/main.rs").write_text("fn main() { println!(\"{}\", used::word()); }\n")
    (root / "Cargo.toml").write_text('[package]\nname = "app"\nversion = "0.1.0"\nedition = "2021"\n\n'
                                     '[dependencies]\nused = "1"\n\n[target.\'cfg(windows)\'.dependencies]\nwin = "1"\n')
    entries = vendored(root, "used", 'pub fn word() -> &\'static str { "kept" }\n')
    entries += vendored(root, "win", "compile_error!(\"built off Windows\");\n")
    (root / "Cargo.lock").write_text(LOCK.format(deps='\n "used",\n "win",\n') + entries)
    (root / ".cargo").mkdir()
    (root / ".cargo/config.toml").write_text('[source.crates-io]\nreplace-with = "v"\n\n[source.v]\ndirectory = "vendor"\n')


class PruneTest(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(subprocess.run, ["rm", "-rf", str(self.tmp)], check=True)
        workspace(self.tmp / "crate")

    def test_a_crate_off_the_target_keeps_its_manifest_and_checksums_alone(self):
        prune.copy(self.tmp / "crate", self.tmp / "out", {"used-1.0.0"})
        win = self.tmp / "out/vendor/win-1.0.0"
        self.assertEqual(sorted(os.listdir(win)), [".cargo-checksum.json", "Cargo.toml"])
        self.assertEqual((win / ".cargo-checksum.json").read_bytes(),
                         (self.tmp / "crate/vendor/win-1.0.0/.cargo-checksum.json").read_bytes())

    def test_a_built_crate_drops_its_tests_and_their_checksums(self):
        prune.copy(self.tmp / "crate", self.tmp / "out", {"used-1.0.0"})
        used = self.tmp / "out/vendor/used-1.0.0"
        self.assertFalse((used / "tests").exists())
        sums = json.loads((used / ".cargo-checksum.json").read_text())
        self.assertEqual(sorted(sums["files"]), ["Cargo.toml", "src/lib.rs"])
        self.assertIn(f'"package":"{hashlib.sha256(b"used").hexdigest()}"', (used / ".cargo-checksum.json").read_text())

    def test_a_crate_off_the_target_that_names_no_lib_is_carried_whole(self):
        vendored(self.tmp / "crate", "win", "", lib="")
        prune.copy(self.tmp / "crate", self.tmp / "out", {"used-1.0.0"})
        self.assertTrue((self.tmp / "out/vendor/win-1.0.0/tests/t.rs").is_file())

    def test_a_crate_the_build_takes_that_is_not_vendored_is_refused(self):
        with self.assertRaises(SystemExit):
            prune.copy(self.tmp / "crate", self.tmp / "out", {"used-1.0.0", "gone-1.0.0"})
        self.assertFalse((self.tmp / "out").exists())

    def test_cargo_builds_the_cut_crate_offline_and_leaves_out_the_windows_one(self):
        meta = procmacro.metadata(self.tmp / "crate", "x86_64-unknown-linux-gnu")
        self.assertEqual(prune.built(meta), {"used-1.0.0"})
        prune.copy(self.tmp / "crate", self.tmp / "out", prune.built(meta))
        run = subprocess.run(["cargo", "run", "-q", "--offline", "--locked"], cwd=self.tmp / "out",
                             env=pins.toolchain_env(os.environ), capture_output=True, text=True)
        self.assertEqual((run.returncode, run.stdout), (0, "kept\n"), run.stderr)


if __name__ == "__main__":
    unittest.main()

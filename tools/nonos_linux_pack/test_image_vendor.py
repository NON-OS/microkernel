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
"""The vendored source an image ships: the program and each crate its lock
names, each held to its pin, laid as cargo vendor lays them, with crates.io
pointed at the folder; a crate that is not its checksum, or that holds a
link or a path out of its folder, is refused. No network: the crates are
made here."""

import hashlib
import io
import json
import tarfile
import tempfile
import tomllib
import unittest
from pathlib import Path

from . import image_vendor


def crate(tag, files, link=None):
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w:gz") as t:
        for name, data in files.items():
            info = tarfile.TarInfo(f"{tag}/{name}")
            info.size = len(data)
            t.addfile(info, io.BytesIO(data))
        if link:
            info = tarfile.TarInfo(f"{tag}/{link}")
            info.type = tarfile.SYMTYPE
            info.linkname = "/etc/passwd"
            t.addfile(info)
    return buf.getvalue()


APP = crate("app-1.0.0", {"Cargo.toml": b"[package]\nname='app'\n", "src/main.rs": b"fn main(){}\n"})
DEP = crate("dep-0.2.0", {"Cargo.toml": b"[package]\nname='dep'\n", "src/lib.rs": b"\n"})
SHA = lambda b: hashlib.sha256(b).hexdigest()
LOCK = f"""version = 4

[[package]]
name = "app"
version = "1.0.0"

[[package]]
name = "dep"
version = "0.2.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "{SHA(DEP)}"
"""


class Vendor(unittest.TestCase):
    def setUp(self):
        self.dir = Path(tempfile.mkdtemp())
        self.sources = self.dir / "sources.txt"
        self.sources.write_text(f"app https://static.crates.io/crates/app/app-1.0.0.crate {SHA(APP)} MIT\n")
        self.served = {"app": APP, "dep": DEP}

    def get(self, url):
        return self.served[url.rsplit("/", 2)[1]]

    def lay(self, lock=LOCK):
        return image_vendor.lay("app", "1.0.0", lock, self.dir / "out", self.dir / "cache", self.get, self.sources)

    def test_the_program_and_its_crates_are_laid_as_cargo_vendor_lays_them(self):
        root = self.lay()
        self.assertEqual(root, self.dir / "out/usr/src/app-1.0.0")
        self.assertEqual((root / "src/main.rs").read_bytes(), b"fn main(){}\n")
        self.assertEqual((root / "Cargo.lock").read_text(), LOCK)
        config = tomllib.loads((root / ".cargo/config.toml").read_text())
        self.assertEqual(config["source"]["crates-io"]["replace-with"], "vendored-sources")
        self.assertEqual(config["source"]["vendored-sources"]["directory"], "vendor")
        sums = json.loads((root / "vendor/dep-0.2.0/.cargo-checksum.json").read_text())
        self.assertEqual(sums["package"], SHA(DEP))
        self.assertEqual(sums["files"]["src/lib.rs"], SHA(b"\n"))
        self.assertTrue((self.dir / "cache/dep-0.2.0.crate").is_file(), "kept for the next run")

    def test_a_crate_that_is_not_its_lock_s_checksum_is_refused(self):
        self.served["dep"] = crate("dep-0.2.0", {"src/lib.rs": b"evil\n"})
        with self.assertRaisesRegex(ValueError, "dep 0.2.0: not the crate its lock pins"):
            self.lay()

    def test_the_program_is_held_to_its_pin_in_the_sources(self):
        self.served["app"] = crate("app-1.0.0", {"src/main.rs": b"other\n"})
        with self.assertRaisesRegex(ValueError, "app 1.0.0: not the crate"):
            self.lay()
        self.sources.write_text("")
        with self.assertRaisesRegex(ValueError, "no pin"):
            self.lay()

    def test_a_link_in_a_crate_is_refused(self):
        bad = crate("dep-0.2.0", {"src/lib.rs": b"\n"}, link="src/x")
        self.served["dep"] = bad
        with self.assertRaisesRegex(ValueError, "not a file of dep-0.2.0"):
            self.lay(LOCK.replace(SHA(DEP), SHA(bad)))

    def test_ripgrep_15_is_pinned_and_its_lock_is_in_the_tree(self):
        self.assertEqual(image_vendor.pinned("ripgrep", "15.2.0"),
                         "a30750b6d0743bfdd2656ebbaf4555aa278c43144b84bc389bcbfa399485ec71")
        lock = tomllib.loads((image_vendor.ROOT / "tools/nix/locks/ripgrep-15.2.0.Cargo.lock").read_text())
        self.assertTrue(all("checksum" in p for p in lock["package"] if p["name"] != "ripgrep"))


if __name__ == "__main__":
    unittest.main()

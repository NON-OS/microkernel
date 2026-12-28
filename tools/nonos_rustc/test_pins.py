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
"""pins.py against the other places that name the same things: the
nightly of rust-toolchain.toml, the ripgrep crate of tools/nix/sources.txt
and its kept lock, the fetches of tools/nix/capsules.nix, the trees of the
Rust source the build reads, and the tool packages the Nix build of
rustc-test imports."""

import re
import unittest
from pathlib import Path

from nonos_rustc import pins, source

ROOT = Path(__file__).resolve().parents[2]


class Pins(unittest.TestCase):
    def test_the_source_is_of_the_nightly_of_the_tree(self):
        text = (ROOT / "rust-toolchain.toml").read_text()
        self.assertIn(f'channel = "nightly-{pins.RUST_DATE}"', text)
        self.assertIn(f"/dist/{pins.RUST_DATE}/", pins.RUSTC_SRC_URL)

    def test_ripgrep_is_the_crate_the_linux_userland_pins(self):
        line = next(l for l in (ROOT / "tools/nix/sources.txt").read_text().splitlines()
                    if l.startswith("ripgrep "))
        # The URL and the sha256; the licence column follows them.
        self.assertEqual(line.split()[1:3], [pins.RIPGREP_URL, pins.RIPGREP_SHA256])
        lock = (ROOT / pins.RIPGREP_LOCK).read_text()
        self.assertIn(f'name = "ripgrep"\nversion = "{pins.RIPGREP_VERSION}"', lock)

    def test_the_nix_build_fetches_the_same_bytes(self):
        text = (ROOT / "tools/nix/capsules.nix").read_text()
        for url, sha in ((pins.RUSTC_SRC_URL, pins.RUSTC_SRC_SHA256), (pins.RIPGREP_URL, pins.RIPGREP_SHA256)):
            m = re.search(re.escape(f'url = "{url}";') + r'\s*sha256 = "([0-9a-f]{64})";', text)
            self.assertIsNotNone(m, url)
            self.assertEqual(m.group(1), sha)
        self.assertIn(f'outputHash = "{pins.VENDOR_SHA256}";', text)
        self.assertIn(f"$TMPDIR/dl/{pins.VENDOR_TARBALL}", text)
        self.assertIn(f"$TMPDIR/dl/{pins.RUSTC_SRC_TARBALL}", text)

    def test_digests_are_lowercase_sha256(self):
        for d in (pins.RUSTC_SRC_SHA256, pins.RIPGREP_SHA256, pins.VENDOR_SHA256):
            self.assertRegex(d, r"^[0-9a-f]{64}$")
        self.assertRegex(pins.RUST_COMMIT, r"^[0-9a-f]{40}$")

    def test_the_trees_rustc_builds_from_are_kept(self):
        top = pins.RUSTC_SRC
        for tree in ("compiler/rustc/src/main.rs", "library/std/src/lib.rs", "src/bootstrap/src/lib.rs",
                     "src/llvm-project/llvm/CMakeLists.txt", "src/llvm-project/lld/ELF/Driver.cpp",
                     "src/llvm-project/libunwind/src/libunwind.cpp", "vendor/libc-0.2.0/src/lib.rs",
                     "src/tools/cargo/src/bin/cargo/main.rs", "src/doc/man/rustc.1",
                     "src/doc/man/rustdoc.1", "src/etc/third-party/README.txt", "LICENSES/MIT.txt", "x.py"):
            self.assertEqual(source.kept(f"{top}/{tree}"), tree)
        for tree in ("tests/ui/a.rs", "src/llvm-project/clang/lib/a.cpp", "src/gcc/a.c",
                     "src/llvm-project/llvm/test/a.ll"):
            self.assertIsNone(source.kept(f"{top}/{tree}"), tree)
        self.assertIsNone(source.kept("elsewhere/compiler/a.rs"))

    def test_the_crate_members_are_those_of_its_top(self):
        top = f"ripgrep-{pins.RIPGREP_VERSION}"
        self.assertEqual(source.in_crate(f"{top}/src/main.rs"), "src/main.rs")
        self.assertIsNone(source.in_crate(f"{top}/"))
        self.assertIsNone(source.in_crate("other/src/main.rs"))

    def test_the_change_id_is_a_number(self):
        self.assertTrue(re.fullmatch(r"[0-9]+", str(pins.CHANGE_ID)))

    def test_the_nix_build_holds_every_tool_package_it_imports(self):
        found, todo = {"nonos_rustc"}, ["nonos_rustc"]
        while todo:
            for f in (ROOT / "tools" / todo.pop()).glob("*.py"):
                if f.name.startswith("test_"):
                    continue
                for m in re.findall(r"^\s*(?:from|import) (nonos_\w+)", f.read_text(), re.M):
                    if m not in found:
                        found.add(m)
                        todo.append(m)
        text = (ROOT / "tools/nix/capsules.nix").read_text()
        paths = re.search(r"rustcTest = .*?src = src\.(?:paths|recipe) \[(.*?)\];", text, re.S).group(1)
        self.assertEqual(found, {"nonos_llvm", "nonos_ruby", "nonos_rust_musl", "nonos_rustc", "nonos_source_fetch"})
        for m in found:
            self.assertIn(f'"tools/{m}"', paths, m)

    def test_the_build_has_the_perl_the_openssl_of_cargo_configures_with(self):
        text = (ROOT / "tools/nix/capsules.nix").read_text()
        tools = re.search(r"rustcTest = .*?nativeBuildInputs = \[(.*?)\];", text, re.S).group(1)
        self.assertIn("pkgs.perl", tools.split())


if __name__ == "__main__":
    unittest.main()

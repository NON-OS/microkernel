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
"""The bootstrap.toml of the recipe: what it asks of the Rust bootstrap,
and the check of its keys against the bootstrap.example.toml of a tree."""

import tomllib
import unittest
from pathlib import Path

from nonos_rustc import bootstrap, pins

EXAMPLE = """# a comment line:
#     [build]
#change-id = <latest>
[llvm]
#link-shared = false
#llvm.targets = "X86"
# =====
[target.x86_64-unknown-linux-gnu]
#cc = "cc" (path)
"""


class Bootstrap(unittest.TestCase):
    def setUp(self):
        tools = ("llvm-config", "lto", "remarks-shlib", "gold", "llvm-shlib", "llvm-exegesis", "llc")
        self.doc = tomllib.loads(bootstrap.text("/m", "/c", "/b/ar", "/b/ranlib", 2, "/n", tools))

    def test_the_host_is_the_musl_triple_on_the_nonos_c_library(self):
        self.assertEqual(self.doc["build"]["host"], [pins.HOST])
        self.assertEqual(self.doc["build"]["target"], [pins.HOST, pins.TARGET])
        host = self.doc["target"][pins.HOST]
        self.assertEqual((host["cc"], host["cxx"], host["linker"]), ("/m/nonos-cc", "/c/nonos-c++", "/c/nonos-c++"))
        self.assertEqual(host["musl-root"], "/m/sysroot")
        self.assertIs(host["crt-static"], True)

    def test_llvm_is_static_with_two_back_ends_and_nothing_the_sysroot_lacks(self):
        llvm = self.doc["llvm"]
        self.assertIs(llvm["link-shared"], False)
        self.assertEqual(llvm["targets"], "X86;AArch64")
        self.assertIs(llvm["plugins"], False)
        self.assertEqual(set(llvm["build-config"].values()), {"OFF"})
        self.assertIn("LLVM_ENABLE_ZLIB", llvm["build-config"])
        self.assertIn("LLVM_TOOL_LLVM_EXEGESIS_BUILD", llvm["build-config"])

    def test_llvm_builds_no_shared_object_and_no_tool_but_llvm_config(self):
        config = self.doc["llvm"]["build-config"]
        for key in ("LLVM_INCLUDE_UTILS", "LLVM_INCLUDE_EXAMPLES", "LLVM_INCLUDE_TESTS",
                    "LLVM_INCLUDE_BENCHMARKS", "LLVM_INCLUDE_DOCS", "LLVM_BUILD_LLVM_DYLIB",
                    "LLVM_LINK_LLVM_DYLIB", "LLVM_BUILD_LLVM_C_DYLIB", "LLVM_ENABLE_PLUGINS",
                    "LLVM_ENABLE_BINDINGS", "LLVM_TOOL_LTO_BUILD", "LLVM_TOOL_REMARKS_SHLIB_BUILD",
                    "LLVM_TOOL_GOLD_BUILD", "LLVM_TOOL_LLVM_SHLIB_BUILD", "LLVM_TOOL_LLC_BUILD"):
            self.assertEqual(config.get(key), "OFF", key)
        for key in ("LLVM_TOOL_LLVM_CONFIG_BUILD", "LLVM_INCLUDE_TOOLS", "LLVM_BUILD_TOOLS",
                    "LLVM_BUILD_UTILS"):
            self.assertNotIn(key, config)

    def test_std_gives_its_own_memcpy_and_rustix_takes_libc(self):
        rust = self.doc["rust"]
        self.assertIn("compiler-builtins-mem", rust["std-features"])
        self.assertIn("panic-unwind", rust["std-features"])
        self.assertEqual(rust["rustflags"], ["--cfg", "rustix_use_libc"])
        self.assertIs(rust["lld"], True)

    def test_the_host_links_the_start_files_of_the_nonos_c_library_alone(self):
        # rustc added its musl rcrt1.o and crti.o beside the crt1.o and crti.o
        # nonos-c++ links, and the link of rustc-main failed on _start twice.
        host = self.doc["target"][pins.HOST]
        self.assertEqual(host["rustflags"], ["--cfg", "rustix_use_libc", "-Clink-self-contained=no"])

    def test_libcxx_is_asked_of_the_crossed_host_alone(self):
        # use-libcxx reaches the stage 1 rustc_llvm of the build machine too,
        # whose LLVM is on its own C++ library: without the patch that link
        # asks -lc++, which the build machine does not have.
        self.assertIs(self.doc["llvm"]["use-libcxx"], True)
        self.assertNotEqual(self.doc["build"]["build"], pins.HOST)
        patches = Path(__file__).resolve().parents[2] / "userland/nonos_rustc/patches"
        added = [line for p in sorted(patches.glob("*.patch")) for line in p.read_text().splitlines()]
        self.assertIn("+    } else if llvm_use_libcxx.is_some() && is_crossed {", added)

    def test_offline_from_the_vendored_crates_of_the_source(self):
        self.assertIs(self.doc["build"]["vendor"], True)
        self.assertIs(self.doc["build"]["locked-deps"], True)
        self.assertEqual(self.doc["build"]["jobs"], 2)

    def test_stage0_is_the_pinned_nightly_and_nothing_is_fetched(self):
        build = self.doc["build"]
        self.assertEqual((build["rustc"], build["cargo"]), ("/n/bin/rustc", "/n/bin/cargo"))
        self.assertIs(build["local-rebuild"], True)
        self.assertIs(self.doc["llvm"]["download-ci-llvm"], False)

    def test_rustfmt_is_the_one_of_stage0_so_none_is_downloaded(self):
        self.assertEqual(self.doc["build"]["rustfmt"], "/n/bin/rustfmt")

    def test_a_quote_in_a_path_stays_inside_the_string(self):
        self.assertEqual(tomllib.loads("k = " + bootstrap.q('a"b\\c'))["k"], 'a"b\\c')

    def test_unknown_keys_are_named(self):
        config = 'change-id = 1\n[llvm]\nlink-shared = false\ntargets = "X86"\nnew-key = 1\n' \
                 '[target.x86_64-nonos-user]\ncc = "x"\nlinker = "y"\n'
        self.assertEqual(bootstrap.unknown(config, EXAMPLE), ["llvm.new-key", "target.*.linker"])

    def test_a_commented_section_in_prose_is_no_section(self):
        self.assertEqual(bootstrap.unknown("change-id = 1\n", EXAMPLE), [])


if __name__ == "__main__":
    unittest.main()

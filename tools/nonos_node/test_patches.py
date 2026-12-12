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
"""The patch series and configure.args hold what makes node jitless on
NONOS: V8_JITLESS defined, no Sparkplug, Maglev, Turbofan or WebAssembly,
Turbofan kept for the mksnapshot of the build machine alone, no SIGSEGV
handler in node, host tools linked for the build machine; configure names
the static PIE, the libuv of build-libuv.sh and what is left out, and
nothing that brings a compiler or a fault handler back."""

import os
import unittest

from nonos_java import series

from nonos_node import apply

ARGS = os.path.join(os.path.dirname(apply.PATCHES), "configure.args")


def added(name, path):
    """The lines patch NAME adds to PATH."""
    text = dict(series.series(apply.PATCHES))[name]
    diffs = [diff for p, diff, _ in series.parts(text) if p == path]
    if not diffs:
        raise AssertionError(f"{name} does not change {path}")
    return series.added_lines(diffs[0])


def configure_args():
    with open(ARGS) as f:
        return [line.strip() for line in f if line.strip() and not line.startswith("#")]


class Series(unittest.TestCase):
    def test_files_changed(self):
        self.assertEqual(series.changed(apply.PATCHES), [
            "common.gypi", "configure.py", "node.gyp", "node.gypi", "src/node.cc",
            "tools/v8_gypfiles/features.gypi", "tools/v8_gypfiles/v8.gyp"])

    def test_v8_jitless(self):
        name = "0001-v8-built-jitless.patch"
        conf = "\n".join(added(name, "configure.py"))
        self.assertIn("'--v8-jitless'", conf)
        for var, value in (("v8_jitless", 1), ("v8_enable_sparkplug", 0), ("v8_enable_maglev", 0),
                           ("v8_enable_turbofan", 0), ("v8_enable_webassembly", 0)):
            self.assertIn(f"o['variables']['{var}'] = {value}", conf)
        self.assertIn("        'defines': ['V8_JITLESS',],",
                      added(name, "tools/v8_gypfiles/features.gypi"))
        self.assertIn("        ['v8_enable_turbofan==1 or _toolset==\"host\"', {",
                      added(name, "tools/v8_gypfiles/v8.gyp"))

    def test_no_fault_handler(self):
        name = "0002-no-fault-handler-without-webassembly.patch"
        self.assertIn("      'defines': [ 'NODE_USE_V8_WASM_TRAP_HANDLER=0' ],", added(name, "node.gypi"))
        self.assertIn("#ifndef NODE_USE_V8_WASM_TRAP_HANDLER", added(name, "src/node.cc"))

    def test_host_tools(self):
        name = "0003-host-tools-of-a-cross-build.patch"
        gypi = "\n".join(added(name, "common.gypi"))
        for lib in ("-static-pie", "-L", "-luv"):
            self.assertIn(lib, gypi)
        self.assertIn("want_separate_host_toolset==1", "\n".join(added(name, "node.gyp")))


class ConfigureArgs(unittest.TestCase):
    def test_what_is_built(self):
        args = configure_args()
        for arg in ("--dest-os=linux", "--dest-cpu=@CPU@", "--cross-compiling", "--fully-static",
                    "--v8-lite-mode", "--v8-jitless", "--without-intl", "--without-inspector",
                    "--without-npm", "--without-ffi", "--shared-libuv", "--shared-libuv-libpath=@UV@",
                    "--shared-libuv-includes=@UV@/include", "--shared-libuv-libname=uv"):
            self.assertIn(arg, args)

    def test_nothing_brings_a_compiler_back(self):
        for arg in configure_args():
            for word in ("maglev", "turbofan", "sparkplug", "webassembly", "wasm", "with-intl",
                         "enable-pointer-compression", "use-largepages"):
                self.assertNotIn(word, arg)


if __name__ == "__main__":
    unittest.main()

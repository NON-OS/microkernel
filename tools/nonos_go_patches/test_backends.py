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

"""Patch 0023 leaves the back ends of every machine but amd64 and arm64 out
of a compiler or linker built for nonos, so the image of the compiler, a
child the go tool starts, comes nearer the bound NONOS puts on the image of
a child. Read from the patch text, without the Go source: the files built
for nonos name the two back ends and no other, the files built for every
other GOOS keep all of them, and the compiler leaves no machine to the
configuration of the others."""

import re
import unittest

from .test_series import parts, series

PATCH = "0023-cmd-compile-and-link-built-for-nonos-carry-two-back-ends.patch"
PORTS = {"amd64", "arm", "arm64", "loong64", "mips", "mips64", "ppc64", "riscv64",
         "s390x", "wasm", "x86"}


def added(text):
    """{path: the lines a patch adds to it}."""
    return {path: "\n".join(line[1:] for line in diff.splitlines()
                            if line.startswith("+") and not line.startswith("+++"))
            for path, diff, _ in parts(text)}


def backends(source, tool):
    """The back-end packages a file imports: cmd/compile/internal/X or cmd/link/internal/X."""
    found = re.findall(rf'"cmd/{tool}/internal/(\w+)"', source)
    return {name for name in found if name in PORTS}


def cases(text, path, marks):
    """The machines the switch cases name on the lines of PATH a patch marks with one of MARKS."""
    found = set()
    for name, diff, _ in parts(text):
        if name == path:
            found |= set(re.findall(rf'(?m)^[{re.escape(marks)}]\tcase "(\w+)":', diff))
    return found


def faults(text):
    """What makes patch 0023 carry another back end into a nonos tool."""
    files, out = added(text), []
    for tool in ("compile", "link"):
        own = files.get(f"src/cmd/{tool}/archinit_nonos.go", "")
        every = files.get(f"src/cmd/{tool}/archinit.go", "")
        if "//go:build nonos" not in own or backends(own, tool) != {"amd64", "arm64"}:
            out.append(f"{tool}: built for nonos, it carries {sorted(backends(own, tool))}")
        if "//go:build !nonos" not in every or backends(every, tool) != PORTS:
            out.append(f"{tool}: built for another GOOS, it carries {sorted(backends(every, tool))}")
    ports = files.get("src/cmd/compile/internal/ssa/config_ports_nonos.go", "")
    body = ports.split("func configPort", 1)[-1]
    if "//go:build nonos" not in ports or not re.fullmatch(r"[^{]*\{\s*return false\s*\}\s*", body):
        out.append("ssa: a compiler built for nonos configures another machine")
    config, moved = "src/cmd/compile/internal/ssa/config.go", "src/cmd/compile/internal/ssa/config_ports.go"
    kept, removed = cases(text, config, " +") - {"amd64", "arm64"}, cases(text, config, "-")
    if kept or not removed or removed != cases(text, moved, "+"):
        out.append(f"ssa: NewConfig keeps {sorted(kept)}, moves {sorted(removed)}")
    return out


class Backends(unittest.TestCase):
    def setUp(self):
        self.text = dict(series())[PATCH]

    def test_a_nonos_compiler_and_linker_carry_amd64_and_arm64_alone(self):
        self.assertEqual(faults(self.text), [])

    def test_another_back_end_in_the_nonos_compiler_is_caught(self):
        bad = self.text.replace('+\t"cmd/compile/internal/arm64"\n+\t"cmd/compile/internal/ssagen"',
                                '+\t"cmd/compile/internal/arm64"\n+\t"cmd/compile/internal/riscv64"\n'
                                '+\t"cmd/compile/internal/ssagen"', 1)
        self.assertNotEqual(bad, self.text)
        self.assertEqual(faults(bad), ["compile: built for nonos, it carries "
                                       "['amd64', 'arm64', 'riscv64']"])

    def test_the_nonos_build_tag_dropped_is_caught(self):
        bad = self.text.replace("+//go:build nonos\n+\n+package main\n+\n+import (\n+\t\"cmd/internal/sys\"",
                                "+package main\n+\n+import (\n+\t\"cmd/internal/sys\"", 1)
        self.assertNotEqual(bad, self.text)
        self.assertEqual(len(faults(bad)), 1)

    def test_a_nonos_ssa_configuration_of_another_machine_is_caught(self):
        bad = self.text.replace("+func configPort(c *Config, arch string) bool {\n+\treturn false",
                                "+func configPort(c *Config, arch string) bool {\n"
                                "+\tc.PtrSize = 8\n+\treturn arch == \"riscv64\"", 1)
        self.assertNotEqual(bad, self.text)
        self.assertEqual(faults(bad), ["ssa: a compiler built for nonos configures another machine"])

    def test_a_machine_left_in_the_ssa_switch_of_new_config_is_caught(self):
        block = re.search(r'(?m)^-\tcase "riscv64":\n(?:-\t\t.*\n)+', self.text).group(0)
        bad = self.text.replace(block, block.replace("\n-", "\n ").replace("-", " ", 1), 1)
        self.assertNotEqual(bad, self.text)
        self.assertEqual(len(faults(bad)), 1)
        self.assertIn("keeps ['riscv64']", faults(bad)[0])

    def test_a_back_end_left_out_of_the_other_builds_is_caught(self):
        bad = self.text.replace('+\t"cmd/link/internal/s390x"\n', "", 1)
        self.assertNotEqual(bad, self.text)
        self.assertEqual(len(faults(bad)), 1)


if __name__ == "__main__":
    unittest.main()

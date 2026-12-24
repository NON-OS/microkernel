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
"""The go bundle: the GOROOT of nonos/amd64 that
userland/nonos_go/build-tools.sh lays out, the four tools as the .elf
images syscall.StartProcess reads, and the standard library sources
`go build` reads. A -trimpath image names no tree, so a start gives
GOROOT=/toolchains/go (userland/nonos_go/docs/tools.md)."""

from . import rules

NAME = "go"
TOOLS = "pkg/tool/nonos_amd64"
NEEDS = ("VERSION", "go.env", "bin/go.elf", f"{TOOLS}/compile.elf", f"{TOOLS}/asm.elf",
         f"{TOOLS}/link.elf", "src/runtime/runtime.go", "src/fmt/print.go")


def lay(src, out):
    """The GOROOT `src` (DEST/nonos_amd64/go of build-tools.sh) under `out`.
    A tree that also holds the tools of another machine is refused: the
    bundle is for one, and its budget counts one."""
    rules.check(NAME, src, NEEDS)
    tools = rules.walk(src)
    other = [rel for rel, is_dir, _ in tools if is_dir and rel.startswith("pkg/tool/")
             and rel.count("/") == 2 and rel != TOOLS]
    if other:
        raise rules.Refused(f"{src}: {other[0]}, tools of another machine")
    rules.copy(src, out)

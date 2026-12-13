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
"""A fake test/embedded tree in the shapes the pinned one holds, for the
tests of this package: tree(DIR) writes it and returns DIR."""

import os

RUN_SIMPLE = "// RUN: %target-run-simple-swift(-enable-experimental-feature Embedded -wmo) | %FileCheck %s\n"
EXEC = "// REQUIRES: executable_test\n// REQUIRES: swift_feature_Embedded\n"
FRONTEND = """// RUN: %empty-directory(%t)
// RUN: %target-swift-frontend %s -enable-experimental-feature Extern -enable-experimental-feature Embedded -c -o %t/main.o
// RUN: %target-clang -x c -c %S/Inputs/print.c -o %t/print.o
// RUN: %target-clang %t/main.o %t/print.o -o %t/a.out -dead_strip
// RUN: %target-run %t/a.out | %FileCheck %s
"""

TESTS = {
    "a-simple.swift": RUN_SIMPLE + EXEC + 'print("one") // CHECK: one\n// CHECK-NEXT: two\nprint("two")\n',
    "b-frontend.swift": FRONTEND + EXEC + "// REQUIRES: OS=macosx || OS=linux-gnu\n"
    + 'print("x y")\n// CHECK: x y\n// CHECK-NOT: z\n// CHECK-EMPTY:\n',
    "c-mac.swift": RUN_SIMPLE + EXEC + "// REQUIRES: OS=macosx\n// CHECK: no\n",
    "d-python.swift": "// RUN: %{python} %utils/split_file.py -o %t %s\n" + RUN_SIMPLE + EXEC + "// CHECK: a\n",
    "e-module.swift": "// RUN: %target-run-simple-swift(-enable-experimental-feature Embedded -module-name main)"
    " | %FileCheck %s\n" + EXEC + "// CHECK: a\n",
    "f-pattern.swift": RUN_SIMPLE + EXEC + "// CHECK: {{[0-9]+}}\n",
    "g-exit.swift": RUN_SIMPLE + EXEC + "exit(1)\n// CHECK: a\n",
    "h-cdecl.swift": RUN_SIMPLE + EXEC + '@_cdecl("f") func f() {}\n// CHECK: a\n',
    "i-compile-only.swift": "// RUN: %target-swift-frontend -emit-ir %s -enable-experimental-feature Embedded\n",
    "j-ir.swift": RUN_SIMPLE.replace("-wmo)", "-wmo -O)") + "// RUN: %target-swift-frontend %s "
    "-enable-experimental-feature Embedded -emit-ir | %FileCheck %s --check-prefix=CHECK-IR\n" + EXEC
    + "// CHECK-IR: define\n// CHECK: a\n",
    "k-unicode.swift": RUN_SIMPLE + EXEC + '// CHECK: Grüße "q"\n',
    "l-twice.swift": RUN_SIMPLE + RUN_SIMPLE.replace("-wmo)", "-Osize -g)") + EXEC + "// CHECK: a\n",
}


def tree(d):
    emb = os.path.join(d, "test", "embedded")
    os.makedirs(os.path.join(emb, "Inputs"))
    os.makedirs(os.path.join(d, "cmake"))
    for name, text in TESTS.items():
        with open(os.path.join(emb, name), "w", encoding="utf-8") as f:
            f.write(text)
    with open(os.path.join(d, "cmake", "SwiftVersion.cmake"), "w") as f:
        f.write("set(SWIFT_VERSION_MAJOR 6)\nset(SWIFT_VERSION_MINOR 2)\nset(SWIFT_VERSION_PATCHLEVEL 4)\n")
    return d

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
"""nonos_node.linked over made makefiles in the form configure writes: a
node that links turbofan-disabled alone passes, and one that links the
Turbofan pipeline, a Maglev object, no turbofan-disabled or a library with
no makefile is refused."""

import contextlib
import io
import os
import tempfile
import unittest

from nonos_node import linked

V8 = "tools/v8_gypfiles"


def obj(path):
    return f"\t$(obj).target/$(TARGET)/deps/v8/src/{path} \\\n"


class Linked(unittest.TestCase):
    def tree(self, d, compiler, extra=()):
        """OUT under D: node linking libnode.a and the compiler set."""
        os.makedirs(os.path.join(d, V8))
        with open(os.path.join(d, "node.target.mk"), "w") as f:
            f.write("OBJS := \\\n\t$(obj).target/$(TARGET)/src/node_main.o\n")
            f.write("LD_INPUTS := $(OBJS) $(obj).target/libnode.a \\\n")
            f.write(f"\t$(obj).target/{V8}/libv8_compiler_for_mksnapshot_source_set.a\n")
            for name in extra:
                f.write(f"LD_INPUTS += $(obj).target/{V8}/lib{name}.a\n")
        with open(os.path.join(d, "libnode.target.mk"), "w") as f:
            f.write("OBJS := \\\n\t$(obj).target/$(TARGET)/src/node.o\n")
        with open(os.path.join(d, V8, "v8_compiler_for_mksnapshot_source_set.target.mk"), "w") as f:
            f.write("OBJS := \\\n" + "".join(obj(p) for p in compiler))
        return d

    def run_main(self, out):
        err = io.StringIO()
        with contextlib.redirect_stderr(err), contextlib.redirect_stdout(io.StringIO()):
            rc = linked.main([out])
        return rc, err.getvalue()

    def test_turbofan_disabled_alone_passes(self):
        with tempfile.TemporaryDirectory() as d:
            mks, objs, refused = linked.check(self.tree(d, ["compiler/turbofan-disabled.o"]))
            self.assertEqual(len(mks), 2)
            self.assertIn("src/node_main.o", objs)
            self.assertEqual(refused, [])
            self.assertEqual(self.run_main(d)[0], 0)

    def test_turbofan_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            self.tree(d, ["compiler/pipeline.o", "compiler/turbofan-enabled.o"])
            rc, err = self.run_main(d)
            self.assertEqual(rc, 1)
            for want in ("compiler/pipeline.o", "compiler/turbofan-enabled.o",
                         "compiler/turbofan-disabled.o missing"):
                self.assertIn(want, err)

    def test_each_compiler_is_refused(self):
        for path in ("maglev/maglev-compiler.o", "wasm/module-compiler.o",
                     "baseline/baseline-compiler.o", "trap-handler/handler-inside.o"):
            with tempfile.TemporaryDirectory() as d:
                self.tree(d, ["compiler/turbofan-disabled.o", path])
                self.assertEqual(linked.check(d)[2], ["deps/v8/src/" + path])

    def test_a_library_with_no_makefile_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            self.tree(d, ["compiler/turbofan-disabled.o"], extra=["v8_compiler"])
            rc, err = self.run_main(d)
            self.assertEqual(rc, 1)
            self.assertIn("libv8_compiler.a has no makefile", err)


if __name__ == "__main__":
    unittest.main()

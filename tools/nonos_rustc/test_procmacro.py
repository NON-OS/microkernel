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
"""The proc-macro decision: a proc-macro reached by a normal or a build
dependency refuses the build; one reached only as a dev-dependency (as
serde_derive is from ripgrep) does not."""

import json
import subprocess
import unittest
from unittest import mock

from nonos_rustc import pins, procmacro


def meta(edges, macros):
    """cargo metadata of packages a..e, `edges` as (from, to, kind)."""
    names = sorted({n for e in edges for n in e[:2]} | {"root"})
    pkgs = [{"id": n, "name": n, "targets": [{"kind": ["proc-macro" if n in macros else "lib"]}]}
            for n in names]
    nodes = [{"id": n, "deps": [{"pkg": t, "dep_kinds": [{"kind": k, "target": None}]}
                                for f, t, k in edges if f == n]} for n in names]
    return {"packages": pkgs, "resolve": {"root": "root", "nodes": nodes}}


class ProcMacro(unittest.TestCase):
    def test_a_dev_dependency_proc_macro_is_not_built(self):
        m = meta([("root", "a", None), ("root", "derive", "dev"), ("a", "b", None)], {"derive"})
        self.assertEqual(procmacro.proc_macros(m), [])
        self.assertEqual(procmacro.refuse(m), 3)

    def test_a_normal_dependency_proc_macro_refuses(self):
        m = meta([("root", "a", None), ("a", "derive", None)], {"derive"})
        self.assertEqual(procmacro.proc_macros(m), ["derive"])
        with self.assertRaises(SystemExit) as e:
            procmacro.refuse(m)
        self.assertIn("derive", str(e.exception))

    def test_a_build_dependency_proc_macro_refuses(self):
        m = meta([("root", "a", "build"), ("a", "derive", None)], {"derive"})
        self.assertEqual(procmacro.proc_macros(m), ["derive"])

    def test_a_cycle_is_walked_once(self):
        m = meta([("root", "a", None), ("a", "b", None), ("b", "a", None)], set())
        self.assertEqual(procmacro.reachable(m), {"root", "a", "b"})

    def test_a_dependency_with_both_kinds_is_built(self):
        m = meta([("root", "derive", "dev")], {"derive"})
        m["resolve"]["nodes"][1]["deps"][0]["dep_kinds"].append({"kind": None, "target": None})
        self.assertEqual(procmacro.proc_macros(m), ["derive"])

    def test_metadata_is_read_by_the_pinned_nightly(self):
        done = subprocess.CompletedProcess([], 0, json.dumps(meta([], set())), "")
        for given, want in (({}, f"nightly-{pins.RUST_DATE}"), ({"RUSTUP_TOOLCHAIN": "x"}, "x")):
            with mock.patch.dict("os.environ", given, clear=True), \
                    mock.patch("subprocess.run", return_value=done) as run:
                procmacro.metadata("/nowhere", "t.json")
            self.assertEqual(run.call_args.kwargs["env"]["RUSTUP_TOOLCHAIN"], want)


if __name__ == "__main__":
    unittest.main()

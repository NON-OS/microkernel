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
"""The second build of an image's derivations: which ones the walk takes on
made-up graphs, where it stops, what it builds first, how Nix's verdict is
read, and the files named in an output that came out other bytes."""

import os
import tempfile
import unittest
from pathlib import Path

from nonos_image_twice import rebuild

SIGNED = {"signatures": ["cache.nixos.org-1:abc"]}
OURS = {"signatures": [], "ultimate": True}
CACHIX = {"signatures": ["nonos.cachix.org-1:xyz"]}


def drv(name, inputs=(), fixed=False, outs=("out",)):
    o = {k: ({"hash": "sha256-x", "method": "nar"} if fixed else {"path": f"{name}-{k}"}) for k in outs}
    return {"name": name, "outputs": o, "inputs": {"drvs": {f"{i}.drv": {"outputs": ["out"]} for i in inputs}, "srcs": []}}


def show(**drvs):
    """The `nix derivation show -r` answer, version 4: base names."""
    return {"version": 4, "derivations": {f"{n}.drv": d for n, d in drvs.items()}}


def p(name, out="out"):
    return f"/nix/store/{name}-{out}"


def d(name):
    return f"/nix/store/{name}.drv"


class Graph(unittest.TestCase):
    def test_both_forms_of_the_answer_read_alike(self):
        flat = {d("a"): {"name": "a", "outputs": {"out": {"path": p("a")}}, "inputDrvs": {d("b"): ["out"]}},
                d("b"): {"name": "b", "outputs": {"out": {"path": p("b"), "hashAlgo": "sha256"}}, "inputDrvs": {}}}
        self.assertEqual(rebuild.graph(flat), {d("a"): ("a", (p("a"),), False, (d("b"),)),
                                               d("b"): ("b", (p("b"),), True, ())})
        g = rebuild.graph(show(a=drv("a", ["b"]), b=drv("b", fixed=True)))
        self.assertEqual(g[d("a")], ("a", (p("a"),), False, (d("b"),)))
        self.assertEqual(g[d("b")], ("b", (), True, ()))


class Plan(unittest.TestCase):
    def setUp(self):
        # image -> kernel -> vendor -> crate (fixed); kernel -> rustc (public) -> llvm (public, absent)
        # image -> capsule -> std (ours, multi-output); image -> tool (cachix)
        self.g = rebuild.graph(show(
            image=drv("image", ["kernel", "capsule", "tool"]),
            kernel=drv("kernel", ["vendor", "rustc"]),
            vendor=drv("vendor", ["crate"]),
            crate=drv("crate", fixed=True),
            rustc=drv("rustc", ["llvm"]),
            llvm=drv("llvm", ["ours-below-public"]),
            **{"ours-below-public": drv("ours-below-public")},
            capsule=drv("capsule", ["std"]),
            std=drv("std", outs=("out", "dev")),
            tool=drv("tool")))
        self.local = {p("image"): OURS, p("kernel"): OURS, p("vendor"): OURS, p("rustc"): SIGNED,
                      p("capsule"): OURS, p("std"): OURS, p("std", "dev"): OURS, p("tool"): CACHIX}
        self.asked = []

    def upstream(self, paths):
        self.asked.append(list(paths))
        return {x: (SIGNED if x in (p("llvm"),) else None) for x in paths}

    def plan(self, local=None):
        return rebuild.plan(self.g, [d("image")], self.local if local is None else local, self.upstream)

    def test_the_walk_takes_what_was_built_here_and_stops_at_fixed_and_public_outputs(self):
        check, first = self.plan()
        self.assertEqual(check, sorted(d(n) for n in ("image", "kernel", "vendor", "capsule", "std", "tool")))
        self.assertEqual(first, [])
        self.assertEqual(self.asked, [], "the public cache is asked only of what this store lacks")

    def test_a_publicly_signed_output_hides_what_lies_below_it(self):
        self.assertNotIn(d("ours-below-public"), self.plan()[0])
        self.assertNotIn(d("llvm"), self.plan()[0])

    def test_an_output_this_store_lacks_is_asked_of_the_public_cache_and_otherwise_built_first(self):
        local = dict(self.local)
        del local[p("rustc")]
        del local[p("tool")]
        check, first = self.plan(local)
        self.assertIn(d("rustc"), check)
        self.assertNotIn(d("llvm"), check, "the public cache holds llvm")
        self.assertEqual(first, [d("rustc"), d("tool")])
        self.assertEqual(self.asked, [[p("tool")], [p("rustc")], [p("llvm")]], "one question per level")

    def test_every_output_of_a_derivation_must_be_public_to_stop_there(self):
        local = dict(self.local, **{p("std"): SIGNED})
        self.assertIn(d("std"), self.plan(local)[0])
        local[p("std", "dev")] = SIGNED
        self.assertNotIn(d("std"), self.plan(local)[0])

    def test_another_cache_is_not_the_public_one(self):
        self.assertFalse(rebuild.public(CACHIX))
        self.assertFalse(rebuild.public(None))
        self.assertFalse(rebuild.public({"signatures": ["evil-cache.nixos.org-1:x"]}))
        self.assertTrue(rebuild.public(SIGNED))

    def test_a_root_outside_the_graph_plans_nothing(self):
        self.assertEqual(rebuild.plan(self.g, [d("nothing")], {}, self.upstream), ([], []))


class Verdict(unittest.TestCase):
    def test_nix_naming_an_output_and_its_second_copy_is_read(self):
        err = ("checking outputs of '/nix/store/aa-k.drv'...\n"
               "error: derivation '/nix/store/aa-k.drv' may not be deterministic: output "
               "'/nix/store/bb-k' differs from '/nix/store/bb-k.check'\n"
               "error: derivation '/nix/store/cc-l.drv' may not be deterministic: output "
               "'/nix/store/dd-l' differs from '/nix/store/dd-l.check'\n")
        self.assertEqual(rebuild.differing(err), [("/nix/store/bb-k", "/nix/store/bb-k.check"),
                                                  ("/nix/store/dd-l", "/nix/store/dd-l.check")])
        self.assertEqual(rebuild.differing("error: build of '/nix/store/aa-k.drv' failed\n"), [])

    def tree(self, files):
        top = Path(tempfile.mkdtemp())
        self.addCleanup(lambda: __import__("shutil").rmtree(top))
        for rel, body in files.items():
            (top / rel).parent.mkdir(parents=True, exist_ok=True)
            if isinstance(body, tuple):
                os.symlink(body[0], top / rel)
            else:
                (top / rel).write_bytes(body)
        return top

    def test_each_file_that_differs_is_named(self):
        a = self.tree({"kernel/nonos-kernel": b"a", "same": b"s", "gone": b"g", "link": ("x",)})
        b = self.tree({"kernel/nonos-kernel": b"b", "same": b"s", "new": b"n", "link": ("y",)})
        self.assertEqual(rebuild.named(a, b), ["gone: only in the first build", "kernel/nonos-kernel: differs",
                                               "link: differs", "new: only in the second build"])
        self.assertEqual(rebuild.named(a, a), [])

    def test_an_output_that_is_one_file_is_compared_as_one(self):
        a = self.tree({"f": b"1", "g": b"2"})
        self.assertEqual(rebuild.named(a / "f", a / "g"), [".: differs"])
        self.assertEqual(rebuild.named(a / "f", a / "f"), [])


if __name__ == "__main__":
    unittest.main()

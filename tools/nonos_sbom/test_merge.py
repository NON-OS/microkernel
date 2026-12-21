# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The bill read a slice at a time is the bill read whole: the same bytes
as licences.py writes over every crate at once, a crate no slice holds is
refused, and a git crate with no pinned tree stays without a licence, as
whole. Each guard fails under its planted revert."""

import copy
import io
import json
import tarfile
import unittest
from pathlib import Path

from nonos_sbom import licences, merge

PART = Path(merge.__file__).read_text()
PLANTS = {
    "a crate in no slice taken": ("        if key(c) not in found:\n", "        if False:\n"),
    "a crate matched on its name alone": ("    rest = {k: v for k, v in component.items() if k != \"licenses\"}",
                                          "    rest = component.get(\"name\")"),
}


def crate(name, version, lic):
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w:gz") as t:
        body = f'[package]\nname = "{name}"\nlicense = "{lic}"\n'.encode()
        info = tarfile.TarInfo(f"{name}-{version}/Cargo.toml")
        info.size = len(body)
        t.addfile(info, io.BytesIO(body))
    return out.getvalue()


CRATES = {(n, v): crate(n, v, lic) for n, v, lic in
          (("a", "1.0.0", "MIT"), ("a", "2.0.0", "Zlib"), ("b", "1.0.0", "Apache-2.0"), ("c", "1.0.0", "ISC"))}


def bom():
    cargo = [{"type": "library", "name": n, "version": v, "purl": f"pkg:cargo/{n}@{v}",
              "hashes": [{"alg": "SHA-256", "content": n * 64}]}
             for n, v in (("a", "1.0.0"), ("b", "1.0.0"), ("c", "1.0.0"), ("a", "2.0.0"))]
    # A git crate with no pinned tree: no tarball, no licence, whole or sliced.
    cargo.append({"type": "library", "name": "g", "version": "1.0.0", "purl": "pkg:cargo/g@1.0.0",
                  "externalReferences": [{"type": "vcs", "url": "https://example.org/g#1"}]})
    return {"components": cargo + [{"type": "framework", "name": "nixpkgs", "version": "abc"}]}


def read(name, version):
    return CRATES.get((name, version))


def sliced(full, size):
    cargo = [c for c in full["components"] if c.get("purl", "").startswith("pkg:cargo/")]
    parts = [{"components": copy.deepcopy(cargo[i:i + size])} for i in range(0, len(cargo), size)]
    return [licences.finish(p, read) for p in parts]


def dump(b):
    return json.dumps(b, sort_keys=True, separators=(",", ":"))


class MergeTests(unittest.TestCase):
    def outcomes(self, mod):
        whole = dump(licences.finish(bom(), read))
        out = []
        for size in (1, 2, 5):
            out.append(dump(mod.merge(bom(), sliced(bom(), size))) == whole)
        try:
            mod.merge(bom(), sliced(bom(), 2)[1:])
            out.append("taken")
        except (ValueError, KeyError) as e:
            out.append(type(e).__name__)
        return out

    def test_slices_give_the_bytes_of_the_whole(self):
        self.assertEqual(self.outcomes(merge)[:3], [True, True, True])

    def test_a_crate_in_no_slice_is_refused(self):
        self.assertEqual(self.outcomes(merge)[3], "MergeError")

    def test_a_crate_with_no_tree_stays_unlicensed(self):
        got = merge.merge(bom(), sliced(bom(), 2))["components"]
        self.assertNotIn("licenses", got[4])
        self.assertEqual(got[0]["licenses"], [{"expression": "MIT"}])
        self.assertEqual(got[3]["licenses"], [{"expression": "Zlib"}])

    def test_each_planted_revert_is_caught(self):
        held = self.outcomes(merge)
        for name, (now, before) in PLANTS.items():
            self.assertEqual(PART.count(now), 1, now)
            mod = {"__name__": "planted"}
            exec(compile(PART.replace(now, before), "planted", "exec"), mod)
            planted = type("M", (), {"merge": staticmethod(mod["merge"])})
            self.assertNotEqual(self.outcomes(planted), held, f"{name} was not caught")


if __name__ == "__main__":
    unittest.main()

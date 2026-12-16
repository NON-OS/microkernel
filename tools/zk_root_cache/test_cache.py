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
"""The cache against a stand-in enroll tool that counts its proofs."""

import os
import sys
import tempfile
import textwrap
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
from tools.zk_root_cache.__main__ import main  # noqa: E402

# capsules ROOT SPECS: root = joined binaries, trailer i = "ok:"+binary i;
# verify passes when both still say so. Each proof appends to PROVED.
# The interpreter running the test, by path: a build sandbox has no /usr/bin/env.
FAKE = f"#!{sys.executable}\n" + textwrap.dedent('''\
    import os, sys
    op, root, specs = sys.argv[1], sys.argv[2], sys.argv[3:]
    bins = [open(s.split(":")[1], "rb").read() for s in specs]
    want = b"|".join(bins)
    if op == "capsules":
        open(os.environ["PROVED"], "a").write("x")
        open(root, "wb").write(want)
        for s, b in zip(specs, bins):
            open(s.split(":", 2)[2], "wb").write(b"ok:" + b)
        sys.exit(0)
    good = open(root, "rb").read() == want and all(
        open(s.split(":", 2)[2], "rb").read() == b"ok:" + b for s, b in zip(specs, bins))
    sys.exit(0 if good else 1)
''')


class Cache(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.d = d.name
        self.enroll = self.p("enroll")
        open(self.enroll, "w").write(FAKE)
        os.chmod(self.enroll, 0o755)
        self.proved = self.p("proved")
        os.environ["PROVED"] = self.proved
        for n in ("a", "b"):
            open(self.p(n), "wb").write(n.encode() * 4)

    def p(self, *n):
        return os.path.join(self.d, *n)

    def proofs(self):
        return len(open(self.proved).read()) if os.path.exists(self.proved) else 0

    def enroll_in(self, tree, caps="0x19"):
        os.makedirs(self.p(tree), exist_ok=True)
        specs = ["%s:%s:%s" % (caps, self.p(n), self.p(tree, n + ".trl")) for n in ("a", "b")]
        return main([self.enroll, self.p(tree, "root"), self.p("cache"), *specs])

    def test_a_second_tree_with_the_same_inputs_only_verifies(self):
        self.assertEqual(self.enroll_in("one"), 0)
        self.assertEqual(self.proofs(), 1)
        self.assertEqual(self.enroll_in("two"), 0, "a fresh copy")
        self.assertEqual(self.proofs(), 1, "taken from the cache, not proved")
        self.assertEqual(open(self.p("two", "root"), "rb").read(), b"aaaa|bbbb")

    def test_a_tree_already_in_place_is_kept(self):
        self.enroll_in("one")
        self.assertEqual(self.enroll_in("one"), 0)
        self.assertEqual(self.proofs(), 1)

    def test_other_inputs_prove_again(self):
        self.enroll_in("one")
        self.enroll_in("two", caps="0x1b")
        self.assertEqual(self.proofs(), 2, "caps are an input")
        open(self.p("a"), "wb").write(b"changed")
        self.enroll_in("three")
        self.assertEqual(self.proofs(), 3, "a binary is an input")

    def test_one_changed_byte_of_caps_or_context_misses(self):
        self.enroll_in("one", caps="0x19")
        self.enroll_in("two", caps="0x18")
        self.assertEqual(self.proofs(), 2, "one byte of caps")
        os.environ["NONOS_USER_TARGET"] = "aarch64-nonos-user"
        self.addCleanup(os.environ.pop, "NONOS_USER_TARGET", None)
        self.enroll_in("three", caps="0x19")
        self.assertEqual(self.proofs(), 3, "another target")

    def test_a_cache_entry_that_does_not_verify_is_not_used(self):
        self.enroll_in("one")
        entry = os.path.join(self.p("cache"), os.listdir(self.p("cache"))[0])
        open(os.path.join(entry, "1.zk_trailer.bin"), "wb").write(b"forged")
        self.assertEqual(self.enroll_in("two"), 0)
        self.assertEqual(self.proofs(), 2, "proved again")
        self.assertEqual(open(self.p("two", "b.trl"), "rb").read(), b"ok:bbbb")


if __name__ == "__main__":
    unittest.main()

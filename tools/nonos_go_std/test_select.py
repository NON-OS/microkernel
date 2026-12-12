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
"""select.py: a package whose tests reach the network or start a process
is left out with the reason, the others are chosen, and left_out.txt adds
measured reasons."""

import json
import unittest

from nonos_go_std import select


def pkg(path, tests=("a_test.go",)):
    return {"ImportPath": path, "Dir": "/src/" + path, "TestGoFiles": list(tests)}


SOURCES = {
    "strings": 'import "testing"\nfunc TestX(t *testing.T) { _ = net.Listener(nil) }',
    "os": 'import "os/exec"\nfunc TestRun(t *testing.T) { exec.Command("x") }',
    "context": "func TestDial(t *testing.T) { c, _ := net.Dial(\"tcp\", a) }",
    "syscall": "func TestFork(t *testing.T) { syscall.ForkExec(p, nil, nil) }",
    "compress/gzip": "func Example() { srv := httptest.NewServer(h) }",
    "go/types": "func TestSrc(t *testing.T) { testenv.MustHaveGoBuild(t) }",
    "net": "", "net/url": "", "net/http/cookiejar": "", "internal/nettest": "", "embed": "",
}


class Choose(unittest.TestCase):
    def choose(self, paths, hand=None):
        pkgs = [pkg(p) for p in paths] + [pkg("unsafe", tests=())]
        return select.choose(pkgs, hand or {}, read=lambda p: SOURCES[p["ImportPath"]])

    def test_reasons(self):
        chosen, left = self.choose(sorted(SOURCES))
        self.assertEqual(chosen, ["embed", "go/types", "net/url", "strings"])
        why = dict(left)
        for path in ("net", "net/http/cookiejar", "internal/nettest", "context", "compress/gzip"):
            self.assertEqual(why[path], "needs the network", path)
        for path in ("os", "syscall"):
            self.assertTrue(why[path].startswith("starts a process"), path)
        self.assertNotIn("unsafe", why)

    def test_a_measured_reason_leaves_a_package_out(self):
        hand = select.by_hand("# measured\nembed the pack is over the bound\n\n")
        chosen, left = self.choose(["embed", "strings"], hand)
        self.assertEqual(chosen, ["strings"])
        self.assertEqual(left, [("embed", "the pack is over the bound")])

    def test_the_listing_of_go_list_reads_object_after_object(self):
        text = json.dumps(pkg("a")) + "\n" + json.dumps(pkg("b"), indent=1) + "\n"
        self.assertEqual([p["ImportPath"] for p in select.listing(text)], ["a", "b"])


if __name__ == "__main__":
    unittest.main()

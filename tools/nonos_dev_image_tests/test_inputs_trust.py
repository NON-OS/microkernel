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

"""The rehearsal of the release seal stopped before the seal ran: an owner who
signs under another trust anchor removes its policy, as the seal asks, and the
flake then no longer evaluated, since the host tools named
nonos_trust_anchor.policy.bin as a file they must be given. The seal rewrites
the trust set, so tools/nix/inputs.py gives a build the trust files its Rust
names when they are there (src.nix takes `signed` as maybe-missing). The tests
read the committed inputs.json."""

import json
import os
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
INPUTS = json.loads((ROOT / "tools/nix/inputs.json").read_text())
TRUST = "nonos-data/trust/"
POLICY = TRUST + "policy/nonos_trust_anchor.policy.bin"


class TrustFiles(unittest.TestCase):
    def test_no_build_must_be_given_a_trust_file(self):
        bound = [(k, p) for k, e in INPUTS.items() for p in e["include"]
                 if p.startswith(TRUST) and os.path.isfile(ROOT / p)]
        self.assertEqual(bound, [])

    def test_the_policy_is_taken_when_there(self):
        named = [k for k, e in INPUTS.items() if POLICY in e["signed"]]
        self.assertIn("nonos-sign", named)
        self.assertIn("nonos-verify", named)


if __name__ == "__main__":
    unittest.main()

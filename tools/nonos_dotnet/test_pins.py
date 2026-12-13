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
"""pins.py over the committed pins and over copies with one part broken."""

import copy
import unittest

from nonos_dotnet import pins as pinlib

ILC = "runtime.linux-musl-x64.microsoft.dotnet.ilcompiler"


def broken(change):
    pins = copy.deepcopy(pinlib.load())
    change(pins)
    return pinlib.form(pins)


class Form(unittest.TestCase):
    def test_the_committed_pins_are_whole(self):
        self.assertEqual(pinlib.form(pinlib.load()), [])

    def test_a_package_of_another_version_is_refused(self):
        bad = broken(lambda p: p["packages"][ILC].update(url=pinlib.url(ILC, "10.0.15")))
        self.assertIn(f"{ILC}: not the nuget.org package of 10.0.16", bad)

    def test_a_package_of_another_host_is_refused(self):
        bad = broken(lambda p: p["packages"][ILC].update(url=p["packages"][ILC]["url"].replace("api.", "mirror.")))
        self.assertIn(f"{ILC}: not the nuget.org package of 10.0.16", bad)

    def test_a_package_left_out_is_refused(self):
        bad = broken(lambda p: p["packages"].pop("microsoft.netcore.app.ref"))
        self.assertTrue(any(b.startswith("packages: not the three") for b in bad), bad)

    def test_a_package_without_its_hashes_is_refused(self):
        def change(p):
            p["packages"][ILC]["sha256"] = "0" * 63
            p["packages"][ILC]["sha512"] = "x"
            p["packages"][ILC]["size"] = 0
        self.assertEqual(broken(change), [f"{ILC}: no size", f"{ILC}: no sha256", f"{ILC}: no sha512 of NuGet"])

    def test_a_release_without_its_commit_is_refused(self):
        self.assertEqual(broken(lambda p: p["release"].update(commit="70751fc")), ["release: no commit of the VMR"])

    def test_a_store_path_outside_the_store_is_refused(self):
        bad = broken(lambda p: p["store"]["sdk"].update(path="/usr/lib/dotnet"))
        self.assertEqual(bad, ["store sdk: not a store path"])

    def test_a_store_path_without_its_nar_hash_is_refused(self):
        bad = broken(lambda p: p["store"]["musl"].update(nar_hash="sha256:" + "0" * 52))
        self.assertEqual(bad, ["store musl: no NAR hash"])

    def test_a_release_of_another_version_form_is_refused(self):
        self.assertIn("release: no version x.y.z", broken(lambda p: p["release"].update(version="10.0")))

    def test_a_release_without_its_date_is_refused(self):
        self.assertEqual(broken(lambda p: p["release"].update(date="8 December")), ["release: no date"])

    def test_an_attribute_that_is_not_a_name_is_refused(self):
        bad = broken(lambda p: p["store"]["sdk"].update(attr='dotnet-sdk; builtins.exec ["sh"]'))
        self.assertEqual(bad, ["store sdk: no attribute"])

    def test_a_store_path_left_out_is_refused(self):
        bad = broken(lambda p: p["store"].pop("openssl"))
        self.assertTrue(any(b.startswith("store: not the four") for b in bad), bad)

    def test_load_refuses_a_broken_file(self):
        import json
        import os
        import tempfile
        pins = copy.deepcopy(pinlib.load())
        pins["release"]["version"] = "ten"
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "pins.json")
            with open(path, "w", encoding="utf-8") as f:
                json.dump(pins, f)
            with self.assertRaises(ValueError):
                pinlib.load(path)


if __name__ == "__main__":
    unittest.main()

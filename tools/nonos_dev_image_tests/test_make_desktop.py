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

"""make dev-image with no PROFILE builds the qemu desktop as 0.9.4 ships
it, the City and the Tide engine in it; BARE=1 builds the qemu twin alone
and a named profile its own twin, as before. Read from make -n, so no build
runs."""

import os
import shlex
import subprocess
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
DESKTOP = "--tide --with-feature nonos-capsule-city"


def dev_image(*args):
    """The command make dev-image would run with `args`."""
    out = subprocess.run(["make", "-s", "-n", "-C", ROOT, "NIX=nix", "dev-image", *args],
                         capture_output=True, text=True, check=True).stdout
    # The build is one step of the target, a word in quotes (tools/nonos-make-words steps).
    (build,) = (w for w in shlex.split(out) if "tools/nonos-dev-image" in w)
    return " ".join(build.split())


class MakeDesktop(unittest.TestCase):
    def test_the_default_image_carries_the_city_and_tide(self):
        self.assertTrue(dev_image().endswith("tools/nonos-dev-image " + DESKTOP))

    def test_bare_and_a_named_profile_build_the_twin_alone(self):
        self.assertTrue(dev_image("BARE=1").endswith("tools/nonos-dev-image"))
        city = dev_image("PROFILE=city")
        self.assertTrue(city.endswith("tools/nonos-dev-image --profile city"), city)

    def test_the_city_feature_is_a_kernel_feature(self):
        with open(os.path.join(ROOT, "Cargo.toml")) as f:
            self.assertIn("\nnonos-capsule-city ", f.read())


if __name__ == "__main__":
    unittest.main()

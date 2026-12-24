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
"""The host R writes one time into its library, so two builds of r-test pack
the same bytes. The 074g seal stopped on two r-test packs that differed;
two builds of the pinned R, compared, differed in four places, each the
clock of the build:

  - the Built: line of each package, in DESCRIPTION and Meta/package.rds,
    which the make writes from the clock unless it is given PKG_BUILT_STAMP,
    and which the make of tools writes a second time without it;
  - the fonts of grDevices, which gzip stamps with their name and time;
  - the prototype of sourceEnvironment in methods (Sys.time());
  - the build and install examples of the help page of Rd2HTML in tools,
    which also records the time of its source, so the file the patch
    changes keeps the time of the tarball.

host.sh passes the stamp, installs the description of tools again with
it, compresses with gzip -n, applies stamp.patch for the last two, and
refuses a library that records another time. Given the unpacked R tree of
tools/nonos_r/pins.py in NONOS_TEST_R_SRC, the rules of R are read too."""

import os
import re
import subprocess
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
HOST = os.path.join(ROOT, "userland", "nonos_r", "suite", "host.sh")
PATCH = os.path.join(ROOT, "userland", "nonos_r", "stamp.patch")


def host():
    with open(HOST, encoding="utf-8") as f:
        return f.read()


def stamp():
    return re.search(r'^STAMP="([^"]+)"$', host(), re.M).group(1)


class Stamped(unittest.TestCase):
    def test_the_stamp_is_a_time_r_writes(self):
        # The form .install_package_description writes from the clock.
        self.assertRegex(stamp(), r"^\d{4}-\d\d-\d\d \d\d:\d\d:\d\d UTC$")

    def test_the_make_of_the_host_r_is_given_the_stamp_and_gzip_n(self):
        makes = re.findall(r"nice -n 10 make .*> \"\$OUT/host-make.log\"", host())
        self.assertEqual(len(makes), 1, makes)
        self.assertIn('PKG_BUILT_STAMP="$STAMP"', makes[0])
        self.assertIn('R_GZIPCMD="$(command -v gzip) -n"', makes[0])

    def test_the_patch_is_applied_before_the_make_and_writes_the_stamp(self):
        text = host()
        self.assertLess(text.index('< "$R1/stamp.patch"'), text.index("nice -n 10 make"))
        with open(PATCH, encoding="utf-8") as f:
            patch = f.read()
        added = [l for l in patch.splitlines() if l.startswith("+") and not l.startswith("+++")]
        removed = [l for l in patch.splitlines() if l.startswith("-") and not l.startswith("---")]
        self.assertEqual(len(added), 3)
        when = stamp().removesuffix(" UTC")
        for line in added:
            self.assertIn(f'as.POSIXct("{when}", tz = "UTC")', line)
            self.assertNotIn("Sys.time()", line)
        self.assertTrue(all("Sys.time()" in l for l in removed))

    def test_each_file_patched_keeps_the_time_of_the_tarball(self):
        text = host()
        after = text[text.index('< "$R1/stamp.patch"'):text.index("nice -n 10 make")]
        self.assertIn("""sed -n 's|^+++ b/||p' "$R1/stamp.patch" | while read -r f; do""", after)
        self.assertIn('touch -r "$SRC/R-4.6.2/$f" "$HR/$f"', after)

    def test_the_description_of_tools_is_installed_again_with_it(self):
        text = host()
        make = text.index("nice -n 10 make")
        again = text.index("tools:::.install_package_description('.', '$HR/library/tools', '$STAMP')")
        self.assertLess(make, again)
        self.assertIn('cd "$HR/src/library/tools"', text[make:again])

    def test_a_library_with_another_time_is_refused(self):
        self.assertIn('''! grep '^Built:' "$d" | grep -qv "; $STAMP; " || fail''', host())
        self.assertIn('for d in "$HR"/library/*/DESCRIPTION; do', host())


@unittest.skipUnless(os.environ.get("NONOS_TEST_R_SRC"), "NONOS_TEST_R_SRC names no R tree")
class RulesOfR(unittest.TestCase):
    def read(self, *parts):
        with open(os.path.join(os.environ["NONOS_TEST_R_SRC"], *parts), encoding="utf-8") as f:
            return f.read()

    def test_each_rule_that_writes_built_takes_the_stamp(self):
        mk = self.read("share", "make", "basepkg.mk")
        self.assertIn("tools:::.install_package_description('.', '$(top_builddir)/library/${pkg}', '$(PKG_BUILT_STAMP)')", mk)
        self.assertIn('$(ECHO) "Built: R $(VERSION); ; $(PKG_BUILT_STAMP); $(R_OSTYPE)"', mk)

    def test_tools_is_the_one_package_whose_rule_drops_it(self):
        library = os.path.join(os.environ["NONOS_TEST_R_SRC"], "src", "library")
        dropping = []
        for pkg in sorted(os.listdir(library)):
            path = os.path.join(library, pkg, "Makefile.in")
            if not os.path.isfile(path):
                continue
            for line in open(path, encoding="utf-8"):
                if ".install_package_description(" in line and "PKG_BUILT_STAMP" not in line:
                    dropping.append(pkg)
        self.assertEqual(dropping, ["tools"])

    def test_the_fonts_are_compressed_by_r_gzipcmd(self):
        mk = self.read("src", "library", "grDevices", "Makefile.in")
        self.assertIn("@$(R_GZIPCMD) -9f $(top_builddir)/library/grDevices/afm/*.afm", mk)

    def test_the_patch_applies(self):
        src = os.environ["NONOS_TEST_R_SRC"]
        with tempfile.TemporaryDirectory() as d:
            for part in ("src/library/methods/R/trace.R", "src/library/tools/man/Rd2HTML.Rd"):
                os.makedirs(os.path.dirname(os.path.join(d, part)), exist_ok=True)
                with open(os.path.join(src, part), "rb") as a, open(os.path.join(d, part), "wb") as b:
                    b.write(a.read())
            with open(PATCH, "rb") as f:
                r = subprocess.run(["patch", "-p1", "--forward", "--batch", "-s", "-d", d], stdin=f,
                                   capture_output=True)
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)


if __name__ == "__main__":
    unittest.main()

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

"""tools/nonos-dev-image --offline clears the package mirror and the source
recipes and nothing else; without it the package mirror is the relay of the
host and nothing else moves. Nothing here builds or copies anything."""

import os
import unittest

from test_features import HERE, load


class Offline(unittest.TestCase):
    def setUp(self):
        self.t = load()

    def test_both_keys_are_cleared_and_nothing_else(self):
        text = ('profile = "standard"\nlinux_packages = "mirror:80"\nlinux_sources = "t/s"\n'
                'linux_debian = "kali:80"\n[store]\nlinux = true\n')
        self.assertEqual(self.t.offline(text),
                         'profile = "standard"\nlinux_packages = ""\nlinux_sources = ""\n'
                         'linux_debian = "kali:80"\n[store]\nlinux = true\n')

    def test_a_file_missing_either_key_is_refused(self):
        self.assertIsNone(self.t.offline('linux_packages = "m:80"\n'))
        self.assertIsNone(self.t.offline('linux_sources = "t"\n'))
        self.assertIsNone(self.t.offline('[store]\nlinux_packages = "m"\nlinux_sources = "t"\n'))

    def test_the_checkouts_nonos_toml_can_go_offline(self):
        root = os.path.dirname(os.path.dirname(HERE))
        text = open(os.path.join(root, "nonos.toml")).read()
        out = self.t.offline(text)
        self.assertIsNotNone(out)
        self.assertIn('linux_sources = ""\n', out)
        self.assertIn('linux_packages = ""\n', out)


class Relay(unittest.TestCase):
    def setUp(self):
        self.t = load()

    def test_the_package_mirror_is_the_hosts_relay_and_nothing_else_moves(self):
        text = ('profile = "standard"\nlinux_packages = "mirror:80"\nlinux_sources = "t/s"\n'
                'linux_debian = "kali:80"\n[store]\nlinux = true\n')
        self.assertEqual(self.t.to_relay(text),
                         'profile = "standard"\nlinux_packages = "10.0.2.2:8080"\nlinux_sources = "t/s"\n'
                         'linux_debian = "kali:80"\n[store]\nlinux = true\n')

    def test_no_mirror_is_made_up(self):
        for text in ('linux_packages = ""\nlinux_sources = ""\n', 'profile = "qemu"\n',
                     '[store]\nlinux_packages = "m:80"\n'):
            self.assertEqual(self.t.to_relay(text), text)

    def test_the_checkouts_nonos_toml_points_at_the_relay(self):
        root = os.path.dirname(os.path.dirname(HERE))
        text = open(os.path.join(root, "nonos.toml")).read()
        out = self.t.to_relay(text)
        self.assertIn('linux_packages = "10.0.2.2:8080"\n', out)
        self.assertEqual(self.t.offline(out), self.t.offline(text), "only that line moved")


if __name__ == "__main__":
    unittest.main()

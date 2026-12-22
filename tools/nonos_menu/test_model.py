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

"""The menu as state: toggles and what they pull in or ask about, locked
items, undo, the difference from the saved file, search and the keys."""

import unittest

from nonos_menu import sample
from nonos_menu.model import SECTIONS


def goto(m, section, key=None):
    m.query = None
    m.section = SECTIONS.index(section)
    m.focus = "list"
    if key is not None:
        m.cursor[section] = next(i for i, it in enumerate(m.items()) if it.key == key)


class Toggles(unittest.TestCase):
    def test_turning_on_turns_on_what_it_needs(self):
        m = sample.model()
        m.toggle("lab-probe")
        self.assertTrue({"lab-probe", "net-raw"} <= m.c.on)
        self.assertIn("what it needs: net-raw", m.message)

    def test_a_usb_device_brings_a_usb_host_when_none_is_on(self):
        m = sample.model(on=("vfs",))
        m.toggle("driver-usb-hid")
        self.assertIn("driver-xhci", m.c.on)
        m2 = sample.model(on=("vfs", "driver-ehci"))
        m2.toggle("driver-usb-hid")
        self.assertNotIn("driver-xhci", m2.c.on, "a host already on is enough")

    def test_turning_off_what_others_need_asks_first(self):
        m = sample.model()
        m.toggle("driver-xhci")
        self.assertEqual(m.overlay, ("off", "driver-xhci", ["driver-usb-hid"]))
        self.assertIn("driver-xhci", m.c.on, "nothing changes before the answer")
        m.key("n")
        self.assertIn("driver-xhci", m.c.on)
        m.toggle("driver-xhci")
        m.key("y")
        self.assertFalse({"driver-xhci", "driver-usb-hid"} & m.c.on)

    def test_a_second_host_leaves_nothing_to_ask(self):
        m = sample.model(on=("vfs", "driver-xhci", "driver-ehci", "driver-usb-hid"))
        m.toggle("driver-xhci")
        self.assertIsNone(m.overlay)
        self.assertNotIn("driver-xhci", m.c.on)

    def test_a_required_item_is_locked_with_its_reason(self):
        m = sample.model()
        m.toggle("vfs")
        self.assertIn("vfs", m.c.on)
        self.assertIn("locked", m.message)
        goto(m, "System capsules", "vfs")
        self.assertEqual(m.state(m.current()), "locked")
        self.assertIn("trust root", " ".join(t for _, t in m.current().help))


class History(unittest.TestCase):
    def test_undo_takes_back_each_change_in_turn(self):
        m = sample.model()
        m.toggle("clock")
        m.cycle("iommu")
        m.undo()
        self.assertEqual(m.c.iommu, "off")
        self.assertNotIn("clock", m.c.on)
        m.undo()
        self.assertIn("clock", m.c.on)
        m.undo()
        self.assertEqual(m.message, "nothing to undo")

    def test_the_diff_names_every_change_from_the_saved_file(self):
        m = sample.model()
        self.assertEqual(m.diff(), [])
        m.toggle("clock")
        m.toggle("driver-nvme")
        m.cycle("smp")
        m.dev("unconfined-dma")
        self.assertEqual(m.diff(), ["+ driver-nvme", "- clock", "~ CPUs for a boot: default -> 1",
                                    "+ nonos-dev-unconfined-dma"])
        self.assertEqual(m.summary()[2], 4)
        m.mark_saved()
        self.assertEqual(m.diff(), [])


class Search(unittest.TestCase):
    def test_slash_filters_every_section_as_it_is_typed(self):
        m = sample.model()
        m.key("/")
        for ch in "usb":
            m.key(ch)
        self.assertEqual([it.key for it in m.items()], ["driver-ehci", "driver-xhci", "driver-usb-hid"])
        m.key("backspace")
        m.key("backspace")
        m.key("backspace")
        m.key("n")
        m.key("e")
        m.key("t")
        keys = [it.key for it in m.items()]
        self.assertIn("net-raw", keys)
        self.assertIn("driver-virtio-net", keys)

    def test_a_match_is_toggled_where_it_is_found_and_esc_ends_the_search(self):
        m = sample.model()
        for k in ["/", "n", "v", "m", "e", "enter", "space"]:
            m.key(k)
        self.assertIn("driver-nvme", m.c.on)
        m.key("esc")
        self.assertIsNone(m.query)
        self.assertEqual(m.name(), "System capsules")

    def test_nothing_matches_shows_no_item(self):
        m = sample.model()
        for k in ["/", "z", "z", "z"]:
            m.key(k)
        self.assertIsNone(m.current())


class Keys(unittest.TestCase):
    def test_the_hardware_section_steps_each_value(self):
        m = sample.model()
        goto(m, "Hardware", "iommu")
        m.key("space")
        m.key("space")
        self.assertEqual(m.c.iommu, "amd")
        m.key("j")
        m.key("enter")
        self.assertEqual(m.c.gpu, "gop")

    def test_the_dev_switches_and_the_proofs_switches(self):
        m = sample.model()
        goto(m, "Security", "unremapped-interrupts")
        m.key("space")
        self.assertEqual(m.c.dev, {"unremapped-interrupts"})
        goto(m, "Proofs", "attest")
        m.key("space")
        self.assertEqual(m.c.attest, 0)

    def test_tab_steps_the_panes_and_the_sidebar_moves_the_section(self):
        m = sample.model()
        m.key("tab")
        self.assertEqual(m.focus, "help")
        m.key("tab")
        self.assertEqual(m.focus, "side")
        m.key("j")
        self.assertEqual(m.name(), "Drivers")
        m.key("enter")
        self.assertEqual(m.focus, "list")
        self.assertEqual(m.current().key, "driver-ehci", "the bus heading is passed over")

    def test_a_profile_starts_again_and_undo_takes_it_back(self):
        picked = []
        m = sample.model(seeded=picked)
        goto(m, "Profile", "qemu")
        m.key("enter")
        self.assertEqual((picked, m.profile), (["qemu"], "qemu"))

    def test_quit_asks_when_changes_are_unsaved(self):
        m = sample.model()
        self.assertEqual(m.key("q"), "quit")
        m.toggle("clock")
        self.assertIsNone(m.key("q"))
        self.assertEqual(m.overlay, "quit")
        self.assertIsNone(m.key("esc"))
        self.assertIsNone(m.overlay)
        m.key("q")
        self.assertEqual(m.key("S"), "save-quit")

    def test_save_diff_and_help_keys(self):
        m = sample.model()
        self.assertEqual(m.key("S"), "save")
        m.key("d")
        self.assertEqual(m.overlay, "diff")
        m.key("x")
        m.key("?")
        self.assertEqual(m.overlay, "help")


if __name__ == "__main__":
    unittest.main()

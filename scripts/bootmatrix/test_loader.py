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
"""Each matrix ESP boots only with the loader its profile names: the eth
ESP with dev-qemu, which turns the network on for an emulator, the up and
smp ESPs with standard-qemu. An ESP whose stamp names another policy, or
whose loader is not the one stamped, is refused before any cell boots."""

import tempfile
import unittest
from argparse import Namespace
from pathlib import Path

from .cells import CELLS
from .cli import images_for
from .loader import LOADER, POLICY, refusal, write_stamp

ROOT = Path(__file__).resolve().parents[2]


def esp(base, name, loader=b"loader"):
    d = Path(base) / f"esp-{name}"
    (d / LOADER).parent.mkdir(parents=True)
    (d / LOADER).write_bytes(loader)
    return d


class Loader(unittest.TestCase):
    def test_only_the_nic_profile_turns_the_network_on(self):
        self.assertEqual(POLICY, {"up": "standard-qemu", "smp": "standard-qemu", "eth": "dev-qemu", "usb": "standard-qemu"})
        vars_rs = (ROOT / "nonos-bootloader/src/boot_entry/vars.rs").read_text()
        self.assertIn('pub const EMULATION_CONSENT: bool = cfg!(feature = "dev-qemu");', vars_rs)

    def test_a_stamped_esp_boots_its_profile(self):
        with tempfile.TemporaryDirectory() as t:
            d = esp(t, "eth")
            write_stamp("eth", d)
            self.assertIsNone(refusal("eth", d))
            self.assertTrue(Path(str(d) + ".policy").read_text().startswith("dev-qemu "))

    def test_an_esp_stamped_for_another_policy_is_refused(self):
        with tempfile.TemporaryDirectory() as t:
            d = esp(t, "up")
            write_stamp("up", d)
            self.assertEqual(refusal("eth", d), "the eth ESP carries the standard-qemu loader, not dev-qemu")
            self.assertIn("carries the dev-qemu loader, not standard-qemu",
                          refusal("smp", self.stamped(t, "eth")))

    def stamped(self, t, profile):
        d = esp(t, f"{profile}-other")
        write_stamp(profile, d)
        return d

    def test_a_loader_swapped_after_the_stamp_is_refused(self):
        with tempfile.TemporaryDirectory() as t:
            d = esp(t, "smp")
            write_stamp("smp", d)
            (d / LOADER).write_bytes(b"another loader")
            self.assertEqual(refusal("smp", d), "the loader in the smp ESP is not the one its stamp names")

    def test_an_unstamped_esp_is_refused(self):
        with tempfile.TemporaryDirectory() as t:
            self.assertIn("no loader stamp beside the up ESP", refusal("up", esp(t, "up")))

    def test_the_run_refuses_before_any_cell_boots(self):
        cell = next(c for c in CELLS if c.profile == "eth")
        with tempfile.TemporaryDirectory() as t:
            d = esp(t, "eth")
            write_stamp("up", d)
            with self.assertRaises(SystemExit) as stop:
                images_for(Namespace(esp=[("eth", str(d))]), [cell])
            self.assertIn("carries the standard-qemu loader, not dev-qemu", str(stop.exception))
            write_stamp("eth", d)
            self.assertEqual(images_for(Namespace(esp=[("eth", str(d))]), [cell]), {"eth": str(d)})

    def test_make_packs_each_profile_with_its_policy_and_drops_the_build(self):
        mk = (ROOT / "mk/40-boot-verify.mk").read_text()
        for profile in POLICY:
            self.assertIn(f"\t$(call nonos_matrix_esp,{profile},", mk)
        recipe = mk[mk.index("define nonos_matrix_esp"):mk.index("endef", mk.index("define nonos_matrix_esp"))]
        steps = ["BOOTLOADER_POLICY=$(call matrix_policy,$(1)) nonos-mk-esp",
                 "cp -R $(ESP_DIR) $(BOOT_MATRIX_DIR)/esp-$(1)",
                 "scripts/boot_matrix.py --stamp $(1)=$(BOOT_MATRIX_DIR)/esp-$(1)",
                 "rm -f $(NONOS_BOOT_EFI)"]
        at = [recipe.index(s) for s in steps]
        self.assertEqual(at, sorted(at), "packed, copied, stamped, then the build dropped")


if __name__ == "__main__":
    unittest.main()

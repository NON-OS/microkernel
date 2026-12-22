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

"""The menu: its choice keeps what is required on and writes exactly what
it shows through tools/nonos-config, its keys walk the screens, and on a
terminal it starts and leaves without touching .nonos-config."""

import os
import pty
import select
import subprocess
import shutil
import tempfile
import sys
import time
import unittest

from nonos_menu import Choice, load, mandatory, parse_config, parse_list, run_tool, save, slugs_of

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

LIST = """System capsules:
  vfs                  nonos-capsule-vfs              vfs
  clock                nonos-capsule-clock            clock

Drivers:
  nvme                 nonos-capsule-driver-nvme      driver.nvme0
"""


def small():
    areas = parse_list(LIST)
    return Choice(areas, ["vfs"], ["nvme"], rollback="7")


class Model(unittest.TestCase):
    def test_the_list_is_read_by_area(self):
        areas = parse_list(LIST)
        self.assertEqual(areas["System capsules"], [("vfs", "nonos-capsule-vfs"), ("clock", "nonos-capsule-clock")])
        self.assertEqual(areas["Drivers"], [("nvme", "nonos-capsule-driver-nvme")])

    def test_a_required_slug_stays_on(self):
        c = small()
        self.assertIn("vfs", c.on)
        self.assertFalse(c.toggle("vfs"))
        self.assertIn("vfs", c.on)
        self.assertTrue(c.toggle("clock"))
        self.assertIn("clock", c.on)

    def test_the_flags_carry_the_choice_and_keep_the_rollback(self):
        c = small()
        self.assertEqual(c.args(), ["--components", "nvme,vfs", "--attest", "1", "--kernel-attest", "1",
                                    "--rollback", "7", "--boot-smp", "", "--boot-iommu", "off",
                                    "--boot-gpu", "virtio-gpu", "--dev-optin", ""])

    def test_config_values_and_features_are_read(self):
        cfg = parse_config("# x\nNONOS_CUSTOM_SLUGS := a b\nNONOS_ATTEST := 0\n")
        self.assertEqual(cfg, {"NONOS_CUSTOM_SLUGS": "a b", "NONOS_ATTEST": "0"})
        self.assertEqual(slugs_of("microkernel-core,nonos-capsule-clock", parse_list(LIST)), {"clock"})
        self.assertEqual(mandatory('X=1\nMANDATORY_SLUGS="a b"\n'), ["a", "b"])


class Tree(unittest.TestCase):
    def test_a_saved_choice_loads_back_the_same(self):
        d = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, d)
        path = os.path.join(d, "nonos-config")
        os.environ["NONOS_CONFIG_FILE"] = path
        self.addCleanup(os.environ.pop, "NONOS_CONFIG_FILE")
        c = load(ROOT)
        c.toggle(next(s for s, _ in c.areas["Drivers"] if s not in c.mandatory))
        c.smp, c.iommu, c.gpu, c.dev = "16", "amd", "gop", {"unremapped-interrupts"}
        save(c, ROOT)
        again = load(ROOT)
        self.assertEqual((again.on, again.smp, again.iommu, again.gpu, again.dev, again.rollback),
                         (c.on, "16", "amd", "gop", {"unremapped-interrupts"}, c.rollback))
        with open(path) as f:
            cfg = parse_config(f.read())
        self.assertNotIn("nonos-dev-", cfg["NONOS_CUSTOM_FEATURES"], "the image of the file never takes them")
        self.assertEqual(cfg["NONOS_DEV_FEATURES"], "nonos-dev-unremapped-interrupts")

    def test_the_tool_refuses_a_machine_no_boot_takes_and_writes_nothing(self):
        d = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, d)
        path = os.path.join(d, "nonos-config")
        os.environ["NONOS_CONFIG_FILE"] = path
        self.addCleanup(os.environ.pop, "NONOS_CONFIG_FILE")
        for bad in (["--boot-smp", "257"], ["--boot-smp", "0"], ["--boot-iommu", "arm"],
                    ["--boot-gpu", "vga"], ["--dev-optin", "release"]):
            with self.assertRaises(subprocess.CalledProcessError, msg=bad):
                run_tool(ROOT, "--seed", "minimal", *bad)
            self.assertFalse(os.path.exists(path), bad)

    def test_the_flags_give_back_the_same_choice(self):
        c = load(ROOT)
        c.toggle(next(s for s, _ in c.areas["Applications"] if s not in c.mandatory))
        feats = run_tool(ROOT, *c.args(), "--print-features")
        self.assertEqual(slugs_of(feats, c.areas), c.on)

    def drive(self, keys, env):
        """Run tools/nonos-menu on a pseudo-terminal, send each key once the
        screen is up, and return the output and the exit status."""
        try:
            a, b = os.openpty()
            os.close(a)
            os.close(b)
        except OSError:
            self.skipTest("no pseudo-terminal in this sandbox")
        pid, fd = pty.fork()
        if pid == 0:
            os.chdir(ROOT)
            os.environ.update(env, TERM="xterm", LINES="48", COLUMNS="160")
            os.execv(sys.executable, [sys.executable, "tools/nonos-menu"])
        out, sent, deadline = b"", False, time.time() + 60
        while time.time() < deadline:
            r, _, _ = select.select([fd], [], [], 0.2)
            if r:
                try:
                    chunk = os.read(fd, 65536)
                except OSError:
                    break
                if not chunk:
                    break
                out += chunk
            if not sent and b"capsules on" in out:
                for k in keys:
                    os.write(fd, k)
                    time.sleep(0.05)
                sent = True
        _, status = os.waitpid(pid, 0)
        self.assertTrue(sent, out[-300:])
        return out, os.waitstatus_to_exitcode(status)

    def test_on_a_terminal_it_starts_and_leaves_without_saving(self):
        d = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, d)
        path = os.path.join(d, "nonos-config")
        out, code = self.drive([b"q"], {"NONOS_CONFIG_FILE": path})
        self.assertEqual(code, 0)
        self.assertIn(b"left as it was", out)
        self.assertFalse(os.path.exists(path))

    def test_keys_on_a_terminal_save_the_choice_they_made(self):
        d = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, d)
        path = os.path.join(d, "nonos-config")
        # Space turns the first system capsule off; then the sidebar, four
        # sections down to Hardware, the CPU count one step; S saves, q quits.
        keys = [b" ", b"h", b"j", b"j", b"j", b"j", b"l", b" ", b"S", b"q"]
        out, code = self.drive(keys, {"NONOS_CONFIG_FILE": path})
        self.assertEqual(code, 0, out[-300:])
        self.assertIn(b".nonos-config saved", out)
        with open(path) as f:
            cfg = parse_config(f.read())
        first = sorted(s for s, _ in load(ROOT).areas["System capsules"])[0]
        self.assertNotIn(first, cfg["NONOS_CUSTOM_SLUGS"].split())
        self.assertEqual(cfg["NONOS_BOOT_SMP"], "1")

if __name__ == "__main__":
    unittest.main()

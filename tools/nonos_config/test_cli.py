# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""tools/nonos-config on the sample catalogue: every option, what a choice
starts from, every exit status, and one JSON value for each answer."""

import contextlib
import io
import json
import os
import tempfile
import unittest
from unittest import mock

from nonos_config import cli, prompts
from nonos_config.choice import Choice
from nonos_config.file import load, read_text, render
from nonos_config.sample import catalogue

CAT = catalogue()


class Case(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory(prefix="a tree with spaces ")
        self.addCleanup(d.cleanup)
        self.root, self.refusals = d.name, []
        self.path = os.path.join(self.root, ".nonos-config")
        for name, new in (("nonos_config.cli.read", lambda root: CAT), ("nonos_config.prompts.read", lambda root: CAT),
                          ("nonos_config.cli.refused", lambda *a: self.refusals)):
            p = mock.patch(name, new)
            p.start()
            self.addCleanup(p.stop)
        env = mock.patch.dict(os.environ)
        env.start()
        self.addCleanup(env.stop)
        os.environ.pop("NONOS_CONFIG_FILE", None)

    def run_(self, *argv, stdin=""):
        """(status, standard output, standard error)"""
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            status = cli.main(list(argv), self.root, io.StringIO(stdin))
        return status, out.getvalue(), err.getvalue()

    def choice(self, path=None):
        c, bad, stale = load(path or self.path, CAT)
        self.assertEqual((bad, stale), ([], []))
        return c


class Starts(Case):
    def test_what_a_choice_starts_from(self):
        for argv, on in ((("--attest", "1"), CAT.seed("full")), (("--add", "clock"), CAT.mandatory | {"clock"}),
                         (("--seed", "qemu"), CAT.seed("qemu")), (("--seed=minimal",), CAT.mandatory),
                         (("--components", "clock"), CAT.mandatory | {"clock"}),
                         (("--remove", "clock"), CAT.seed("full") - {"clock"})):
            self.assertEqual(self.run_(*argv)[0], 0, argv)
            self.assertEqual(self.choice().on, on, argv)

    def test_a_goal_starts_as_make_menu_makes_it(self):
        from nonos_config.goals import GOALS, choice_of
        for g in GOALS:
            want = choice_of(g, CAT)
            if want is None:
                status, _, err = self.run_("--goal", g.name)
                self.assertEqual(status, 1, g.name)
                self.assertIn("no such goal", err)
                continue
            self.assertEqual(self.run_("--goal", g.name.upper())[0], 0, g.name)
            got = self.choice()
            self.assertEqual((got.on, got.options, got.loader), (want.on, want.options, want.loader), g.name)
        self.run_("--goal", "Desktop", "--add", "clock")
        self.assertIn("clock", self.choice().on, "a change after the goal")
        status, _, err = self.run_("--goal", "Laptop")
        self.assertEqual(status, 1)
        self.assertIn("the goals of this tree are Desktop", err)

    def test_keep_changes_the_saved_file_and_leaves_the_rest(self):
        self.run_("--seed", "minimal", "--boot-smp", "8", "--rollback", "4")
        self.assertEqual(self.run_("--keep", "--add", "clock")[0], 0)
        c = self.choice()
        self.assertEqual((c.on, c.smp, c.rollback), (CAT.mandatory | {"clock"}, "8", "4"))

    def test_the_options_work_in_order(self):
        self.run_("--seed", "minimal", "--add", "clock,browser", "--remove", "clock", "--add", "terminal")
        self.assertEqual(self.choice().on, CAT.mandatory | {"browser", "terminal"})

    def test_with_needs(self):
        self.run_("--seed", "minimal", "--add", "browser,driver-usb-hid", "--with-needs")
        self.assertEqual(self.choice().on, CAT.mandatory | {"browser", "net-core", "driver-virtio-net", "driver-usb-hid", "driver-ehci",
                                                                  "compositor", "driver-bga"})

    def test_every_value(self):
        self.run_("--seed", "minimal", "--attest", "0", "--kernel-attest", "0", "--rollback", "007", "--boot-smp", "16",
                  "--boot-iommu", "amd", "--boot-gpu", "gop", "--dev-optin", "unconfined-dma,unremapped-interrupts",
                  "--boot-blank", "016", "--boot-package-drive", "p.img")
        self.assertEqual(self.choice(), Choice(CAT.mandatory, 0, 0, "7", "16", "amd", "gop",
                                               frozenset({"unconfined-dma", "unremapped-interrupts"}), blank="16", packages="p.img"))

    def test_the_file_named_in_the_environment(self):
        os.environ["NONOS_CONFIG_FILE"] = other = os.path.join(self.root, "other")
        self.run_("--seed", "minimal")
        self.assertTrue(os.path.exists(other))
        self.assertFalse(os.path.exists(self.path))


class Names(Case):
    def test_a_choice_goes_out_and_comes_back(self):
        self.run_("--seed", "qemu", "--boot-smp", "4")
        self.assertEqual(self.run_("--export", "desk")[0], 0)
        self.assertEqual(self.run_("--names")[1], "desk\n")
        self.assertEqual(json.loads(self.run_("--names", "--json")[1])["names"], ["desk"])
        want = self.choice()
        self.run_("--seed", "minimal")
        self.assertEqual(self.run_("--import", "desk")[0], 0)
        self.assertEqual(self.choice(), want)
        path = os.path.join(self.root, "x.cfg")
        self.run_("--export", path)
        self.assertEqual(self.choice(path), want)
        text = self.run_("--export", "-")[1]
        self.assertEqual(text, render(want, CAT))
        self.run_("--seed", "minimal")
        self.assertEqual(self.run_("--import", "-", stdin=text)[0], 0)
        self.assertEqual(self.choice(), want)

    def test_a_choice_handed_to_another_tree_builds_the_same_features(self):
        self.run_("--goal", "Server", "--remove", "browser", "--boot-smp", "4", "--name", "desk two")
        text, here = self.run_("--export", "-")[1], self.run_("--print-features")[1]
        other = tempfile.TemporaryDirectory()
        self.addCleanup(other.cleanup)
        mine, self.root = self.root, other.name
        self.assertEqual(self.run_("--import", "-", stdin=text)[0], 0)
        self.assertEqual(self.run_("--print-features")[1], here, "the features make image builds")
        self.assertEqual(self.run_("--export", "-")[1], text, "the same file, byte for byte")
        self.root = mine

    def test_a_bad_file_is_not_imported(self):
        self.run_("--seed", "minimal")
        before = read_text(self.path)
        status, _, err = self.run_("--import", "-", stdin="NONOS_ATTES := 1\n")
        self.assertEqual(status, 1)
        self.assertIn("standard input: line 1: no such setting", err)
        self.assertEqual(read_text(self.path), before)

    def test_a_name_that_is_none(self):
        self.assertIn("no choice of that name: desk", self.run_("--import", "desk")[2])
        self.assertIn("no name for a configuration", self.run_("--seed", "full", "--export", "My Desk")[2])


class Answers(Case):
    def test_check(self):
        self.run_("--seed", "qemu", "--add", "driver-nvme", "--boot-iommu", "intel", "--boot-gpu", "bga")
        self.assertEqual(self.run_("--check")[:2], (0, ".nonos-config: make image can build it\n"))
        got = json.loads(self.run_("--check", "--json")[1])
        self.assertEqual(got, {"schema": 1, "source": ".nonos-config", "ok": True, "refused": [], "notes": []})
        self.refusals = ["not together"]
        status, out, _ = self.run_("--check", self.path, "--json")
        self.assertEqual((status, json.loads(out)["ok"], json.loads(out)["refused"]), (1, False, ["not together"]))
        self.assertEqual(self.run_("--seed", "full", "--boot-iommu", "amd", "--boot-gpu", "bga", "--check")[:2], (1, "the choice: refused: not together\n"))

    def test_check_refuses_a_stale_file_and_keep_puts_it_right(self):
        self.run_("--seed", "minimal")
        text = read_text(self.path).replace("SLUGS := ", "SLUGS := clock ")
        with open(self.path, "w") as f:
            f.write(text)
        status, out, _ = self.run_("--check")
        self.assertEqual(status, 1)
        self.assertIn("does not match", out)
        self.assertEqual(self.run_("--keep")[0], 0)
        self.assertEqual(self.run_("--check")[0], 0)

    def test_diff(self):
        self.run_("--seed", "minimal", "--add", "clock")
        self.assertEqual(self.run_("--diff", "minimal")[:2], (3, "from minimal to .nonos-config:\n  + clock\n"))
        self.assertEqual(self.run_("--diff", self.path)[0], 0)
        got = json.loads(self.run_("--keep", "--remove", "clock", "--boot-smp", "2", "--diff", self.path, "--json")[1])
        self.assertFalse(got["same"])
        self.assertEqual(got["changes"], [
            {"change": "remove", "kind": "component", "name": "clock", "was": None, "now": None},
            {"change": "set", "kind": "setting", "name": "CPUs of a boot", "was": "default", "now": "2"}])

    def test_a_diff_says_which_settings_no_build_reads(self):
        self.run_("--seed", "minimal")
        code, out = self.run_("--keep", "--name", "Mine", "--boot-smp", "2", "--diff", self.path)[:2]
        self.assertIn("~ name: default -> Mine (no build reads it)", out)
        self.assertIn("~ CPUs of a boot: default -> 2\n", out)
        got = json.loads(self.run_("--keep", "--name", "Mine", "--diff", self.path, "--json")[1])
        self.assertEqual(got["changes"], [{"change": "set", "kind": "unread", "name": "name", "was": "default", "now": "Mine"}])

    def test_show_and_list(self):
        self.run_("--seed", "minimal", "--add", "browser")
        self.assertIn("note: browser does not work: it needs compositor and net-core", self.run_("--show")[1])
        got = json.loads(self.run_("--show", "--json")[1])
        self.assertEqual(got["config"]["components"], ["browser", "policy", "vfs"])
        self.assertEqual(got["config"]["boot"], {
            "cpus": None, "iommu": "intel", "display": "virtio-gpu", "memory": None, "tpm": "crb", "network": "nat", "capture": "off",
            "disk": "virtio", "blank_disk_gib": None, "screen": None, "packages_drive": None, "models_drive": None})
        rows = {c["slug"]: c for c in json.loads(self.run_("--list", "--json")[1])["components"]}
        self.assertEqual((rows["browser"]["needs"], rows["vfs"]["required"], rows["driver-usb-hid"]["needs_one_of"]),
                         (["compositor", "net-core"], True, ["driver-ehci", "driver-xhci"]))
        self.assertEqual((rows["driver-usb-hid"]["needs_words"], rows["vfs"]["works_with_less_without"]),
                         (["a USB port driver"], ["a disk driver"]))
        self.assertIn("  driver-nvme          nonos-capsule-driver-nvme      driver.nvme0\n", self.run_("--list")[1])

    def test_what_reads_writes_nothing(self):
        for argv in (("--list",), ("--names",), ("--seed", "full", "--show"), ("--seed", "full", "--check"),
                     ("--seed", "full", "--dry-run"), ("--seed", "full", "--print-features"), ("--seed", "full", "--export", "-")):
            self.assertEqual(self.run_(*argv)[0], 0, argv)
            self.assertEqual(os.listdir(self.root), [], argv)
        self.assertEqual(self.run_("--seed", "minimal", "--print-features")[1],
                         "microkernel-core,nonos-production,capsule-serial-debug,nonos-capsule-policy,nonos-capsule-vfs\n")

    def test_saving_twice_says_that_nothing_changed(self):
        self.assertIn("Wrote .nonos-config (2 components).", self.run_("--seed", "minimal")[1])
        self.assertIn("No change to .nonos-config", self.run_("--seed", "minimal")[1])
        self.assertFalse(json.loads(self.run_("--seed", "minimal", "--json")[1])["written"])


class Refusals(Case):
    def test_a_desktop_under_the_name_of_a_program_is_refused(self):
        with mock.patch.object(type(CAT), "desktop_named", return_value="clock"):
            status, _, err = self.run_("--seed", "qemu")
        self.assertEqual((status, err.count("--seed minimal --add clock")), (1, 1))

    def test_each_refusal_says_why_and_writes_nothing(self):
        for argv, said in ((("--add", "clok"), "no such component: clok, did you mean clock?"),
                           (("--remove", "nope"), "no such component: nope"), (("--remove", "vfs"), "required, so never off: vfs; every image has it, so leave it on"),
                           (("--seed", "qemo"), "no such seed: qemo, did you mean qemu?"), (("--boot-smp", "257"), "from 1 to 256"),
                           (("--boot-gpu", "vga"), "virtio-gpu, gop or bga"), (("--attest", "yes"), "must be 0 or 1"),
                           (("--rollback", "x"), "must be a number"), (("--dev-optin", "x"), "no such development opt-in"),
                           (("--keep",), "no .nonos-config"), (("--show",), "no .nonos-config")):
            status, out, err = self.run_(*argv)
            self.assertEqual((status, out), (1, ""), argv)
            self.assertIn(said, err)
            self.assertEqual(os.listdir(self.root), [], argv)
        got = json.loads(self.run_("--add", "clok", "--json")[1])
        self.assertEqual((got["status"], len(got["error"])), (1, 1))

    def test_a_command_line_that_is_none(self):
        for argv, said in ((("--ad", "x"), "unknown option: --ad, did you mean --add?"), (("full",), "unknown option: full"),
                           (("--add",), "--add wants a value"), (("--show", "--list"), "one action at a time")):
            status, _, err = self.run_(*argv)
            self.assertEqual(status, 64, argv)
            self.assertIn(said, err)

    def test_help_names_every_option(self):
        for flag in cli.FLAGS + cli.VALUED + ("--check",):
            self.assertIn(flag, cli.__doc__)


class Prompts(Case):
    def ask(self, *replies):
        it, said = iter(replies), []

        def line(_question):
            try:
                return next(it)
            except StopIteration:
                raise EOFError from None
        status = prompts.ask(self.root, prompts.Asker(line, said.append))
        return status, "\n".join(said)

    def test_the_answers_make_the_choice(self):
        system = CAT.group("system")
        n = str(system.index("clock") + 1)
        status, said = self.ask("3", f"{n} 99", "", "", "", "", "5", "8", "intel", "gop", "none", "y")
        self.assertEqual(status, 0, said)
        self.assertIn("no such number: 99", said)
        self.assertEqual(self.choice(), Choice(CAT.mandatory | {"clock"}, 1, 1, "5", "8", "intel", "gop"))

    def test_an_app_brings_what_it_needs(self):
        n = str(CAT.group("app").index("browser") + 1)
        self.ask("3", "", "", "", n)
        self.assertEqual(self.choice().on, CAT.mandatory | {"browser", "net-core", "driver-virtio-net", "compositor", "driver-bga"})

    def test_no_and_no_answers_write_nothing(self):
        self.assertEqual(self.ask("3", *[""] * 9, "n")[0], 1)
        with self.assertRaisesRegex(cli.ConfigError, "no answers"):
            self.ask()
        self.assertEqual(os.listdir(self.root), [])

    def test_the_saved_choice_is_where_it_starts(self):
        self.run_("--seed", "qemu", "--boot-smp", "4")
        want = self.choice()
        self.assertIn("No change to .nonos-config", self.ask("")[1])
        self.assertEqual(self.choice(), want)


if __name__ == "__main__":
    unittest.main()

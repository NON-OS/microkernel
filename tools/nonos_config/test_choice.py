# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A choice and its file on the sample catalogue: what each component needs,
the seeds, every way a file can be wrong, and the same bytes each time."""

import itertools
import os
import tempfile
import unittest
from unittest import mock

from nonos_config import file as F
from nonos_config import cli, flags
from nonos_config.choice import Choice, faults, features, notes
from nonos_config.diff import changes
from nonos_config.sample import catalogue

CAT = catalogue()
BASE = Choice(CAT.mandatory)


class Needs(unittest.TestCase):
    def test_a_component_brings_what_it_needs(self):
        self.assertEqual(CAT.wanted("browser", CAT.mandatory), ["net-dns"])
        self.assertEqual(CAT.wanted("browser", {"net-dns"}), [])
        self.assertEqual(CAT.wanted("driver-usb-hid", set()), ["driver-xhci"], "the first host controller")
        self.assertEqual(CAT.wanted("driver-usb-hid", {"driver-ehci"}), [], "any host controller will do")

    def test_what_is_needed_brings_its_own_needs(self):
        cat = catalogue((("kiosk", "app.kiosk", "", ("browser",)),))
        self.assertEqual(cat.wanted("kiosk", set()), ["browser", "net-dns"])

    def test_what_needs_a_component_is_named(self):
        self.assertEqual(CAT.needed_by("net-dns", {"net-dns", "browser"}), ["browser"])
        self.assertEqual(CAT.needed_by("driver-xhci", {"driver-xhci", "driver-usb-hid"}), ["driver-usb-hid"])
        self.assertEqual(CAT.needed_by("driver-xhci", {"driver-xhci", "driver-ehci", "driver-usb-hid"}), [])

    def test_what_is_unmet_is_named(self):
        self.assertEqual(CAT.unmet({"browser", "driver-usb-hid"}),
                         [("browser", ["net-dns"]), ("driver-usb-hid", ["driver-xhci or driver-ehci"])])
        self.assertEqual(CAT.unmet({"browser", "net-dns"}), [])

    def test_seeds(self):
        self.assertEqual(CAT.seed("minimal"), {"vfs", "policy"})
        self.assertEqual(CAT.seed("full"), set(CAT.metas) - {"lab-probe", "net-raw"})
        self.assertEqual(CAT.seed("qemu"), {"vfs", "policy", "terminal"})
        self.assertEqual(CAT.seed("microkernel-small"), CAT.seed("qemu"))
        self.assertEqual(CAT.seed("server"), {"vfs", "policy"}, "what the profile drops is left out")
        self.assertEqual((CAT.beside("server"), CAT.beside("qemu"), CAT.beside("full")), (["nonos-server"], [], []))
        for name in ("nothing", "microkernel-none", "nonos-capsule-vfs"):
            with self.assertRaises(KeyError):
                CAT.seed(name)

    def test_a_capsule_of_the_store_is_no_component(self):
        self.assertNotIn("font-pack", CAT.metas)
        self.assertEqual(CAT.store_only, {"font-pack"})


class Values(unittest.TestCase):
    def test_each_value_out_of_range_is_named_and_the_edges_are_taken(self):
        for field, good, bad in (("smp", ("", "1", "256"), ("0", "257", "-1", "eight", "\u0663")),
                                 ("iommu", ("off", "intel", "amd"), ("arm", "")), ("rollback", ("0", str(2 ** 32 - 1)), ("", "x", "-1", str(2 ** 32))),
                                 ("gpu", ("virtio-gpu", "gop", "bga"), ("vga",)), ("attest", (0, 1, "1"), ("2", "on")),
                                 ("kernel_attest", (0, 1), ("yes",))):
            for v in good:
                self.assertEqual(faults(BASE.but(**{field: v}), CAT), [], (field, v))
            for v in bad:
                self.assertEqual(len(faults(BASE.but(**{field: v}), CAT)), 1, (field, v))

    def test_an_unknown_word_is_named_with_the_closest_known_one(self):
        self.assertEqual(faults(BASE.but(on=BASE.on | {"broswer"}), CAT), ["no such component: broswer, did you mean browser?"])
        self.assertEqual(faults(BASE.but(dev=frozenset({"unconfined"})), CAT),
                         ["no such development opt-in: unconfined, did you mean unconfined-dma?"])

    def test_the_notes_say_what_weakens_or_breaks_the_image(self):
        c = Choice(BASE.on | {"browser"}, attest=0, dev=frozenset({"unconfined-dma"}), extra=("nonos-x",))
        said = " ".join(notes(c, CAT))
        for word in ("browser needs net-dns", "by hand: nonos-x", "make dev-image alone", "every image is attested"):
            self.assertIn(word, said)
        self.assertEqual(notes(BASE, CAT), [])

    def test_the_features_are_the_base_then_the_components_in_order(self):
        c = Choice(frozenset({"vfs", "policy", "clock"}), extra=("nonos-x",))
        self.assertEqual(features(c, CAT), ["microkernel-core", "nonos-production", "capsule-serial-debug",
                                            "nonos-capsule-clock", "nonos-capsule-policy", "nonos-capsule-vfs", "nonos-x"])


class Files(unittest.TestCase):
    def back(self, c):
        return F.choice_of(F.values(F.render(c, CAT)), CAT)

    def test_every_choice_reads_back_the_same(self):
        for smp, iommu, gpu, dev, attest in itertools.product(("", "8"), ("off", "amd"), ("virtio-gpu", "bga"),
                                                              ((), ("unconfined-dma",)), (0, 1)):
            c = Choice(BASE.on | {"clock", "browser"}, attest, 1 - attest, "3", smp, iommu, gpu, frozenset(dev), ("nonos-x",))
            self.assertEqual(self.back(c), (c, [], []))

    def test_the_same_choice_gives_the_same_bytes_in_any_order(self):
        texts = {F.render(Choice(frozenset(p) | BASE.on), CAT) for p in itertools.permutations(("clock", "browser", "net-dns"))}
        self.assertEqual(len(texts), 1)
        self.assertTrue(texts.pop().endswith("NONOS_DEV_FEATURES :=\n"))

    def test_a_file_of_the_earlier_tool_loads(self):
        old = ('# NONOS kernel build configuration.\n# Generated by tools/nonos-config. Edit by hand.\n'
               "NONOS_PROFILE := custom\nNONOS_CUSTOM_SLUGS := clock font-pack policy vfs\n"
               "NONOS_CUSTOM_FEATURES := microkernel-core,nonos-production,capsule-serial-debug,nonos-capsule-clock,"
               "nonos-capsule-font-pack,nonos-capsule-policy,nonos-capsule-vfs\nNONOS_ATTEST := 1\n"
               "NONOS_STARK_KERNEL_ATTEST := 0\nNONOS_ROLLBACK_INDEX := 2\nNONOS_BOOT_SMP := \nNONOS_BOOT_IOMMU := off\n"
               "NONOS_BOOT_GPU := gop\n# make dev-image only; the kernel refuses these beside nonos-production.\n"
               "NONOS_DEV_FEATURES := nonos-dev-unconfined-dma \n")
        c, bad, gone = F.choice_of(F.values(old), CAT)
        self.assertEqual(c, Choice(BASE.on | {"clock"}, 1, 0, "2", "", "off", "gop", frozenset({"unconfined-dma"})))
        self.assertEqual((bad, len(gone)), ([], 1))
        self.assertIn("font-pack", gone[0])

    def test_a_file_from_before_the_machine_fields_and_one_of_a_profile_load(self):
        c, bad, _ = F.choice_of(F.values("NONOS_PROFILE := custom\nNONOS_CUSTOM_SLUGS := clock\n"), CAT)
        self.assertEqual((c, bad), (Choice(BASE.on | {"clock"}), []))
        c, bad, _ = F.choice_of(F.values("NONOS_PROFILE := microkernel-small\n"), CAT)
        self.assertEqual((c, bad), (Choice(CAT.seed("qemu")), []))
        c, bad, _ = F.choice_of(F.values("NONOS_CUSTOM_FEATURES := microkernel-core,nonos-capsule-clock\n"), CAT)
        self.assertEqual((c, bad), (Choice(BASE.on | {"clock"}), []))

    def test_a_list_of_features_behind_its_components_is_stale(self):
        good = F.render(Choice(BASE.on | {"clock"}), CAT)
        self.assertEqual(F.choice_of(F.values(good), CAT)[2], [])
        for bad in (good.replace("SLUGS := clock ", "SLUGS := "), good.replace(",nonos-capsule-clock", "")):
            c, wrong, stale = F.choice_of(F.values(bad), CAT)
            self.assertEqual((wrong, len(stale)), ([], 1))
            self.assertIn("(nonos-capsule-clock)", stale[0])
            self.assertEqual(F.choice_of(F.values(F.render(c, CAT)), CAT), (c, [], []))

    def test_each_bad_line_is_named_by_its_number(self):
        for text, want in (("NONOS_ATTES := 1", "line 1: no such setting: NONOS_ATTES, did you mean NONOS_ATTEST?"),
                           ("# x\nhello", "line 2: not NAME := VALUE: hello"),
                           ("NONOS_ATTEST := 1\nNONOS_ATTEST := 0", "line 2: NONOS_ATTEST is there twice"),
                           ("NONOS_BOOT_SMP := $(shell id)", "line 1: NONOS_BOOT_SMP is taken as written, so it holds no $")):
            with self.assertRaises(F.ConfigError) as e:
                F.values(text)
            self.assertEqual(e.exception.lines, [want])
        with self.assertRaises(F.ConfigError) as e:
            F.values("a\nb\n")
        self.assertEqual(len(e.exception.lines), 2, "every bad line at once")

    def test_a_bad_value_is_named_and_left_out(self):
        c, bad, _ = F.choice_of(F.values("NONOS_CUSTOM_SLUGS := clock nope\nNONOS_BOOT_SMP := 999\nNONOS_BOOT_GPU := bga\n"
                                         "NONOS_DEV_FEATURES := release\nNONOS_ATTEST := maybe\n"), CAT)
        self.assertEqual(c, Choice(BASE.on | {"clock"}, gpu="bga"))
        self.assertEqual(len(bad), 4, bad)
        self.assertTrue(F.choice_of(F.values("NONOS_PROFILE := nope\n"), CAT)[1])
        self.assertTrue(F.choice_of(F.values("NONOS_PROFILE := custom\n"), CAT)[1])


class Writing(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.dir, self.path = d.name, os.path.join(d.name, "sub", "cfg")

    def test_it_is_written_once_and_whole(self):
        self.assertTrue(F.write(self.path, "a\n"))
        before = os.stat(self.path)
        self.assertFalse(F.write(self.path, "a\n"), "the same text touches nothing")
        self.assertEqual(os.stat(self.path).st_mtime_ns, before.st_mtime_ns)
        self.assertTrue(F.write(self.path, "b\n"))
        self.assertEqual(F.read_text(self.path), "b\n")
        self.assertEqual(os.listdir(os.path.dirname(self.path)), ["cfg"], "no temporary file is left")

    def test_a_read_only_file_is_left_alone(self):
        F.write(self.path, "a\n")
        os.chmod(self.path, 0o444)
        with self.assertRaisesRegex(F.ConfigError, "read-only"):
            F.write(self.path, "b\n")
        self.assertEqual(F.read_text(self.path), "a\n")

    def test_a_link_stays_a_link_and_the_mode_stays(self):
        F.write(self.path, "a\n")
        os.chmod(self.path, 0o640)
        link = os.path.join(self.dir, "link")
        os.symlink(self.path, link)
        F.write(link, "b\n")
        self.assertTrue(os.path.islink(link))
        self.assertEqual((F.read_text(self.path), os.stat(self.path).st_mode & 0o777), ("b\n", 0o640))

    def test_what_cannot_be_read_or_written_says_so(self):
        with self.assertRaisesRegex(F.ConfigError, "cannot read"):
            F.read_text(self.dir)
        with open(os.path.join(self.dir, "bytes"), "wb") as f:
            f.write(b"\xff\xfe")
        with self.assertRaisesRegex(F.ConfigError, "not UTF-8"):
            F.read_text(f.name)
        with self.assertRaisesRegex(F.ConfigError, "cannot write"):
            F.write(os.path.join(f.name, "below-a-file"), "a\n")


class Difference(unittest.TestCase):
    def test_every_kind_of_change_is_said(self):
        now = BASE.but(on=(BASE.on | {"clock"}) - {"policy"}, attest=0, smp="4", dev=frozenset({"unconfined-dma"}), extra=("nonos-x",))
        self.assertEqual([c.text() for c in changes(BASE, now)],
                         ["+ clock", "- policy", "+ unconfined-dma", "+ nonos-x", "~ CPUs of a boot: default -> 4",
                          "~ NONOS_ATTEST: 1 -> 0"])
        self.assertEqual(changes(now, now), [])
        self.assertEqual(changes(BASE.but(attest="1"), BASE), [])


class Flags(unittest.TestCase):
    def test_the_command_of_a_choice_makes_that_choice(self):
        for c in (BASE, Choice(CAT.seed("qemu"), smp="4"), Choice(CAT.seed("full") - {"clock"}),
                  Choice(CAT.mandatory | {"clock"}, rollback="9", iommu="amd", gpu="gop", dev=frozenset({"unconfined-dma"}))):
            with mock.patch.object(cli, "read", lambda root: CAT):
                self.assertEqual(cli.Run("/", flags.words(c, CAT)).choice(), c)

    def test_it_is_the_shortest(self):
        self.assertEqual(flags.words(Choice(CAT.seed("qemu"), smp="4"), CAT), ["--seed", "qemu", "--boot-smp", "4"])


if __name__ == "__main__":
    unittest.main()

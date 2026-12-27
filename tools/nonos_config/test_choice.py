# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A choice and its file on the sample catalogue: what each component needs,
the seeds, every way a file can be wrong, and the same bytes each time."""

import itertools
import os
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

from nonos_config import file as F
from nonos_config import capsules, cli, flags, goals
from nonos_config.choice import Choice, faults, features, notes, of_seed
from nonos_config.diff import changes
from nonos_config.jobs import broken, components, mended, parts, starts
from nonos_config.options import BY_FEATURE
from nonos_config.sample import catalogue

CAT = catalogue()
BASE = Choice(CAT.mandatory)


class Needs(unittest.TestCase):
    def test_a_component_brings_what_it_needs(self):
        self.assertEqual(CAT.wanted("driver-usb-hid", set()), ["driver-ehci"], "the first driver of a class")
        self.assertEqual(CAT.wanted("driver-usb-hid", {"driver-xhci"}), [], "any of them will do")
        self.assertEqual(CAT.wanted("compositor", set()), ["driver-bga"], "the one the image for virtual machines has")
        self.assertEqual(CAT.wanted("lab-probe", set()), ["net-raw"], "what its kernel feature turns on")

    def test_what_is_needed_brings_its_own_needs(self):
        self.assertEqual(CAT.wanted("terminal", set()), ["compositor", "driver-bga"])
        self.assertEqual(CAT.wanted("browser", {"compositor", "driver-bga"}), ["net-core", "driver-virtio-net"])
        self.assertEqual(CAT.wanted("browser", {"compositor", "driver-bga", "net-dns", "driver-virtio-net"}), [])

    def test_what_needs_a_component_is_named(self):
        self.assertEqual(CAT.needed_by("compositor", {"driver-bga", "compositor", "terminal"}), ["terminal"])
        self.assertEqual(CAT.needed_by("driver-xhci", {"driver-xhci", "driver-usb-hid"}), ["driver-usb-hid"])
        self.assertEqual(CAT.needed_by("driver-xhci", {"driver-xhci", "driver-ehci", "driver-usb-hid"}), [])
        self.assertEqual(CAT.needed_by("clock", {"clock", "driver-usb-hid"}), [], "it lacked its need before")

    def test_what_is_unmet_is_named(self):
        self.assertEqual(CAT.unmet({"terminal", "driver-usb-hid"}),
                         [("driver-usb-hid", ["a USB port driver"]), ("terminal", ["compositor"])])
        self.assertEqual(CAT.unmet({"terminal", "compositor", "driver-bga"}), [])

    def test_one_that_never_starts_needs_nothing_and_gives_nothing(self):
        self.assertEqual(CAT.unmet({"net-dns"}), [("net-dns", ["a network card driver"])])
        self.assertEqual(CAT.lacks("net-dns", {"net-dns", "net-core"}), [])
        self.assertEqual((CAT.idle("net-dns", {"net-core"}), CAT.idle("net-dns", set())), ("net-core", None))
        self.assertTrue(CAT.gives(("net.dns",), {"net-dns"}))
        self.assertTrue(CAT.gives(("net.dns", "net.udp"), {"net-core", "net-dns"}))

    def test_what_a_feature_brings_although_it_is_off_is_named(self):
        self.assertEqual(CAT.brought({"lab-probe"}), {"net-raw": "lab-probe"})
        self.assertEqual(CAT.brought({"lab-probe", "net-raw"}), {})

    def test_a_marker_goes_with_its_components(self):
        cat = CAT.__class__(CAT.metas, dict(CAT.table, **{"microkernel-start": ["nonos-capsule-clock"],
                            "microkernel-more": ["nonos-capsule-vfs", "nonos-lab"]}), markers=("microkernel-start", "microkernel-more"))
        self.assertEqual(cat.markers, {"clock": ["microkernel-start"]})
        self.assertIn("microkernel-start", features(Choice(frozenset({"clock"})), cat))
        self.assertNotIn("microkernel-start", features(Choice(frozenset({"vfs"})), cat))
        c = Choice(cat.mandatory | {"clock"})
        self.assertEqual(F.choice_of(F.values(F.render(c, cat)), cat), (c, [], []))


class Jobs(unittest.TestCase):
    def said(self, *on):
        return [(b.slug, b.whole, b.fix) for b in components(set(on), CAT)]

    def test_what_cannot_do_its_job_is_said_with_what_mends_it(self):
        self.assertEqual(self.said("terminal", "driver-nvme"), [("terminal", True, ("compositor", "driver-bga"))])
        self.assertIn("terminal does not work: it needs compositor", components({"terminal"}, CAT)[0].text)

    def test_what_does_less_comes_after_and_says_what_is_lost(self):
        got = components({"vfs", "terminal"}, CAT)
        self.assertEqual([(b.slug, b.whole) for b in got], [("terminal", True), ("vfs", False)])
        self.assertIn("files are gone when the machine turns off", got[1].text)
        self.assertEqual(got[1].fix, ("driver-nvme",))

    def test_an_image_nobody_can_use_is_said(self):
        self.assertEqual(self.said("clock"), [("", True, ())])
        self.assertEqual(self.said("terminal", "compositor", "driver-bga"), [])

    def test_one_that_never_starts_beside_another_meets_no_need(self):
        cat = catalogue((("sleeper", "sleep", "Sleeps.", (), {"IDLE_BESIDE": "clock"}), ("dreamer", "dream", "Dreams.", (), {"NEEDS": "sleep"})))
        self.assertEqual(cat.lacks("dreamer", {"sleeper", "dreamer"}), [])
        self.assertEqual(cat.lacks("dreamer", {"sleeper", "dreamer", "clock"}), [("sleep",)])

    def test_an_image_that_cannot_turn_off_is_said(self):
        cat = catalogue((("power", "power", "Turns the machine off.", (), {}), ("acpi", "acpi", "Runs the firmware.", (), {}),
                         ("desktop-shell", "desktop_shell", "The desktop.", (), {})))
        base = {"terminal", "compositor", "driver-bga"}
        for more, fix in ((set(), [("power", "acpi")]), ({"power"}, [("acpi",)]), ({"power", "acpi"}, []), ({"desktop-shell"}, [])):
            self.assertEqual([b.fix for b in components(base | more, cat)], fix, more)

    def test_a_start_that_stops_is_said_with_the_setting_that_mends_it(self):
        good = Choice(frozenset({"terminal", "compositor", "driver-bga"}), iommu="intel", gpu="bga")
        self.assertEqual(starts(good, CAT), [])
        ask = frozenset({"nonos-dma-unconfined-posture"})
        for change, whole, values in (({"iommu": "off"}, True, (("iommu", "intel"),)),
                                      ({"iommu": "off", "options": ask}, False, (("iommu", "intel"),)),
                                      ({"iommu": "off", "options": ask | {"nonos-agentproof"}}, True, (("iommu", "intel"),)),
                                      ({"loader": "production"}, True, (("loader", "standard"),)),
                                      ({"gpu": "gop"}, True, (("gpu", "bga"),))):
            got = starts(good.but(**change), CAT)
            self.assertEqual([(b.whole, b.values) for b in got], [(whole, values)], change)
        self.assertEqual(starts(Choice(frozenset(), iommu="amd", gpu="gop"), CAT), [], "no compositor, so no desktop to miss")
        two = catalogue((("driver-virtio-gpu", "driver.virtio_gpu0", "A screen.", (), {"PROVIDES": "display"}),))
        self.assertEqual([b.fix for b in starts(good.but(gpu="virtio-gpu"), two)], [("driver-virtio-gpu",)])

    def test_mending_leaves_nothing_broken_and_takes_nothing_away(self):
        for start in (Choice(frozenset({"vfs", "browser", "driver-usb-hid"}), gpu="bga"),
                      Choice(CAT.seed("full"), loader="production", gpu="bga", iommu="off")):
            good = mended(start, CAT)
            self.assertEqual(broken(good, CAT), [])
            self.assertLessEqual(start.on, good.on)
            self.assertEqual((mended(good, CAT), good.smp, good.options), (good, start.smp, start.options))

    def test_seeds(self):
        self.assertEqual(CAT.seed("minimal"), {"vfs", "policy"})
        self.assertEqual(CAT.seed("full"), set(CAT.metas) - {"lab-probe", "net-raw", "net-dns"},
                         "no test, nothing for a lab alone and nothing that never starts")
        self.assertEqual(CAT.seed("qemu"), {"vfs", "policy", "terminal", "compositor", "driver-bga"})
        self.assertEqual(CAT.seed("microkernel-small"), CAT.seed("qemu"))
        self.assertEqual(CAT.seed("server"), CAT.seed("qemu") - {"terminal"}, "what the profile drops is left out")
        self.assertEqual((CAT.beside("server"), CAT.beside("qemu"), CAT.beside("full")), (["nonos-extra"], [], []))
        for name in ("nothing", "microkernel-none", "nonos-capsule-vfs"):
            with self.assertRaises(KeyError):
                CAT.seed(name)

    def test_no_seed_brings_the_proof_of_a_development_kernel(self):
        cat = catalogue((("proof-io", "proof_io", "Shows programs run.", (), {"KIND": "test"}),))
        cat.table["microkernel-clock"] = ["nonos-capsule-proof-io", "nonos-capsule-clock"]
        self.assertEqual(cat.seed("microkernel-clock"), {"vfs", "policy", "clock"})
        self.assertNotIn("proof-io", cat.seed("full") | cat.mandatory)

    def test_a_profile_brings_its_options_and_its_loader(self):
        self.assertEqual(CAT.seed_with("server"), (frozenset({"nonos-log-tail"}), "production"))
        self.assertEqual(CAT.seed_with("qemu"), (frozenset({"capsule-serial-debug"}), "standard-qemu"))
        self.assertEqual(CAT.seed_with("minimal"), (frozenset({"capsule-serial-debug"}), "standard-qemu"))
        full, _ = CAT.seed_with("full")
        self.assertEqual({"nonos-tool-capsules", "nonos-log-tail"} - full, set())
        self.assertFalse([o for o in full if BY_FEATURE[o].weaker])
        c = of_seed(CAT, "server")
        self.assertEqual((c.on, c.options, c.loader), (CAT.seed("server"), *CAT.seed_with("server")))
        self.assertIn("nonos-log-tail", features(c, CAT))
        self.assertNotIn("capsule-serial-debug", features(c, CAT))
        self.assertIn("BOOTLOADER_POLICY := production\n", F.render(c, CAT))
        self.assertEqual(F.choice_of(F.values(F.render(c, CAT)), CAT), (c, [], []))
        self.assertEqual(F.choice_of(F.values("NONOS_PROFILE := server\n"), CAT)[0], c.but(iommu="off"))

    def test_a_part_of_the_boot_with_no_driver_is_said_where_another_of_its_kind_is_there(self):
        cat = catalogue((("driver-virtio-blk", "driver.virtio_blk0", "The disk of a virtual machine.", (), {"PROVIDES": "disk"}),
                         ("driver-e1000", "driver.e1000_0", "An Intel card.", (), {"PROVIDES": "nic"})))
        on = frozenset({"driver-nvme", "driver-e1000"})
        for change, fixes in (({}, [("driver-virtio-blk",), ("driver-virtio-net",)]), ({"data": "nvme", "net": "off"}, []),
                              ({"on": frozenset()}, []), ({"on": frozenset({"driver-virtio-blk"}), "blank": "16"}, [("driver-nvme",)])):
            got = parts(Choice(on).but(**change), cat)
            self.assertEqual([b.fix for b in got], fixes, change)
            self.assertFalse(any(b.whole for b in got))

    def test_a_capsule_of_the_store_is_no_component(self):
        self.assertNotIn("font-pack", CAT.metas)
        self.assertEqual(CAT.store_only, {"font-pack"})


class Values(unittest.TestCase):
    def test_each_value_out_of_range_is_named_and_the_edges_are_taken(self):
        for field, good, bad in (("smp", ("", "1", "256"), ("0", "257", "-1", "eight", "\u0663")),
                                 ("iommu", ("off", "intel", "amd"), ("arm", "")), ("rollback", ("1", str(2 ** 32 - 1)), ("0", "", "x", "-1", str(2 ** 32))),
                                 ("gpu", ("virtio-gpu", "gop", "bga"), ("vga",)), ("loader", ("standard", "production"), ("dev-qemu", "")),
                                 ("mem", ("", "8G", "4096M"), ("8", "G", "08G", "8GG", "8T")), ("tpm", ("crb", "tis", "none"), ("", "2")),
                                 ("net", ("nat", "isolated", "off"), ("", "on")), ("capture", ("on", "off"), ("", "1")),
                                 ("data", ("virtio", "nvme", "ahci"), ("", "usb")), ("blank", ("", "3", "2048"), ("2", "2049", "16G")),
                                 ("screen", ("", "1280x800"), ("1280", "1x2", "1280x800x2")),
                                 ("packages", ("", "/a/b-1.img"), ("a b", "a;b", "$(x)", "a\nb")), ("models", ("", "m.img"), ("'",)),
                                 ("options", (frozenset(), frozenset({"nonos-log-tail"})), (frozenset({"log"}),)), ("attest", (0, 1, "1"), ("2", "on")),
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
        for word in ("browser does not work: it needs compositor and net-core", "by hand: nonos-x", "make dev-image alone", "every image is attested"):
            self.assertIn(word, said)
        self.assertEqual(notes(Choice(CAT.seed("full"), iommu="intel", gpu="bga"), CAT), [])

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

    def test_the_machine_of_a_boot_reads_back(self):
        c = BASE.but(mem="4G", tpm="tis", net="isolated", capture="on", data="ahci", blank="16", screen="1280x800",
                     packages="a/b.img", models="m.img")
        self.assertEqual(self.back(c), (c, [], []))
        self.assertIn("\nNONOS_BOOT_DATA := ahci\nNONOS_BOOT_BLANK := 16\n", F.render(c, CAT))

    def test_no_goal_starts_with_a_loader_that_nothing_signs(self):
        self.assertEqual(CAT.seed_with("server")[1], "production")
        for alone in (False, True):
            got = goals.choice_of(goals.Goal("x", "", ("server",), alone=alone), CAT)
            self.assertEqual(got.loader, "standard", alone)

    def test_two_options_that_undo_each_other_are_said(self):
        both = BASE.but(options=frozenset({"nonos-agentproof", "nonos-dma-unconfined-posture"}))
        said = "Start without an IOMMU does nothing beside Never start without an IOMMU: turn one of them off to say which you mean"
        self.assertIn(said, notes(both, CAT))
        self.assertEqual(faults(both, CAT), [], "the gauntlet profile carries both")
        for one in ("nonos-agentproof", "nonos-dma-unconfined-posture"):
            self.assertNotIn(said, notes(BASE.but(options=frozenset({one})), CAT), one)

    def test_a_feature_by_hand_is_a_name_or_refused(self):
        for bad in ("bad;name", "$(x)", "a b", "-x", "", "a=b", "a/b"):
            c = BASE.but(extra=(bad,))
            self.assertTrue(any("no kernel feature can have this name" in f for f in faults(c, CAT)), bad)
        self.assertEqual(faults(BASE.but(extra=("nonos-x", "a_b.c+1")), CAT), [])
        text = F.render(BASE, CAT).replace("NONOS_CUSTOM_FEATURES := ", "NONOS_CUSTOM_FEATURES := bad;name,")
        got, bad, _ = F.choice_of(F.values(text), CAT)
        self.assertEqual((got.extra, len(bad)), ((), 1), bad)

    def test_a_name_is_kept_and_a_wrong_one_refused(self):
        c = BASE.but(name="My laptop-2.1")
        self.assertEqual(self.back(c), (c, [], []))
        for bad in ("$(shell x)", "a#b", " lead", "trail ", "a" * 33, "x/y", "a\nb"):
            self.assertTrue(any("the name must be" in f for f in faults(BASE.but(name=bad), CAT)), bad)
        self.assertEqual([w for f, w in zip(flags.words(c, CAT), flags.words(c, CAT)[1:]) if f == "--name"], [c.name])
        self.assertFalse([f for f in faults(BASE.but(name="a" * 32), CAT) if "name" in f])

    def test_the_same_choice_gives_the_same_bytes_in_any_order(self):
        texts = {F.render(Choice(frozenset(p) | BASE.on), CAT) for p in itertools.permutations(("clock", "browser", "net-dns"))}
        self.assertEqual(len(texts), 1)
        self.assertTrue(texts.pop().endswith("NONOS_DEV_FEATURES :=\nBOOTLOADER_POLICY := standard-qemu\nNONOS_NAME :=\n"))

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
        self.assertEqual((c, bad), (Choice(BASE.on | {"clock"}, iommu="off"), []), "make reads no IOMMU there either")
        c, bad, _ = F.choice_of(F.values("NONOS_PROFILE := microkernel-small\n"), CAT)
        self.assertEqual((c, bad), (Choice(CAT.seed("qemu"), iommu="off"), []))
        c, bad, _ = F.choice_of(F.values("NONOS_CUSTOM_FEATURES := microkernel-core,nonos-capsule-clock\n"), CAT)
        self.assertEqual((c, bad), (Choice(BASE.on | {"clock"}, options=frozenset(), iommu="off"), []))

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
        self.assertEqual(c, Choice(BASE.on | {"clock"}, gpu="bga", iommu="off"))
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

    def test_a_disk_that_fills_up_half_way_leaves_the_old_file(self):
        """A real write that stops after 40 bytes, by the limit the system sets on a file."""
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, ".nonos-config")
            F.write(path, "NONOS_NAME := old\n")
            script = ("import resource, signal, sys\nfrom nonos_config import file\nsignal.signal(signal.SIGXFSZ, signal.SIG_IGN)\n"
                      "resource.setrlimit(resource.RLIMIT_FSIZE, (40, 40))\n"
                      "try:\n    file.write(sys.argv[1], 'x' * 5000)\nexcept file.ConfigError as e:\n    print(e)\n")
            tools = os.path.dirname(os.path.dirname(os.path.abspath(F.__file__)))
            out = subprocess.run([sys.executable, "-B", "-c", script, path], cwd=tools, capture_output=True, text=True, check=True).stdout
            self.assertIn("cannot write", out)
            self.assertEqual(os.listdir(d), [".nonos-config"])
            self.assertEqual(F.read_text(path), "NONOS_NAME := old\n")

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


class Tree(unittest.TestCase):
    def test_a_capsule_no_image_takes_is_not_offered(self):
        with tempfile.TemporaryDirectory() as d:
            for name, last in (("a", ""), ("b", "CAPSULE_NOT_IN_IMAGE     := 1\n"),
                               ("c", "CAPSULE_ARCH             := aarch64\n")):
                os.makedirs(os.path.join(d, "userland", name))
                with open(os.path.join(d, "userland", name, "Capsule.mk"), "w", encoding="utf-8") as f:
                    f.write(f"CAPSULE_SLUG             := {name}\ninclude nonos-mk/capsule.mk\n{last}")
            self.assertEqual(list(capsules.read_capsules(d)), ["a"])


class Difference(unittest.TestCase):
    def test_every_kind_of_change_is_said(self):
        now = BASE.but(on=(BASE.on | {"clock"}) - {"policy"}, attest=0, smp="4", dev=frozenset({"unconfined-dma"}), extra=("nonos-x",))
        self.assertEqual([c.text() for c in changes(BASE, now)],
                         ["+ clock", "- policy", "+ unconfined-dma", "+ nonos-x", "~ CPUs of a boot: default -> 4",
                          "~ NONOS_ATTEST: 1 -> 0 (no build reads it)"])
        self.assertEqual(changes(now, now), [])
        self.assertEqual(changes(BASE.but(attest="1"), BASE), [])


class Flags(unittest.TestCase):
    def test_the_command_of_a_choice_makes_that_choice(self):
        for c in (BASE, Choice(CAT.seed("qemu"), smp="4"), Choice(CAT.seed("full") - {"clock"}), of_seed(CAT, "server"), of_seed(CAT, "full"),
                  Choice(CAT.mandatory, options=frozenset(), loader="production"),
                  Choice(CAT.mandatory | {"clock"}, rollback="9", iommu="amd", gpu="gop", dev=frozenset({"unconfined-dma"}))):
            with mock.patch.object(cli, "read", lambda root: CAT):
                self.assertEqual(cli.Run("/", flags.words(c, CAT)).choice(), c)

    def test_it_is_the_shortest(self):
        self.assertEqual(flags.words(Choice(CAT.seed("qemu"), smp="4"), CAT), ["--seed", "qemu", "--boot-smp", "4"])


if __name__ == "__main__":
    unittest.main()

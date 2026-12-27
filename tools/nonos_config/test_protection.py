# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What the menu says protects an image follows the choice, and each goal is a
choice that works, on the components of this tree."""

import unittest
from pathlib import Path

from nonos_config import catalogue, full
from nonos_config.capabilities import brief
from nonos_config.choice import of_seed
from nonos_config.goals import GOALS, choice_of, has, left_out
from nonos_config.jobs import broken
from nonos_config.protection import ORDER, holders, opt_ins, protections, users

ROOT = str(Path(__file__).resolve().parents[2])
CAT = catalogue.read(ROOT)
STANDARD = of_seed(CAT, "standard")


def rows(choice):
    return {p.name: p for p in protections(choice, CAT)}


class Rows(unittest.TestCase):
    def test_each_state_is_read_from_the_choice(self):
        c = STANDARD.but(options=frozenset())
        off = rows(c)
        for name, state, options in (("iommu", "Can be opened", {"nonos-dma-unconfined-posture"}),
                                     ("agentproof", "On", {"nonos-agentproof"}), ("group", "Both used", {"nonos-shared-group-posture"}),
                                     ("serial", "Apps write", {"capsule-serial-debug"}), ("log", "Kept", {"nonos-log-tail"})):
            self.assertEqual(rows(c.but(options=frozenset(options)))[name].state, state)
            self.assertNotEqual(off[name].state, state, name)
        both = rows(c.but(options=frozenset({"nonos-agentproof", "nonos-dma-unconfined-posture"})))
        self.assertEqual(both["iommu"].state, "Protected", "the stricter of the two decides")
        self.assertIn("version 7", rows(c.but(rollback="7"))["rollback"].about)
        self.assertEqual(rows(c.but(loader="production"))["loader"].state, "Production")

    def test_the_network_row_counts_who_may_use_it(self):
        cards = CAT.meets(("nic",))
        self.assertEqual(rows(STANDARD.but(on=STANDARD.on - set(cards)))["network"].state, "None", "no network card is driven")
        self.assertEqual(rows(STANDARD)["network"].state, f"{len(users(STANDARD, CAT))} apps")

    def test_a_state_weaker_than_standard_is_named_and_no_other(self):
        self.assertEqual([p.name for p in protections(STANDARD, CAT) if p.weaker], ["signature"])
        for name, option in (("serial", "capsule-serial-debug"), ("group", "nonos-shared-group-posture")):
            if option not in STANDARD.options:
                got = protections(STANDARD.but(options=STANDARD.options | {option}), CAT)
                self.assertEqual([p.name for p in got if p.weaker], ["signature", name])
        better = protections(STANDARD.but(options=frozenset({"nonos-agentproof"})), CAT)
        self.assertEqual([p.name for p in better if p.weaker], ["signature"])

    def test_every_ordered_state_is_one_a_row_can_have(self):
        everything = frozenset({"nonos-dma-unconfined-posture", "nonos-shared-group-posture", "capsule-serial-debug", "nonos-log-tail"})
        weak = rows(STANDARD.but(options=everything, on=STANDARD.on | set(CAT.meets(("remote-login",)))))
        strong = rows(STANDARD.but(options=frozenset(), on=STANDARD.on - set(CAT.meets(("remote-login",)))))
        for name, (first, last) in ORDER.items():
            self.assertEqual((strong[name].state, weak[name].state), (first, last))

    def test_the_development_switches_are_never_of_an_own_image(self):
        self.assertEqual([p.state for p in opt_ins(STANDARD)], ["Off", "Off"])
        on = opt_ins(STANDARD.but(dev=frozenset({"unconfined-dma"})))
        self.assertEqual([(p.state, p.weaker) for p in on], [("On", True), ("Off", False)])

    def test_who_holds_a_right_that_can_do_harm(self):
        c = STANDARD.but(on=frozenset({"browser", "driver-nvme", "calculator"}))
        who = {s for _, slugs in holders(c, CAT) for s in slugs}
        self.assertEqual(who, {"browser", "driver-nvme"})


class Rights(unittest.TestCase):
    def test_what_a_program_may_and_cannot_do(self):
        table = CAT.caps
        may, cannot = brief(table["NETWORK"] | table["KEYRING"], table, table["STORE_WRITE"])
        self.assertEqual(may, [("Use your keys", True), ("Use the network", False)])
        self.assertIn("Read every key press", cannot)
        self.assertNotIn("Use the network", cannot)
        self.assertNotIn("Write to disks itself", cannot, "a build may give it that right")
        self.assertEqual(brief(table["ADMIN"], table)[1], [], "the kernel refuses an administrator nothing")


class Goals(unittest.TestCase):
    def test_a_goal_works_and_is_silent_on_the_serial_port(self):
        for g in GOALS:
            c = choice_of(g, CAT)
            self.assertNotIn("capsule-serial-debug", c.options, g.name)
            self.assertEqual([b.text for b in broken(c.but(loader="standard"), CAT) if b.whole], [], g.name)

    def test_a_goal_has_and_lacks_what_it_says(self):
        made = {g.name: choice_of(g, CAT) for g in GOALS}
        said = {name: " ".join(has(c, CAT)) for name, c in made.items()}
        self.assertEqual(bool(CAT.gives(("nic",), made["Air-gapped"].on)), False, "no network card is driven")
        self.assertIn("No Wi-Fi", said["Air-gapped"])
        self.assertIn("With", said["Server"])
        self.assertIn("remote login", said["Server"].split(".")[0])
        self.assertIn("remote login", said["Desktop"].split("No ")[1])

    def test_every_goal_starts_on_a_real_machine(self):
        # standard-qemu is the standard policy by another name; kernel_proofs
        # (confine_posture/consent_glue_tests.rs) holds the loader to that.
        made = {g.name: choice_of(g, CAT) for g in GOALS}
        self.assertEqual(CAT.seed_with("full")[1], "standard-qemu")
        self.assertEqual({name: c.loader for name, c in made.items()}, {name: "standard" for name in made})

    def test_a_goal_says_what_it_does_not_ask_for(self):
        laptop = next(g for g in GOALS if g.name == "Private laptop")
        self.assertEqual(CAT.seed_with(laptop.seeds[0])[1], "production")
        self.assertEqual(choice_of(laptop, CAT).loader, "standard")
        self.assertIn("without Secure Boot or a TPM", " ".join(laptop.said))
        made = {g.name: choice_of(g, CAT) for g in GOALS}
        said = {name: " ".join(has(c, CAT)) for name, c in made.items()}
        for name, c in made.items():
            self.assertEqual("nonos-dma-unconfined-posture" in c.options, "no IOMMU" in said[name], name)
        self.assertIn("no IOMMU", said["Desktop"])
        self.assertNotIn("no IOMMU", said["Private laptop"])

    def test_everything_names_what_it_leaves_out(self):
        tests, parts = left_out(CAT)
        self.assertTrue(all(CAT.metas[s].group == "test" for s in tests))
        self.assertEqual(set(tests) | {s for s, _ in parts} | full.components(CAT), set(CAT.metas))
        self.assertEqual([s for s, why in parts if not why], [], "each part left out says why")

    def test_a_tree_without_the_profile_of_a_goal_has_no_such_goal(self):
        cat = catalogue.read(ROOT)
        cat.profiles = []
        cat.table = {}
        self.assertIsNone(choice_of(next(g for g in GOALS if g.name == "Air-gapped"), cat))


if __name__ == "__main__":
    unittest.main()

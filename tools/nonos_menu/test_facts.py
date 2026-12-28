# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What the pages say, read as data: every target of make help has a place,
every field of a start has its values, a warning follows the choice, and what
is lost comes with what puts it right."""

import tempfile
import unittest
from pathlib import Path

import nonos_need as need
from nonos_dev_image import medium
import nonos_own_keys as own_keys
from nonos_config import boots
from nonos_config.goals import GOALS
from nonos_make_help import entries
from nonos_menu import sample as s
from nonos_menu.machine import AS
from nonos_menu.facts import ai, build, index, parts, personal, problem, protect, start, tryit


def rows(page):
    return {r.key: r for r in page.rows}


def without(a, *slugs):
    a.choice = a.choice.but(on=a.choice.on - set(slugs))
    return a


class Targets(unittest.TestCase):
    def test_every_target_of_make_help_is_in_the_menu_or_says_why_not(self):
        there = {name for _, name, _ in entries(str(s.ROOT))[0]}
        self.assertEqual(there, set(build.TARGETS) | set(build.ELSEWHERE))
        self.assertFalse(set(build.TARGETS) & set(build.ELSEWHERE))
        a = s.app("Desktop")
        shown = {r.act[1] for _, r in index.everything(a) if r.act[:1] == ("run",)}
        self.assertEqual(shown, set(build.TARGETS))
        for name in shown - {"seal", "clean", "doctor", "profiles", "shell"}:
            self.assertIn(AS.get(name, name), need.TARGETS, "the doctor answers for it")

    def test_a_target_says_what_stands_in_its_way(self):
        for state, value, tone in (("yes", "", "plain"), ("no", "Not here", "off"), ("first", "Not yet", "off")):
            m = s.ready(targets={"check": dict(state=state, lacks=["no nix"], first=[], notes=[])})
            r = build.started(s.app("Desktop", m), "check")
            self.assertEqual((r.value, r.tone), (value, tone))
            self.assertIn("No nix.", r.more)
        a = s.app("Desktop")
        a.results = {"check": 0, "gate": 2}
        self.assertEqual([build.started(a, t).value for t in ("check", "gate")], ["Done", "Ended with 2"])

    def test_no_release_is_started_here(self):
        self.assertEqual(build.started(s.app("Desktop"), "seal").value, "Not here")


class TryIt(unittest.TestCase):
    def test_every_field_of_a_start_has_a_row_and_values_it_takes(self):
        self.assertEqual(set(tryit.FIELDS), {f.name for f in boots.FIELDS})
        a = s.app("Desktop")
        self.assertLessEqual(set(tryit.FIELDS), set(rows(index.page(a, "try"))))
        for f in boots.FIELDS:
            for value in tryit.FIELDS[f.name][1]:
                self.assertTrue(f.takes(value), (f.name, value))
            if f.values:
                self.assertEqual(set(f.values), set(tryit.FIELDS[f.name][1]), f.name)
            else:
                self.assertIn(f.name, tryit.FREE)

    def test_the_chosen_value_is_marked_and_a_typed_one_is_there(self):
        a = s.app("Desktop")
        a.choice = a.choice.but(smp="7")
        self.assertEqual([r.name for r in index.page(a, "pick:smp").rows if r.value == "Chosen"], ["7"])
        self.assertEqual(rows(index.page(a, "try"))["smp"].value, "7")

    def test_a_start_that_cannot_be_is_said_before_it(self):
        a = s.app("Desktop")
        self.assertEqual(rows(tryit.rows(a))["boot-image"].name, "Start the image")
        a.choice = a.choice.but(loader="production")
        self.assertEqual(rows(tryit.rows(a))["boot-image"].value, "Would not start")
        self.assertIn(("fix", (), (("loader", "standard-qemu"),))[0], problem.of_start(a)[0].fixes[0][1])


class Problems(unittest.TestCase):
    def test_a_goal_has_none(self):
        for g in GOALS:
            a = s.app(g.name)
            self.assertEqual([(p.lead, p.why) for p in problem.problems(a)], [], g.name)
            self.assertIn(build.verdict(a).value, ("Works", "Works, with less"), g.name)

    def test_what_is_lost_comes_first_with_its_fix(self):
        a = s.app("Desktop")
        a.turn("compositor")
        p = problem.problems(a)[0]
        self.assertEqual((p.title, p.lead), ("It will not work yet", "It builds, but no window would open."))
        self.assertIn("You turned off Windows on screen.", p.why)
        self.assertEqual([w for w, _ in p.fixes][0], "Turn it back on")
        self.assertEqual(p.fixes[-1], ("Build it anyway", ("anyway",)))
        self.assertEqual(build.verdict(a).tone, "weak")

    def test_the_words_of_the_kernel_are_shown(self):
        a = s.app("Desktop", refuse=lambda *_: ["nonos-x: not beside nonos-y"])
        self.assertEqual(problem.found(a)[0].names, ["nonos-x: not beside nonos-y"])
        self.assertEqual(build.verdict(a).value, "Cannot be built")
        self.assertEqual(build.verdict(s.app("Desktop", refuse=lambda *_: None)).value, "Checking")

    def test_an_image_nobody_can_use_is_a_problem(self):
        a = s.app("Desktop")
        a.choice = a.choice.but(on=s.CAT.mandatory)
        self.assertIn("It builds, but nobody could use it.", [p.lead for p in problem.problems(a)])


class Security(unittest.TestCase):
    def test_what_is_weaker_than_a_release_is_counted(self):
        a = s.app("Private laptop")
        self.assertEqual(protect.rows(a).status, "1 weaker than a release", "its key")
        a.choice = a.choice.but(options=a.choice.options | {"capsule-serial-debug"})
        self.assertEqual(rows(protect.development(a))["capsule-serial-debug"].tone, "weak")

    def test_the_key_page_says_where_and_never_what(self):
        with tempfile.TemporaryDirectory() as d:
            a = s.app("Desktop", root=Path(d))
            self.assertEqual([r.value for r in protect.key(a).rows], ["Not made yet", ""])
            for name in (own_keys.RAW[0], own_keys.KERNEL + ".seed"):
                path = Path(d, own_keys.FOLDER, name)
                path.parent.mkdir(exist_ok=True)
                path.write_text("secret")
            page = protect.key(a)
            self.assertEqual([r.key for r in page.rows], ["where", "backup"])
            self.assertIn(own_keys.FOLDER, page.rows[0].about)
            self.assertNotIn("secret", str(page))

    def test_each_right_names_who_has_it(self):
        a = s.app("Desktop")
        some = rows(protect.rights(a))
        self.assertIn("Browser", some["use the network"].more)
        self.assertNotIn("Calculator", some["use the network"].more)


class Pages(unittest.TestCase):
    def test_every_component_is_on_one_page_that_can_be_reached(self):
        a = s.app("Everything")
        turned = [r.slug for _, r in index.everything(a) if r.slug]
        self.assertEqual(set(turned), set(s.CAT.metas))

    def test_programs_are_a_page_of_the_rail_each_on_or_off_with_its_size(self):
        a = s.app("Everything")
        self.assertIn(("programs", "Programs"), index.RAIL)
        page = index.page(a, "programs")
        self.assertEqual(page.title, "Programs and languages")
        rows = {r.slug: r for r in page.rows if r.slug}
        self.assertEqual(set(s.CAT.programs()) - set(rows), set())
        for slug in s.CAT.programs():
            with self.subTest(slug):
                self.assertEqual(rows[slug].act, ("turn", slug))
                self.assertIn(parts.size_of(a, slug), rows[slug].more)
                said = [t for t, _ in index.page(a, f"part:{slug}").text]
                self.assertIn("Its size", said)
        self.assertNotIn("tools", {r.key for r in index.page(a, "system").rows}, "no row of every tool at once")

    def test_the_languages_of_the_stick_are_on_the_page_with_their_words_version_and_size(self):
        a = s.app("Everything")
        rows = {r.key: r for r in index.page(a, "programs").rows}
        for p, what, words, version, size in medium.languages(s.CAT.root):
            with self.subTest(p):
                row = rows[f"language:{p}"]
                self.assertEqual((row.name, row.value), (what, f"{size / 1e6:.0f} MB"))
                self.assertIn(words, row.about)
                self.assertIn(version, row.about)
                self.assertIn("installs from it the first time", row.more)
        self.assertEqual(len([k for k in rows if k.startswith("language:")]), 6)

    def test_the_words_said_for_each_language_are_the_words_of_the_terminal(self):
        import re
        src = (Path(s.CAT.root) / "userland/capsule_terminal/src/command/builtin/language.rs").read_text()
        terminal = {}
        for word, listing in re.findall(r'\(b"([a-z0-9]+)", b"linux\.nonos-image-([a-z0-9]+)"', src):
            terminal.setdefault(listing, []).append(word)
        said = {p: words.split(", ") for p, (_, words) in medium.SAID.items()}
        self.assertEqual(said, terminal)
        table = (Path(s.CAT.root) / "docs/market/app-images-toolchains.md").read_text()
        for p, words in said.items():
            row = next(l for l in table.splitlines() if l.startswith(f"| `linux.nonos-image-{p}` |"))
            self.assertTrue(row.endswith(" " + ", ".join(f"`{w}`" for w in words) + " |"), row)

    def test_every_component_has_a_name_and_a_sentence_that_fit(self):
        names = {}
        for slug, m in s.CAT.metas.items():
            self.assertTrue(m.label and len(m.label) <= 34, (slug, m.label))
            self.assertLessEqual(len(m.about), 60, (slug, m.about))
            names.setdefault(m.label.lower(), []).append(slug)
        self.assertEqual({n: some for n, some in names.items() if len(some) > 1}, {}, "two parts of one name")

    def test_the_search_finds_names_ids_settings_and_targets(self):
        a = s.app("Desktop")
        for word, key in (("tor", None), ("app_store", None), ("app-store", None), ("memory", "mem"), ("usb stick", "usb"), ("rollback", "rollback")):
            found = index.find(a, word)
            self.assertTrue(found, word)
            if key:
                self.assertIn(key, [r.key for _, r in found], word)
        self.assertEqual([r.key for _, r in index.find(a, "app_store")][:1], [r.key for _, r in index.find(a, "app-store")][:1])
        self.assertEqual(index.find(a, "no such thing"), [])

    def test_details_give_the_words_of_the_source(self):
        text = " ".join(t for t, _ in parts.details(s.app("Desktop"), "browser").text)
        for word in ("Use the network", "browser", "Needed by"):
            self.assertIn(word, text)

    def test_the_models_are_those_the_tree_pins(self):
        page = ai.models(s.app("Desktop"))
        self.assertEqual(len(page.rows), len(ai.table()))
        self.assertEqual(ai.named("qwen3-30b-a3b"), "Qwen3 30B")
        self.assertTrue(all("sha256" in line for r in page.rows for line in r.act[2:]))
        self.assertGreater(ai.memory(8 * ai.GB), 9)

    def test_what_an_image_cannot_carry_is_said_and_no_switch(self):
        for r in personal.rows(s.app("Desktop")).rows:
            if r.key in dict(personal.ASKED):
                self.assertEqual((r.act, r.value), ((), "At first start"))

    def test_the_first_page_counts_what_everything_leaves_out(self):
        a = s.app()
        lines = {key: lines for key, _, lines in start.answers(a)}
        n = len(a.goal(GOALS[-1]).on)
        self.assertTrue(lines["Everything"][0].startswith(f"{n} parts. It leaves out {len(s.CAT.group('test'))} tests"), lines)
        self.assertNotIn("last", lines)
        self.assertIn("Unlike hardened, it starts without Secure Boot or a TPM.", lines["Private laptop"])
        self.assertTrue(any("no IOMMU" in line for line in lines["Desktop"]), lines["Desktop"])
        self.assertEqual(start.ready(s.app(machine=s.bare())), ("This computer cannot build it yet", True))


if __name__ == "__main__":
    unittest.main()

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The programs of the Terminal and Python, each a component a person turns
on or off, and an image that follows the choice: the features make builds,
the entry of the registry each of them turns on, and the capsules the image
then embeds, as tools/nix/image.nix and the preflight choose them."""

import json
import re
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

from nonos_config import capsules, catalogue, file, show
from nonos_config.choice import Choice, features
from nonos_preflight.checks import shipped

ROOT = Path(__file__).resolve().parents[2]
CAT = catalogue.read(ROOT)
LISTED = capsules.registry_tools(ROOT)
ENTRIES = json.loads((ROOT / "tools/nix/capsules.json").read_text())


def embedded(choice):
    """The slugs of the registry an image of `choice` embeds."""
    on = CAT.closure(features(choice, CAT))
    return {e["slug"] for e in shipped(ENTRIES, on) if e["slug"] in LISTED}


class Programs(unittest.TestCase):
    def test_each_program_of_the_registry_is_a_component_of_its_group(self):
        tests = {s for s in LISTED if capsules.declared(ROOT)[CAT_DIR[s]].get("CAPSULE_KIND") == "test"}
        self.assertEqual(set(CAT.programs()), set(LISTED) - tests)
        self.assertIn("cpython", CAT.programs())
        for s in CAT.programs():
            with self.subTest(s):
                self.assertEqual(CAT.metas[s].group, "runtime")
                self.assertEqual(CAT.metas[s].feature, f"nonos-capsule-{s}")
                self.assertTrue(CAT.metas[s].about)

    def test_every_program_is_in_the_seed_of_every_component_and_in_standard(self):
        self.assertEqual(set(CAT.programs()) - CAT.seed("full"), set())
        self.assertEqual(set(CAT.programs()) - CAT.seed("standard"), set(), "standard carried them all before")

    def test_the_registry_builds_each_program_under_its_own_feature(self):
        text = (ROOT / "src/userspace/tool_capsules/apps.rs").read_text()
        block = text[text.index("// nonos-app:begin"):text.index("// nonos-app:end")]
        pairs = re.findall(r'#\[cfg\(feature = "([^"]+)"\)\]\s*tool_capsule!\(\s*"tool\.([^"]+)"', block)
        self.assertEqual(pairs, [(f"nonos-capsule-{s}", s) for s in LISTED])
        self.assertEqual(block.count("tool_capsule!("), len(LISTED), "no entry without its feature")

    def test_nonos_app_regen_writes_the_feature_of_a_tool_it_lists(self):
        files = ("tools/nonos-app", "userland/apps.list", "Cargo.toml", "src/userspace/tool_capsules/apps.rs",
                 "userland/capsule_desktop_shell/src/state/tool_apps.rs")
        with tempfile.TemporaryDirectory() as d:
            for rel in files:
                (Path(d) / rel).parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(ROOT / rel, Path(d) / rel)
            with open(Path(d) / "userland/apps.list", "a", encoding="utf-8") as f:
                f.write("newtool newtool 4990 4991\n")
            r = subprocess.run(["bash", str(Path(d) / "tools/nonos-app"), "regen"], capture_output=True, text=True,
                               timeout=60)
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            cargo = (Path(d) / "Cargo.toml").read_text()
            self.assertRegex(cargo, r'\nnonos-capsule-newtool +\= \["nonos-tool-registry"\]\n')
            group = re.search(r"\nnonos-tool-capsules +\= \[(.*)\]\n", cargo).group(1)
            self.assertEqual(group.split(", ")[-1], '"nonos-capsule-newtool"')
            self.assertEqual(len(group.split(", ")), len(LISTED) + 1)
            self.assertIn('#[cfg(feature = "nonos-capsule-newtool")]', (Path(d) / files[3]).read_text())
            self.assertIn('service: b"tool.newtool"', (Path(d) / files[4]).read_text())
            back = "\n".join(l for l in cargo.split("\n") if not l.startswith("nonos-capsule-newtool "))
            self.assertEqual(back.replace(', "nonos-capsule-newtool"', ""), (ROOT / "Cargo.toml").read_text(),
                             "no other line moved")
            # Taken out of the list again, its feature goes with it.
            listed = (Path(d) / "userland/apps.list").read_text().replace("newtool newtool 4990 4991\n", "")
            (Path(d) / "userland/apps.list").write_text(listed)
            subprocess.run(["bash", str(Path(d) / "tools/nonos-app"), "regen"], check=True, capture_output=True, timeout=60)
            self.assertEqual((Path(d) / "Cargo.toml").read_text(), (ROOT / "Cargo.toml").read_text())

    def test_an_image_carries_the_programs_its_choice_names_and_no_other(self):
        bare = Choice(CAT.mandatory)
        self.assertEqual(embedded(bare), set())
        self.assertEqual(embedded(bare.but(on=bare.on | {"grex"})), {"grex"})
        self.assertEqual(embedded(bare.but(on=bare.on | {"grex", "cpython"})), {"grex", "cpython"})
        every = CAT.seed("standard")
        self.assertEqual(embedded(Choice(every)) - {"libc-test"}, set(CAT.programs()))
        self.assertNotIn("tokei", embedded(Choice(every - {"tokei"})))

    def test_a_file_of_the_old_option_takes_every_program(self):
        text = (f"NONOS_PROFILE := custom\nNONOS_CUSTOM_SLUGS := {' '.join(sorted(CAT.mandatory))}\n"
                f"NONOS_CUSTOM_FEATURES := microkernel-core,nonos-production,nonos-tool-capsules\n")
        with tempfile.TemporaryDirectory() as d:
            Path(d, "cfg").write_text(text)
            c, bad, stale = file.choice_of(file.values(Path(d, "cfg").read_text()), CAT)
        self.assertEqual(bad, [])
        self.assertTrue(set(CAT.programs()) <= c.on)
        self.assertNotIn("nonos-tool-capsules", c.extra)
        self.assertTrue(stale, "saving writes each program by its own feature")

    def test_the_list_says_what_each_program_does_and_how_large_it_is(self):
        lines = show.list_text(CAT).splitlines()
        heading = lines.index("Programs and languages:")
        mine = {l.split()[0]: l for l in lines[heading + 1:] if l.startswith("  ")}
        for s in CAT.programs():
            with self.subTest(s):
                self.assertIn(CAT.metas[s].about, mine[s])
                self.assertIn(capsules.size_words(capsules.built_size(CAT.root, CAT.metas[s])), mine[s])

    def test_a_size_reads_as_a_person_reads_it(self):
        self.assertEqual([capsules.size_words(n) for n in (None, 400, 320_000, 4_123_456)],
                         ["not built yet", "1 KB", "320 KB", "4.1 MB"])


CAT_DIR = {m.slug: m.dir.removeprefix("userland/") for m in CAT.metas.values()}
CAT_DIR.update({f.get("CAPSULE_SLUG"): d for d, f in capsules.declared(ROOT).items() if f.get("CAPSULE_SLUG") in LISTED})

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The catalogue of this tree: every profile the flake builds is a choice
the kernel takes, and the tool runs from any directory."""

import json
import os
import re
import subprocess
import sys
import tempfile
import unittest

from nonos_config import full
from nonos_config.catalogue import CLASSES, MANDATORY, PROOF, read
from nonos_config.choice import Choice, features
from nonos_config.goals import GOALS, choice_of
from nonos_config.jobs import components, mended
from nonos_config.options import OPTIONS
from nonos_config.verdict import refused
from nonos_own_image import ceiling, guards

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


class Tree(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cat = read(ROOT)
        cls.sites = guards.sites(ROOT)


    def test_the_profiles_page_names_what_each_profile_adds(self):
        # Every profile has its row, and the row names each feature the
        # profile adds to the sets it starts from.
        with open(os.path.join(ROOT, "docs", "build", "profiles.md"), encoding="utf-8") as f:
            rows = {m.group(1): m.group(0) for m in re.finditer(r"^\| `([a-z-]+)`, .*$", f.read(), re.M)}
        base = ("microkernel-", "nonos-server", "nonos-dev-attest")
        for name, _, _, kernel, _ in self.cat.profiles:
            self.assertIn(name, rows, "a row of its own")
            for feature in kernel:
                if not feature.startswith(base):
                    self.assertIn(f"`{feature}`", rows[name], name)
    def test_the_lists_of_the_tool_name_capsules_of_the_tree(self):
        self.assertEqual(self.cat.mandatory, frozenset(MANDATORY))

    def test_make_can_build_each_component_it_offers(self):
        # Written by the make files, one row for each Capsule.mk they include.
        with open(os.path.join(ROOT, "tools/nix/capsules.json"), encoding="utf-8") as f:
            built = {row["slug"]: row["feature"] for row in json.load(f)}
        self.assertEqual({s: m.feature for s, m in self.cat.metas.items() if built.get(s) != m.feature}, {})

    def test_the_ceiling_of_each_goal_covers_every_capsule_of_it(self):
        with tempfile.TemporaryDirectory() as d:
            for goal in GOALS:
                choice = choice_of(goal, self.cat)
                bits, count = ceiling.write(ROOT, features(choice, self.cat), os.path.join(d, "ceiling"))
                self.assertEqual(count, len(choice.on), goal.name)
                for slug in choice.on:
                    m = self.cat.metas[slug]
                    # What its Capsule.mk asks, not the table the ceiling was read from.
                    asked = int(m.caps, 16) | int(m.optional_caps or "0", 16)
                    self.assertEqual(asked & ~bits, 0, f"{goal.name}: the kernel would refuse {slug}")

    def test_the_kernel_takes_every_seed_but_the_lab_one(self):
        for name, _ in self.cat.seeds():
            c = Choice(self.cat.seed(name))
            lines = refused(ROOT, c, self.cat, self.sites)
            self.assertEqual(bool(lines), name == "lab", (name, lines))

    def test_the_airgapped_profile_starts_a_choice_with_no_network(self):
        on = self.cat.seed("airgapped")
        self.assertFalse([s for s in on if self.cat.metas[s].group == "network"])
        self.assertNotIn("driver-virtio-net", on)
        self.assertIn("terminal", on)

    def test_every_seed_does_its_job(self):
        for name, _ in self.cat.seeds():
            nothing = [b.text for b in components(self.cat.seed(name), self.cat) if b.whole and b.slug]
            self.assertEqual(nothing, [], name)
        for name in ("full", "standard", "server", "hardened"):
            self.assertEqual(components(self.cat.seed(name), self.cat), [], name)

    def test_a_desktop_is_never_offered_under_the_name_of_one_program(self):
        named = {n[len("microkernel-"):] for n in self.cat.table if n.startswith("microkernel-") and self.cat.desktop_named(n)}
        self.assertLessEqual({"about", "clock", "terminal", "browser"}, named)
        offered = [n for n, _ in self.cat.seeds()] + [n for g in GOALS for n in g.seeds]
        self.assertEqual([n for n in offered if self.cat.desktop_named(n)], [])
        for slug in named:
            one = Choice(self.cat.mandatory | {slug})
            self.assertEqual(self.cat.of_features(features(one, self.cat)), one.on, slug)
        for name in ("microkernel-desktop-gui", "microkernel-driver-nvme", "microkernel-terminal-only", "clock", "microkernel-none"):
            self.assertEqual(self.cat.desktop_named(name), "", name)

    def test_no_feature_brings_a_development_capsule_into_an_image(self):
        dev = {s for s, m in self.cat.metas.items() if m.dev_only} | {PROOF}
        self.assertIn("attack", dev)
        carried = lambda c: self.cat.of_features(features(c, self.cat)) & dev
        base = Choice(self.cat.mandatory)
        self.assertEqual(carried(base), set())
        for slug in sorted(set(self.cat.metas) - dev):
            one = base.but(on=base.on | {slug})
            self.assertEqual((carried(one), carried(mended(one, self.cat))), (set(), set()), slug)
        for o in OPTIONS:
            self.assertEqual(carried(base.but(options=frozenset({o.feature}))), set(), o.feature)
        for name in ["minimal", *(n for n in self.cat.table if n.startswith("microkernel-"))]:
            self.assertEqual(self.cat.seed(name) & dev, set(), name)
        # The full seed has the programs no release signs yet, each by its
        # name; the Everything goal those of them make full builds.
        whole = {s for s in dev if self.cat.metas[s].kind != "test"} - {"net-raw"}
        self.assertEqual(self.cat.seed("full") & dev, whole)
        for goal in GOALS:
            want = whole & set(full.APPS) if goal.name == "Everything" else set()
            self.assertEqual(carried(choice_of(goal, self.cat)), want, goal.name)

    def test_full_has_every_component_a_release_starts(self):
        out = set(self.cat.metas) - self.cat.seed("full")
        for slug in out:
            m = self.cat.metas[slug]
            self.assertTrue(m.kind == "test" or m.idle_beside or refused(
                ROOT, Choice(self.cat.mandatory | {slug}), self.cat, self.sites), slug)

    def test_the_command_runs_from_any_directory(self):
        tool = os.path.join(ROOT, "tools/nonos-config")
        with tempfile.TemporaryDirectory() as d:
            env = dict(os.environ, NONOS_CONFIG_FILE=os.path.join(d, "cfg"))

            def run(*argv):
                return subprocess.run([sys.executable, tool, *argv], cwd=d, env=env, capture_output=True, text=True,
                                      stdin=subprocess.DEVNULL, check=False)
            self.assertEqual(run("--seed", "minimal").returncode, 0)
            self.assertEqual(run("--check").returncode, 0)
            r = run("--seed", "microkernel-clock")
            self.assertEqual(r.returncode, 1)
            self.assertIn("not clock alone: --seed minimal --add clock", r.stderr)
            self.assertEqual(len(json.loads(run("--list", "--json").stdout)["components"]), len(self.cat.metas))
            r = run()
            self.assertEqual(r.returncode, 1)
            self.assertIn("no answers", r.stderr)


def text(path):
    with open(os.path.join(ROOT, path), encoding="utf-8") as f:
        return f.read()


def crates(directory):
    """The names of the crates a capsule links by path."""
    seen, todo = set(), [os.path.normpath(directory)]
    while todo:
        d = todo.pop()
        mk = os.path.join(ROOT, d, "Cargo.toml")
        if d in seen or not os.path.isfile(mk):
            continue
        seen.add(d)
        deps = re.search(r"^\[dependencies\]\n(.*?)(?=^\[|\Z)", text(os.path.join(d, "Cargo.toml")), re.M | re.S)
        todo += [os.path.normpath(os.path.join(d, p)) for p in re.findall(r'path\s*=\s*"([^"]+)"', deps.group(1) if deps else "")]
    return {os.path.basename(d) for d in seen}


class Declared(unittest.TestCase):
    """What each Capsule.mk declares, held to the code."""

    @classmethod
    def setUpClass(cls):
        cls.cat = read(ROOT)

    def needs(self, slug):
        return {n for need in self.cat.metas[slug].needs for n in need}

    def test_every_need_is_given_by_some_component(self):
        for slug, m in self.cat.metas.items():
            for name in {n for need in m.needs + m.wants for n in need}:
                self.assertTrue(self.cat.givers.get(name), f"{slug} needs {name}, which nothing gives")
            for name in set(m.provides) - set(CLASSES):
                self.assertIn(name, text("src/services/registry/system_names.txt").split(), slug)
            for other in m.idle_beside:
                self.assertIn(other, self.cat.metas, slug)

    def test_a_capsule_may_send_to_each_service_it_needs(self):
        for slug, m in self.cat.metas.items():
            for name in self.needs(slug) - set(CLASSES) - {"driver.vmbus0"}:        # the bus is reached through the kernel
                self.assertTrue(any(p == name or p.endswith(".*") and name.startswith(p[:-1]) for p in m.peers),
                                f"{slug} needs {name}, which its CAPSULE_IPC_PEERS does not name")

    def test_what_a_capsule_links_is_what_it_needs(self):
        for slug, m in self.cat.metas.items():
            links = crates(m.dir)
            if "app_skeleton" in links and m.handle.startswith("app.") and slug not in ("setup-wizard", "linux_box"):
                # require_peers waits for the three; the wizard runs before the desktop, on two of them,
                # and the box draws no window: the store is the one service it may reach
                self.assertLessEqual({"compositor", "wm", "input_router"}, self.needs(slug), slug)
            if "nonos_vmbus" in links:
                self.assertIn("driver.vmbus0", self.needs(slug), slug)
            elif "nonos_usbnet" in links and slug.startswith("driver-"):
                self.assertIn("usb-host", self.needs(slug), slug)

    def test_the_classes_are_the_tables_of_the_tree(self):
        serves = {h for m in self.cat.metas.values() for h in m.serves}
        for name, path in (("nic", "src/services/registry/nics.rs"), ("display", "src/services/registry/displays.rs"),
                           ("disk", "userland/nonos_blk_client/src/driver/names.rs")):
            table = set(re.findall(r'"(driver\.[^"]+)"', text(path))) & serves
            given = {h for s in self.cat.givers[name] for h in self.cat.metas[s].serves}
            self.assertLessEqual(table, given, name)
            if name != "disk":                              # USB sticks have a wire of their own
                self.assertLessEqual(given, table, name)
        source = 1 << 21                                    # InputSource, abi/caps.toml
        self.assertEqual({s for s, m in self.cat.metas.items() if int(m.caps, 16) & source},
                         {s for c in ("keyboard", "pointer") for s in self.cat.givers[c]})

    def test_the_split_network_stack_never_starts_beside_net_core(self):
        body = text("src/userspace/init/spawn_plan/network/spawn_legacy_stack.rs")
        self.assertIn('#[cfg(not(feature = "nonos-capsule-net-core"))]', body)
        self.assertEqual({"net-" + n for n in re.findall(r"super::spawn_(\w+)::spawn_", body)},
                         {s for s, m in self.cat.metas.items() if "net-core" in m.idle_beside})


if __name__ == "__main__":
    unittest.main()

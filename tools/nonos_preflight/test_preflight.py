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
"""Each preflight check on small tables, failing as the configuration bugs
that stopped KVM runs did: a store over its bound (the pip wheel), a stale
sealed manifest (vfs and tide), a grant outside its ceiling, an image
ceiling without the development caps of a capsule (bits 48 and 49), a lane
whose capsule is in no image (std_tests), and a release capsule built with
Direct."""

import json
import os
import shutil
import subprocess
import tempfile
import unittest

from nonos_preflight import checks, lanes, profiles, store_groups

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
MB = 1024 * 1024


def cap(slug, req, opt, ceil, feature="f", prebuilt=""):
    return {"slug": slug, "feature": feature, "prebuilt": prebuilt, "required_caps": hex(req),
            "optional_caps": hex(opt), "caps_ceiling": hex(ceil), "manifest": f"{slug}.bin"}


class Checks(unittest.TestCase):
    def test_the_store_over_its_bound_or_count_fails(self):
        store_json = {"demo": [{"path": "/a", "file": "a"}, {"path": "/w", "file": "w"}],
                      "wallpapers": [{"path": "/Wallpapers/x", "file": "x"}]}
        sizes = {"a": 90 * MB, "w": 7 * MB, "x": 50 * MB}
        over = checks.store("qemu", ["demo", "wallpapers"], store_json, sizes.get)
        self.assertEqual(len(over), 1)
        self.assertIn("the largest: /a (94371840), /w (7340032)", over[0])
        sizes["w"] = 5 * MB
        self.assertEqual(checks.store("qemu", ["demo", "wallpapers"], store_json, sizes.get), [], "streamed apart")
        self.assertEqual(checks.store("qemu", ["demo"], store_json, {}.get), [], "sizes unknown: not judged")
        many = {"demo": [{"path": f"/{i}", "file": "a"} for i in range(513)]}
        self.assertIn("513 entries", checks.store("q", ["demo"], many, lambda f: 1)[0])

    def test_the_largest_five_are_named_largest_first(self):
        rows = [{"path": f"/{n}", "file": str(n)} for n in range(1, 8)]
        over = checks.store("q", ["demo"], {"demo": rows}, lambda f: int(f) * 20 * MB)
        self.assertIn("the largest: /7 (146800640), /6 (125829120), /5 (104857600), /4 (83886080), "
                      "/3 (62914560)", over[0])
        self.assertNotIn("/2 (", over[0])

    def test_a_region_entry_is_neither_loaded_nor_counted(self):
        rows = [{"path": "/a", "file": "a"}, {"path": "/toolchains/r-test/r-test.pack", "file": "p"}]
        sizes = {"a": 90 * MB, "p": 30 * MB}
        self.assertEqual(checks.store("q", ["demo"], {"demo": rows}, sizes.get), [])
        self.assertEqual(checks.loaded(rows, sizes.get), (90 * MB, [(90 * MB, "/a")]))
        many = {"demo": [{"path": f"/{i}", "file": "a"} for i in range(512)] + rows[1:]}
        self.assertEqual(checks.store("q", ["demo"], many, lambda f: 1), [])

    def test_the_room_line_says_what_is_left(self):
        self.assertEqual(checks.room(98408298), "the store loads 98408298 of 100663296 bytes, 2254998 left")

    def test_a_stale_release_manifest_fails_and_a_pending_one_is_said(self):
        caps = [cap("vfs", 0x18, 0x100, 0x118), cap("browser", 0x183d, 0x100, 0x193d)]
        blobs = {"vfs.bin": (0x18, 0x0), "browser.bin": (0x1800, 0x100)}
        pend = {"browser": ((0x1800, 0x100), (0x183d, 0x100), "why")}
        got = checks.sealed("qemu", caps, {}, False, blobs.get, lambda b: b, pending=pend)
        self.assertEqual(got, ["qemu: vfs's sealed manifest grants 0x18/0x0, Capsule.mk says 0x18/0x100: reseal it"])
        # A second drift of the pending capsule, or a reseal that made the
        # entry stale, fails: the entry excuses one exact pair.
        blobs["browser.bin"] = (0x1000, 0x100)
        self.assertIn("update or remove its PENDING entry",
                      checks.sealed("q", caps[1:], {}, False, blobs.get, lambda b: b, pending=pend)[0])
        blobs["browser.bin"] = (0x183d, 0x100)
        self.assertIn("update or remove its PENDING entry",
                      checks.sealed("q", caps[1:], {}, False, blobs.get, lambda b: b, pending=pend)[0])
        self.assertEqual(checks.sealed("qemu-dev", caps, {}, True, blobs.get, lambda b: b), [], "a dev seal signs again")

    def test_a_grant_outside_its_ceiling_fails(self):
        self.assertEqual(checks.grants("q", [cap("a", 0x18, 0x100, 0x18)], {}, False),
                         ["q: a grants 0x118, outside its ceiling 0x18"])
        self.assertEqual(checks.grants("q", [cap("a", 0x18, 0x100, 0x118)], {"a": "0x1000000000000"}, True), [])

    def test_the_image_ceiling_holds_the_development_caps_on_a_twin(self):
        caps = [cap("vfs", 0x18, 0x100, 0x118)]
        self.assertEqual(checks.image_ceiling("dev", caps, {"vfs": "0x1000000000000"}, True), [])
        probe = [("proof_io", 0x1b)]
        self.assertIn("lacks 0x3", checks.image_ceiling("q", caps, {}, False, probe)[0])

    def test_a_release_image_ships_no_capsule_built_with_direct(self):
        caps = [dict(cap("net-core", 1, 0, 1), cargo_features="dev-mirror,direct-route"),
                dict(cap("browser", 1, 0, 1), cargo_features="direct-route"),
                dict(cap("dns", 1, 0, 1), cargo_features="")]
        self.assertEqual(checks.no_direct("q", caps, False),
                         ["q: net-core is built with direct-route, which no release carries",
                          "q: browser is built with direct-route, which no release carries"])
        self.assertEqual(checks.no_direct("q-dev", caps, True), [], "a development twin may")
        self.assertEqual(checks.no_direct("q", [dict(cap("x", 1, 0, 1), cargo_features="direct-routes")], False), [])
        self.assertEqual(checks.no_direct("q", [cap("y", 1, 0, 1)], False), [], "no cargo features at all")

    def test_no_release_profile_carries_a_development_capsule(self):
        with open(os.path.join(ROOT, "tools/nix/capsules.json"), encoding="utf-8") as f:
            dev = {e["feature"] for e in json.load(f) if e["dev_only"] and e["feature"]}
        self.assertIn("nonos-capsule-attack", dev)
        releases = {n: set(i["enabled"]) for n, i in profiles.images(profiles.load(ROOT)) if i["release"]}
        self.assertLessEqual({"standard", "server", "hardened", "airgapped", "core"}, set(releases))
        for name, on in releases.items():
            self.assertEqual(on & dev, set(), name)
            # Its one output is the line of capsule-serial-debug, which qemu keeps.
            self.assertEqual("nonos-capsule-proof-io" in on, "capsule-serial-debug" in on, name)

    def test_shipped_follows_the_features_and_the_tool_registry(self):
        cat = [cap("a", 1, 0, 1, "fa"), cap("rg", 1, 0, 1, "fr", "target/upstream-rg/bin/rg")]
        self.assertEqual([e["slug"] for e in checks.shipped(cat, {"fa"})], ["a"])
        self.assertEqual([e["slug"] for e in checks.shipped(cat, {"nonos-tool-capsules"})], ["rg"])

    def test_a_lane_whose_capsule_is_in_no_image_fails(self):
        images = {"dev": {"enabled": ["base"], "release": False}}
        cat = [cap("spawn-proof", 1, 0, 1, "sp"), cap("std-tests", 1, 0, 1, "st")]
        lane = (("std", "run.sh", "dev", ("sp",), ("std_tests",), ("spawn-proof", "std-tests"),
                 ("/capsules/std_tests.elf",)),)
        got = lanes.lanes(images, {"sp"}, cat, {"std_tests": []}, lane)
        self.assertEqual(got, ["lane std (run.sh): the store carries no /capsules/std_tests.elf"])
        ok = lanes.lanes(images, {"sp"}, cat, {"std_tests": [{"path": "/capsules/std_tests.elf"}]}, lane)
        self.assertEqual(ok, [])
        self.assertIn("no feature sp", lanes.lanes(images, set(), cat, {}, lane)[0])

    def test_a_lane_that_starts_the_launcher_needs_its_files_in_the_store(self):
        images = {"dev": {"enabled": [], "release": False}}
        feature, group = store_groups.LAUNCHER_FEATURE, store_groups.LAUNCHER_GROUP
        cat = [cap("spawn-proof", 1, 0, 1, feature)]
        lane = (("std", "run.sh", "dev", (feature,), (), ("spawn-proof",), lanes.LAUNCHER),)
        self.assertEqual(lanes.lanes(images, {feature}, cat, {}, lane),
                         [f"lane std (run.sh): the store carries no {p}" for p in lanes.LAUNCHER])
        store_json = {group: [{"path": p} for p in lanes.LAUNCHER]}
        self.assertEqual(lanes.lanes(images, {feature}, cat, store_json, lane), [])
        # The group is packed only where the kernel starts the launcher.
        idle = (("other", "x.sh", "dev", (), (), (), lanes.LAUNCHER[:1]),)
        self.assertEqual(lanes.lanes(images, {feature}, cat, store_json, idle),
                         [f"lane other (x.sh): the store carries no {lanes.LAUNCHER[0]}"])
        self.assertEqual(store_groups.packed({"release": False, "store": {"demo": False, "media": False,
                                                                           "linux": False}}, {feature}),
                         ["dev", group])


@unittest.skipUnless(shutil.which("nix") and shutil.which("git"), "the flake is read by nix, through git")
class Flake(unittest.TestCase):
    def test_nix_reads_the_files_git_knows_and_no_other(self):
        with tempfile.TemporaryDirectory() as root:
            for name, text in {"flake.nix": "{ outputs = _: { }; }", ".gitignore": "scratch.bin\n",
                               "scratch.bin": ""}.items():
                with open(os.path.join(root, name), "w") as f:
                    f.write(text)
            subprocess.run(["git", "init", "-q", root], check=True)
            subprocess.run(["git", "-C", root, "add", "-A"], check=True)
            seen = f"builtins.attrNames (builtins.readDir {profiles.FLAKE.format(root=root)}.outPath)"
            out = subprocess.run([*profiles.NIX, seen], capture_output=True, text=True, check=True).stdout
        self.assertEqual(json.loads(out), [".gitignore", "flake.nix"])


if __name__ == "__main__":
    unittest.main()

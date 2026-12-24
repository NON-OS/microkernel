# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The ceiling of an image make builds covers each capsule its features
embed and nothing more, and the kernel build is given it."""

import json
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_own_image import ceiling  # noqa: E402

CATALOGUE = json.loads((ROOT / ceiling.CATALOGUE).read_text())
CAPS = {e["slug"]: int(e["caps_ceiling"], 16) for e in CATALOGUE}
FEATURE = {e["slug"]: e["feature"] for e in CATALOGUE}
# The set tools/nonos-config never leaves out.
BASE = ["proof-io", "ramfs", "keyring", "entropy", "crypto", "vfs", "policy", "attest"]
POWER = 1 << 43


def of(slugs):
    with tempfile.TemporaryDirectory() as d:
        out = Path(d) / "sub/ceiling.bin"
        made = ceiling.write(ROOT, ["microkernel-core"] + [FEATURE[s] for s in slugs], out)
        return made, out.read_bytes()


class Ceiling(unittest.TestCase):
    def test_every_capsule_starts_in_an_image_that_carries_it(self):
        for slug in CAPS:
            (bits, _), blob = of([slug])
            self.assertEqual(CAPS[slug] & ~bits, 0, slug)
            self.assertEqual(int.from_bytes(blob, "little"), bits)

    def test_an_image_with_acpi_and_power_can_turn_the_machine_off(self):
        (bits, count), _ = of(BASE + ["acpi", "power"])
        self.assertEqual(count, len(BASE) + 2)
        self.assertEqual((CAPS["acpi"] | CAPS["power"] | CAPS["policy"]) & ~bits, 0)
        self.assertTrue(bits & POWER)

    def test_no_bit_goes_past_what_the_chosen_capsules_declare(self):
        (bits, _), _ = of(BASE)
        want = 0
        for slug in BASE:
            want |= CAPS[slug]
        self.assertEqual(bits, want)
        self.assertFalse(bits & POWER)

    def test_a_profile_carries_the_capsules_of_the_features_it_names(self):
        capsules, release = ceiling.carried(ROOT, ["microkernel-capsules"])
        self.assertEqual({e["slug"] for e in capsules}, {"proof-io", "ramfs", "keyring"})
        self.assertFalse(release)

    def test_a_release_and_a_bare_core_leave_the_sealed_file(self):
        with tempfile.TemporaryDirectory() as d:
            for features in (["microkernel-capsules", "nonos-release"], ["microkernel-core"]):
                out = Path(d) / "ceiling.bin"
                out.write_bytes(b"\xff" * 8)
                self.assertIsNone(ceiling.write(ROOT, features, out))
                self.assertFalse(out.exists())

    def test_the_same_ceiling_is_not_written_twice(self):
        with tempfile.TemporaryDirectory() as d:
            out = Path(d) / "ceiling.bin"
            ceiling.write(ROOT, ["microkernel-capsules"], out)
            os.utime(out, (1, 1))
            ceiling.write(ROOT, ["microkernel-capsules"], out)
            self.assertEqual(out.stat().st_mtime, 1)

    def test_the_command_writes_it_and_wants_a_place(self):
        tool = [sys.executable, str(ROOT / "tools/nonos-own-image")]
        with tempfile.TemporaryDirectory() as d:
            out = Path(d) / "ceiling.bin"
            r = subprocess.run(tool + ["ceiling", "--features", "microkernel-capsules", "--out", str(out)],
                               capture_output=True, text=True, check=False)
            self.assertEqual((r.returncode, len(out.read_bytes())), (0, 8), r.stderr)
            self.assertIn("3 capsules", r.stdout)
        for args in (["ceiling", "--features", "microkernel-core"], ["check", "--out", "x"]):
            self.assertEqual(subprocess.run(tool + args, capture_output=True, check=False).returncode, 2)

    def test_an_image_of_your_own_never_builds_without_its_ceiling(self):
        text = (ROOT / "mk/20-build.mk").read_text()
        lines = re.findall(r"^(?:ifeq.*NONOS_OWN_KEYS.*|endif|nonos_with_ceiling = .*|IMAGE_CEILING := .*)$", text, re.M)
        at = [i for i, line in enumerate(lines) if line.startswith("nonos_with_ceiling")]
        self.assertEqual(len(at), 2)
        with tempfile.TemporaryDirectory() as d:
            mk = Path(d) / "Makefile"
            mk.write_text("\n".join(["TARGET_DIR := target", *lines[lines.index(next(x for x in lines if x.startswith("IMAGE_CEILING"))):at[1] + 2],
                                     "all:", "\t@$(nonos_with_ceiling) printenv NONOS_IMAGE_CEILING || echo sealed"]) + "\n")
            said = lambda own: subprocess.run(["make", "-s", "-C", d, f"NONOS_OWN_KEYS={own}"], capture_output=True, text=True,
                                              check=False).stdout.strip().splitlines()[-1]
            path = os.path.join(os.path.realpath(d), "target/image_capability_ceiling.bin")
            self.assertEqual((said(0), said(1)), ("sealed", path))
            (Path(d) / "target").mkdir()
            Path(path).touch()
            self.assertEqual((said(0), said(1)), (path, path))
        # The kernel build stops when the file it is given by name is not there.
        stage = (ROOT / "build_trust_stage.rs").read_text()
        self.assertRegex(stage, r"let strict = named\.is_some\(\)")

    def test_each_kernel_of_capsules_bakes_the_ceiling_of_its_own_features(self):
        text = (ROOT / "mk/20-build.mk").read_text().replace("$(_boot_comma)", ",")
        made = re.search(r"^nonos_make_ceiling = (.*)$", text, re.M).group(1)
        self.assertTrue(made.endswith("ceiling --features $(1) --out $(IMAGE_CEILING)"), made)
        named = re.search(r"^nonos_with_ceiling = (.*)$", text, re.M).group(1)
        self.assertEqual(named, "env $$([ ! -f $(IMAGE_CEILING) ] || "
                                "echo NONOS_IMAGE_CEILING=$(abspath $(IMAGE_CEILING)))")
        found, before = [], ""
        for line in re.sub(r"\\\n\s*", " ", text).splitlines():
            before, last = line, before
            asked = re.search(r"KERNEL_BUILD_FLAGS\).*--features (\S+)|TARGET_TRIPLE\).*--features (\S+)", line)
            if not asked:
                continue
            features = (asked.group(1) or asked.group(2)).replace("$(NONOS_SMP_FEATURE)", "")
            if features in ("$(2)", "$(ARM_KERNEL_FEATURES)") or ceiling.carried(ROOT, features.split(","))[0]:
                self.assertEqual(last, f"\t@$(call nonos_make_ceiling,{features})")
                self.assertIn("$(nonos_with_ceiling) $(CARGO) build", line)
                found.append(features)
        self.assertEqual(sorted(found), ["$(2)", "$(ARM_KERNEL_FEATURES)", "microkernel-desktop-base,nonos-arch-preview",
                                         "microkernel-terminal-only", "nonos-ntp-smoketest"])


if __name__ == "__main__":
    unittest.main()

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A boot log held to a choice: the digest of the features the kernel
prints, and no capsule spawned that the choice leaves out."""

import hashlib
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_own_image import started as st  # noqa: E402

CHOICE = ["microkernel-core", "nonos-production", "nonos-capsule-keyring", "nonos-smp"]


def line_of(features):
    names = st.enabled(ROOT, features)
    return f"[IMAGE] features {len(names)} sha256 {st.digest(names)}\n"


class Digest(unittest.TestCase):
    def test_the_digest_is_of_one_name_a_line_in_byte_order(self):
        self.assertEqual(st.digest(["b", "a"]), hashlib.sha256(b"a\nb\n").hexdigest())
        self.assertNotEqual(st.digest(["ab"]), st.digest(["a", "b"]))

    def test_only_the_features_of_the_table_count(self):
        names = st.enabled(ROOT, CHOICE)
        self.assertIn("nonos-capsule-keyring", names)
        self.assertIn("microkernel-core", names)
        self.assertNotIn("sha3", st.enabled(ROOT, ["microkernel-core", "sha3"]), "an optional dependency")
        self.assertEqual(names, sorted(names))


class Started(unittest.TestCase):
    def test_a_log_of_this_choice_passes(self):
        log = "boot\n" + line_of(CHOICE) + "[SPAWN] name=keyring pid=0x5 caps=0x0 entry=0x0\n"
        self.assertEqual(st.started(ROOT, CHOICE, log), [])

    def test_a_log_of_another_choice_is_named_with_what_to_do(self):
        log = line_of(CHOICE + ["nonos-capsule-entropy"])
        lines = st.started(ROOT, CHOICE, log)
        self.assertEqual(len(lines), 1)
        self.assertIn("run make image again, then boot it", lines[0])

    def test_the_count_alone_does_not_pass(self):
        names = st.enabled(ROOT, CHOICE)
        log = f"[IMAGE] features {len(names)} sha256 {'0' * 64}\n"
        self.assertTrue(st.started(ROOT, CHOICE, log))
        log = f"[IMAGE] features {len(names) + 1} sha256 {st.digest(names)}\n"
        self.assertTrue(st.started(ROOT, CHOICE, log))

    def test_a_log_with_no_image_line_says_what_to_do(self):
        lines = st.started(ROOT, CHOICE, "[SPAWN] name=keyring pid=0x5\n")
        self.assertEqual(len(lines), 1)
        self.assertIn("boot the image make image built", lines[0])

    def test_a_capsule_the_choice_leaves_out_is_named_and_others_are_not(self):
        log = line_of(CHOICE) + "".join(f"[SPAWN] name={n} pid=0x9\n" for n in (
            "keyring", "driver.virtio_net0", "driver.virtio_net1", "init-helper"))
        lines = st.started(ROOT, CHOICE, log)
        self.assertEqual(len(lines), 2, lines)
        self.assertTrue(all("the choice carries no capsule of that name" in l for l in lines))
        net = CHOICE + ["nonos-capsule-driver-virtio-net"]
        self.assertEqual(st.started(ROOT, net, line_of(net) + log[log.index("[SPAWN]"):]), [])

    def test_the_last_image_line_counts(self):
        other = line_of(CHOICE + ["nonos-capsule-entropy"])
        self.assertEqual(st.started(ROOT, CHOICE, other + line_of(CHOICE)), [])
        self.assertTrue(st.started(ROOT, CHOICE, line_of(CHOICE) + other))


if __name__ == "__main__":
    unittest.main()

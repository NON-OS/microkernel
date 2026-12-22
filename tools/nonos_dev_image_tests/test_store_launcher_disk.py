# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The QEMU disk and the stick pack the files of spawn_proof with either
suite, and are then built after them (mk/41-store-launcher.mk): a disk made
on a tree where spawn_proof is not built yet builds it first, and a disk
without a suite neither packs nor waits for it."""

from pathlib import Path
import subprocess
import unittest

ROOT = Path(__file__).resolve().parents[2]
FILES = {"BIN": "sp.elf", "CERT": "sp.cert", "MANIFEST": "sp.manifest", "ATTESTATION": "sp.trailer"}
# What mk/40-boot-disk.mk has set by the time the fragment is read, and the two
# disk rules, each printing what it waits for and what it would pack.
BEFORE = "".join(f"{name} = {value}\n" for name, value in [
    ("QEMU_BLK_STORE_STAMP", "disk.stamp"), ("NONOS_STORE_ENTRIES", "--entry /a=a"),
    ("spawn-proof_ARTIFACTS", " ".join(FILES.values()))] + [(f"spawn-proof_{k}", v) for k, v in FILES.items()])
RULES = ("disk.stamp nonos-mk-usb-img:\n\t@echo '$@ waits [$^] packs [$(strip $(NONOS_STORE_ENTRIES))]'\n"
         + " ".join(FILES.values()) + ":\n\t@true\n")


def disks(*suites):
    made = subprocess.run(["make", "-s", "-f", "-", "-f", "mk/41-store-launcher.mk", "disk.stamp",
                           "nonos-mk-usb-img", *suites],
                          input=BEFORE + RULES, cwd=ROOT, text=True, capture_output=True, check=True)
    return made.stdout.splitlines()


class LauncherOnTheDisks(unittest.TestCase):
    def test_either_suite_packs_the_four_files_and_waits_for_them(self):
        packed = " ".join(f"--entry /capsules/spawn_proof.{ext}={FILES[k]}" for ext, k in (
            ("elf", "BIN"), ("nonos_id_cert.bin", "CERT"), ("manifest.bin", "MANIFEST"),
            ("zk_trailer.bin", "ATTESTATION")))
        waits = " ".join(FILES.values())
        for suite in ("NONOS_STD_TESTS=1", "NONOS_WASM_SPEC=1"):
            with self.subTest(suite=suite):
                self.assertEqual(disks(suite), [f"{disk} waits [{waits}] packs [--entry /a=a {packed}]"
                                                for disk in ("disk.stamp", "nonos-mk-usb-img")])

    def test_a_disk_without_a_suite_neither_packs_nor_waits(self):
        self.assertEqual(disks(), [f"{disk} waits [] packs [--entry /a=a]"
                                   for disk in ("disk.stamp", "nonos-mk-usb-img")])


if __name__ == "__main__":
    unittest.main()

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The footer of kernel.bin read as the loader reads it, and each made kernel
different from the signed one exactly as its case says."""

import random
import struct
import unittest

from nonos_kernel_replay import fixture, footer

K = fixture.kernel()


def differ(a, b):
    return [i for i in range(min(len(a), len(b))) if a[i] != b[i]]


class Read(unittest.TestCase):
    def test_the_seal_layout_reads_back(self):
        f = footer.read(K)
        self.assertEqual((f.kernel_off, f.sig_size, f.proof_size, f.rollback, f.total), (0, 96, 40, 7, len(K)))

    def test_what_is_no_signed_kernel_is_refused(self):
        bad = {"no footer": K[:-1], "empty": b"", "magic": b"X" + K[1:][:-64] + b"NONOSIMX" + K[-56:],
               "version": K[:-64] + K[-64:-56] + struct.pack("<H", 2) + K[-54:],
               "total": K[:-64] + K[-64:-48] + struct.pack("<Q", 5) + K[-40:],
               "no kernel": fixture.kernel(body=b"")}
        for why, data in bad.items():
            with self.assertRaises(footer.FooterError, msg=why):
                footer.read(data)
        f = list(struct.unpack(footer.FORMAT, K[-64:]))
        f[11] = len(K) - 64  # the proof starts at the footer and runs past it
        with self.assertRaisesRegex(footer.FooterError, "proof region ends past"):
            footer.read(K[:-64] + struct.pack(footer.FORMAT, *f))

    def test_fuzzed_footers_read_or_are_refused(self):
        rnd = random.Random(4)
        for _ in range(3000):
            t = bytearray(K)
            for _ in range(rnd.randrange(1, 5)):
                t[len(t) - 1 - rnd.randrange(64)] = rnd.randrange(256)
            try:
                f = footer.read(bytes(t))
            except footer.FooterError:
                continue
            self.assertLessEqual(f.proof_off + f.proof_size, len(t) - 64)


class Made(unittest.TestCase):
    def test_each_flip_changes_one_byte_of_its_region(self):
        f = footer.read(K)
        for case, lo, hi in (("wrong-signature", f.sig_off, f.sig_off + f.sig_size),
                             ("changed-byte", f.kernel_off, f.kernel_off + f.kernel_size),
                             ("wrong-proof", f.proof_off, f.proof_off + f.proof_size)):
            m = footer.made(case, K)
            self.assertEqual(len(m), len(K), case)
            d = differ(K, m)
            self.assertEqual(len(d), 1, case)
            self.assertTrue(lo <= d[0] < hi, case)
            self.assertEqual(footer.read(m), f, case)

    def test_the_cut_kernel_is_a_prefix_with_no_footer(self):
        m = footer.made("cut-image", K)
        self.assertTrue(K.startswith(m) and len(m) < len(K))
        with self.assertRaises(footer.FooterError):
            footer.read(m)
        tricky = footer.MAGIC * 400
        self.assertNotEqual(footer.cut(tricky)[-64:-56], footer.MAGIC)

    def test_no_wrong_proof_of_a_kernel_with_no_proof(self):
        with self.assertRaisesRegex(footer.FooterError, "no proof region"):
            footer.made("wrong-proof", fixture.kernel(proof=b""))
        with self.assertRaises(footer.FooterError):
            footer.made("older-index", K)

    def test_a_given_kernel_must_be_able_to_show_its_case(self):
        older, newer = fixture.kernel(body=b"OLD" * 99, rollback=6), fixture.kernel(body=b"NEW" * 99, rollback=8)
        self.assertEqual(footer.given("older-index", older, K), older)
        for bad in (K, newer, fixture.kernel(body=b"OLD" * 99, rollback=7)):
            with self.assertRaises(footer.FooterError):
                footer.given("older-index", bad, K)
        self.assertEqual(footer.given("wrong-epoch", newer, K), newer)
        for bad in (K, older):
            with self.assertRaises(footer.FooterError):
                footer.given("wrong-epoch", bad, K)

    def test_a_changed_proof_is_no_kernel_of_another_epoch(self):
        for case in ("older-index", "wrong-epoch"):
            with self.assertRaisesRegex(footer.FooterError, "the same kernel as the one under test"):
                footer.given(case, K, K)
        swapped = footer.made("wrong-proof", K)
        with self.assertRaisesRegex(footer.FooterError, "only its proof differs"):
            footer.given("wrong-epoch", swapped, K)
        resigned = footer.made("wrong-signature", swapped)
        self.assertEqual(footer.given("wrong-epoch", resigned, K), resigned)
        rebuilt = footer.made("changed-byte", swapped)
        self.assertEqual(footer.given("wrong-epoch", rebuilt, K), rebuilt)


if __name__ == "__main__":
    unittest.main()

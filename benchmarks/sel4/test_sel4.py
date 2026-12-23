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
"""The sel4bench parser against serial text in the shape sel4bench prints:
rows named by their non-statistic fields, a boot with a cut or missing
JSON block giving nothing, and the table taking the median of medians;
and the build output check, against stand-in images.

    python3 -m unittest benchmarks/sel4/test_sel4.py"""

import json
import os
import random
import re
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import image  # noqa: E402
import parse  # noqa: E402


def serial(null_median, call_median):
    sets = [{"Benchmark": "Hardware null_syscall thread", "Results": [{"Min": 1, "Median": null_median}]},
            {"Benchmark": "One way IPC microbenchmarks", "Results": [
                {"Function": "seL4_Call", "Direction": "client->server", "Median": call_median, "Samples": 16},
                {"Function": "seL4_ReplyRecv", "Direction": "server->client", "Median": call_median + 10}]}]
    return ("seL4 Benchmark\r\nHardware Benchmarks (iteration 0)\r\n" + parse.START + "\n"
            + json.dumps(sets, indent=1).replace("\n", "\r\n") + "\r\n" + parse.END + "\r\nAll is well in the universe.\r\n")


class Sel4(unittest.TestCase):
    def test_the_shell_reads_the_lock_never_the_checkout(self):
        # Evaluating a path of the checkout copies all of it into the store,
        # build output and sockets included; the shell reads flake.lock alone.
        with open(os.path.join(HERE, "shell.nix")) as f:
            nix = f.read()
        self.assertNotIn("getFlake", nix)
        self.assertEqual(re.findall(r"\.\./[\w./-]+", nix), ["../../flake.lock"])
        with open(os.path.join(HERE, "..", "..", "flake.lock")) as f:
            lock = json.load(f)
        locked = lock["nodes"][lock["nodes"]["root"]["inputs"]["nixpkgs"]]["locked"]
        self.assertEqual(locked["type"], "github")
        self.assertRegex(locked["rev"], r"^[0-9a-f]{40}$")
        self.assertTrue(locked["narHash"].startswith("sha256-"))

    def test_only_one_kernel_and_one_image_are_booted(self):
        with tempfile.TemporaryDirectory() as d:
            for name in ("kernel-x86_64-pc99", "sel4bench-image-ia32-pc99"):
                open(os.path.join(d, name), "w").close()
            self.assertEqual(image.images(d), (os.path.join(d, "kernel-x86_64-pc99"),
                                               os.path.join(d, "sel4bench-image-ia32-pc99")))
            open(os.path.join(d, "sel4bench-image-old"), "w").close()
            with self.assertRaisesRegex(RuntimeError, "one sel4bench image"):
                image.images(d)

    def test_the_tool_check_names_what_is_absent(self):
        kept = image.TOOLS, image.MODULES
        image.TOOLS, image.MODULES = ("sh", "no-such-tool-here"), ("json", "no_such_module", "no_such.sub")
        try:
            self.assertEqual(image.missing(), ["no-such-tool-here", "python3 module no_such_module",
                                               "python3 module no_such.sub"])
        finally:
            image.TOOLS, image.MODULES = kept

    def test_rows_are_named_by_their_fields(self):
        r = parse.results(serial(120, 300))
        self.assertEqual(r[("Hardware null_syscall thread", "")], 120)
        self.assertEqual(r[("One way IPC microbenchmarks", "Function seL4_Call, Direction client->server")], 300)
        self.assertEqual(len(r), 3)
        self.assertEqual(parse.results(serial(120, 300).replace("\n", "\r\n")), r)

    def test_a_cut_or_missing_block_gives_nothing(self):
        whole = serial(120, 300)
        self.assertEqual(parse.results(whole[: whole.index(parse.END)]), {})
        self.assertEqual(parse.results("seL4 booted, then nothing"), {})
        self.assertEqual(parse.results(parse.START + "\n{not json\n" + parse.END), {})

    def test_any_block_gives_rows_of_numbers_and_never_raises(self):
        rng = random.Random(0)
        pieces = ['{"Benchmark": "b", "Results": [{"Median": 5}]}', '{"Results": 3}', '[1]', '"x"',
                  '{"Results": [7, {"Median": "slow"}, {"Median": true}, {"Median": 2.5, "F": [1]}]}',
                  '{"Benchmark": [1], "Results": [{"Median": 1}]}', 'null', '{}']
        for _ in range(2000):
            body = "[" + ",".join(rng.choice(pieces) for _ in range(rng.randrange(5))) + "]"
            body = body[:rng.randrange(len(body) + 1)] if rng.random() < 0.3 else body
            got = parse.results(parse.START + "\n" + body + "\n" + parse.END)
            for (bench, name), median in got.items():
                self.assertIsInstance(bench, str)
                self.assertIsInstance(median, (int, float))
            parse.table([got])

    def test_a_kernel_that_stops_is_seen_at_once(self):
        self.assertEqual(parse.stopped("Boot config\r\nPCIDs not supported by the processor\r\n"),
                         "PCIDs not supported by the processor")
        self.assertEqual(parse.stopped('seL4 called fail at a.c:1 in function f, saying "x"\nHalting...'),
                         'seL4 called fail at a.c:1 in function f, saying "x"')
        self.assertIsNone(parse.stopped(serial(120, 300)))

    def test_table_takes_the_median_of_medians_and_counts_boots(self):
        boots = [parse.results(serial(n, 300)) for n in (130, 110, 120)] + [{}]
        t = parse.table(boots)
        self.assertIn("| Hardware null_syscall thread | all | 3 of 4 | 120 (110-130) |", t)


if __name__ == "__main__":
    unittest.main()

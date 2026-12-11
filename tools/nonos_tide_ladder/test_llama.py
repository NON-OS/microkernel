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
"""The llama.cpp side of the ladder: llama-bench is run capped at the
the memory of the class (a systemd scope, else RLIMIT_AS) on the boots' threads, its JSON read the way the gate
timed run counts, and set beside the line member of Tide by member."""

import json
import os
import subprocess
import sys
import tempfile
import unittest

from . import cap, compare, llama, prov
from .table import classes, files


def bench_json(commit="00af635", cpu="AMD EPYC 7763"):
    row = {"build_commit": commit, "cpu_info": cpu}
    return json.dumps([
        dict(row, n_prompt=512, n_gen=0, avg_ns=2_000_000_000, avg_ts=256.0),
        dict(row, n_prompt=0, n_gen=128, avg_ns=6_400_000_000, avg_ts=20.0),
    ])


class Llama(unittest.TestCase):
    def test_it_runs_llama_bench_s_pp512_and_tg128(self):
        self.assertEqual(llama.command("/b/llama-bench", "/m/x.gguf", 8, 3),
                         ["/b/llama-bench", "-m", "/m/x.gguf", "-p", "512", "-n", "128",
                          "-t", "8", "-r", "3", "-o", "json"])

    def test_a_scope_caps_it_where_there_is_one(self):
        argv, pre, named = cap.capped(["/b/llama-bench"], "8192M", True)
        self.assertEqual(argv[:4], ["systemd-run", "--user", "--scope", "--quiet"])
        self.assertIn("MemoryMax=8192M", argv)
        self.assertIn("MemorySwapMax=0", argv)
        self.assertEqual((argv[-1], pre), ("/b/llama-bench", None))
        self.assertEqual(named, "systemd scope MemoryMax=8192M, swap off")

    def test_else_its_address_space_is_capped(self):
        grab = [sys.executable, "-c", "bytearray(1 << 30)"]
        argv, pre, named = cap.capped(grab, "512M", False)
        self.assertEqual((argv, named), (grab, "RLIMIT_AS=512M"))
        self.assertNotEqual(subprocess.run(argv, preexec_fn=pre, capture_output=True).returncode,
                            0, "a gibibyte past a 512 MiB cap is refused")
        argv, pre, _ = cap.capped(grab, "4G", False)
        self.assertEqual(subprocess.run(argv, preexec_fn=pre, capture_output=True).returncode, 0)
        self.assertEqual(cap.to_bytes("8192M"), 8 << 30)

    def test_a_split_model_opens_at_its_first_part(self):
        set_files = files()
        path = llama.model_path("coder-32b", {"coder-32b"}, set_files, "/m")
        self.assertTrue(path.endswith("target/models/files/qwen2.5-coder-32b-q4_k_m-00001-of-00003.gguf"))
        self.assertEqual(llama.model_path("r1-qwen-7b", set(), set_files, "/m"),
                         "/m/DeepSeek-R1-Distill-Qwen-7B-Q4_K_M.gguf")
        self.assertEqual([m[0] for m in classes()[0][3]], ["coder-1.5b"])

    def test_a_draft_is_not_benched_alone(self):
        c16 = classes()[2]
        with tempfile.TemporaryDirectory() as out:
            got = llama.run(c16, set(), files(), "/m", "false", 8, 1, out, scope=False)
        self.assertEqual([g[1] for g in got], ["coder-32b", "r1-llama-70b"])
        self.assertTrue(all(isinstance(g[2], str) for g in got), "false runs nothing")

    def test_the_first_token_is_the_prompt_and_one_step(self):
        self.assertEqual(llama.parse(bench_json()), ("00af635", "AMD EPYC 7763", 256.0, 20.0, 2050))
        with self.assertRaises(ValueError):
            llama.parse("")

    def test_tide_and_llama_cpp_side_by_side(self):
        serial = ("[TIDE-SPEED] class 8g coder-7b: prompt 512 tokens, first token 1800 ms, "
                  "284.44 tokens/s prompt; 128 tokens in 5120 ms, 25.00 tokens/s decode\n")
        scope = "systemd scope MemoryMax=8192M, swap off"
        got = [("8g", "coder-7b", llama.parse(bench_json()), scope, 80.0),
               ("8g", "r1-qwen-7b", "rc 1, see e", scope, None)]
        out = compare.table({"8g": serial}, got, {"8g coder-7b": 50.0})
        self.assertIn("| 8g | coder-7b | 1800 / 2050 | 284.44 / 256.00 | 25.00 / 20.00 | 1.25 "
                      "| 50.0 / 80.0 | 2.000 / 4.000 |", out)
        self.assertIn("| 8g | r1-qwen-7b | - / - | - / - | - / - | llama.cpp: rc 1, see e "
                      "| - / - | - / - |", out)
        self.assertIn("llama.cpp 00af635 on AMD EPYC 7763", out)
        self.assertIn(f"llama.cpp memory cap: {scope} (8g)", out)


class Provenance(unittest.TestCase):
    def test_the_header_names_commit_machine_command_and_time(self):
        cpu = "processor\t: 0\nmodel name\t: AMD Ryzen 9 7900\nprocessor\t: 1\n"
        host = prov.machine(cpu, "MemTotal:       65536000 kB\n", "6.8.0", True)
        self.assertEqual(host, "AMD Ryzen 9 7900, 2 logical CPUs, 62.5 GiB, Linux 6.8.0, "
                         "QEMU with KVM")
        out = prov.header("0cdfa65cc0ab", host, ["python3", "-m", "x", "--class", "4g"], "now")
        for want in ("Commit: 0cdfa65cc0ab", "Machine: AMD Ryzen 9 7900",
                     "Command: `python3 -m x --class 4g`", "Run: now"):
            self.assertIn(want, out)

    def test_the_commit_is_the_checkout_s(self):
        self.assertRegex(prov.commit(os.path.dirname(__file__)), r"^[0-9a-f]{12}(\+dirty)?$")


if __name__ == "__main__":
    unittest.main()

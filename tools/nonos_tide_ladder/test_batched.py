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
"""the JSONL of llama-batched-bench read as the gate counts tokens together,
and set beside the class pass member of the gate by member."""

import unittest

from . import batched

LINE = ('{"n_kv_max": 1088, "pp": 8, "tg": 8, "pl": %d, "t_pp": 1.0, "speed_pp": 8.0, '
        '"t_tg": 3.0, "speed_tg": 8.0, "t": %s, "speed": 1.0}')


class Batched(unittest.TestCase):
    def test_a_run_s_rate_is_generated_tokens_over_its_whole_time(self):
        text = "llama_model_load: ...\n" + LINE % (1, "4.0") + "\n" + LINE % (32, "64.0") + "\n"
        self.assertEqual(batched.parse(text), {1: 2.0, 32: 4.0})
        with self.assertRaises(ValueError):
            batched.parse("main: error\n")

    def test_the_command_runs_one_and_the_gate_s_agents(self):
        argv = batched.command("llama-batched-bench", "m.gguf", 8, 32)
        for flag, value in (("-npl", "1,32"), ("-npp", "8"), ("-ntg", "8"), ("-t", "8"),
                            ("-c", str(32 * 16 + 64)), ("--output-format", "jsonl")):
            self.assertEqual(argv[argv.index(flag) + 1], value)

    def test_the_class_pass_beside_llama_cpp(self):
        serial = ("[TIDE-GATE] class 16g r1-llama-70b: 32 sessions, 9 waves, 256 tokens, "
                  "28.44 tokens per wave, 180000 ms, 1.42 tokens/s together\n")
        found = [("16g", "r1-llama-70b", {1: 0.31, 32: 0.52}, "scope"),
                 ("16g", "coder-32b", "rc 137, see e", "scope")]
        out = batched.table({"16g": serial}, found)
        self.assertIn("| 16g | r1-llama-70b | 32 | 1.42 / 0.52 | 0.31 |", out)
        self.assertIn("| 16g | coder-32b | - | - / - | llama.cpp: rc 137, see e |", out)


if __name__ == "__main__":
    unittest.main()

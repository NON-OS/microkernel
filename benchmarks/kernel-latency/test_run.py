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
"""The facts run.py heads its summary with that it reads from the logs:
the TSC rate of each system, the median of its runs, and nothing for a
system whose runs printed none.

    python3 -m unittest benchmarks/kernel-latency/test_run.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import run  # noqa: E402


class Facts(unittest.TestCase):
    def test_the_rate_is_the_median_of_the_runs(self):
        texts = [("Linux, host", "TSC hz=3700000000\nLINUX latency x: p50=1 p90=2 n=2000 clock=tsc\n"),
                 ("Linux, host", "TSC hz=3699000000\n"), ("Linux, host", "TSC hz=3701000000\n"),
                 ("NONOS, KVM guest", "no rate here\n"), ("Linux, KVM guest", "TSC none\n")]
        self.assertEqual(run.tsc_rates(texts), {"tsc rate, Linux, host": "3.700 GHz"})


if __name__ == "__main__":
    unittest.main()

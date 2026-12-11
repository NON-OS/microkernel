#!/usr/bin/env python3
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
"""tools/build-budget.py: the small-machine build budget, tools/nonos_build_budget
run from a checkout. `tools/build-budget.py run --out r.json --set store=DIR
--set checkout=.` measures the clean, warm and incremental development image
as 4 CPUs with 8 GiB; `check r.json` holds a record to the limits."""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from nonos_build_budget.__main__ import main  # noqa: E402

sys.exit(main())

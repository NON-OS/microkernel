#!/usr/bin/env python3
# NONOS Operating System
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Seed the raw device proof parser with a canonical one-byte envelope."""

import argparse
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--out", type=Path, required=True)
out = parser.parse_args().out
out.mkdir(parents=True, exist_ok=True)
entry = bytearray(193)
entry[:8] = b"NZKDPRF1"
entry[104] = 1
entry[188] = 1
(out / "device-envelope").write_bytes(entry)

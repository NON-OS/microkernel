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
"""Seed nsh_ek's fuzz target with the EK public area and certificates
under ../vectors, each with its source in its SOURCES.md."""

import argparse
import pathlib

VECTORS = pathlib.Path(__file__).resolve().parent.parent / "vectors"


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--out", type=pathlib.Path, required=True)
    out = ap.parse_args().out / "ek_inputs"
    out.mkdir(parents=True, exist_ok=True)
    for p in sorted(VECTORS.glob("*.der")) + sorted(VECTORS.glob("*.public")):
        (out / p.name).write_bytes(p.read_bytes())


if __name__ == "__main__":
    main()

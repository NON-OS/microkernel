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

"""Seed the nxa_decode corpus with the small scene make_art.py wrote for the
host tests: a fuzzer starting from nothing would first have to find the magic,
the quantisers and a body length that agrees with the file."""

import argparse
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
SCENE = HERE.parent / "src/tui_tests/fixture/scene.nxa"


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--out", required=True, help="corpus/<target>")
    out = pathlib.Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    (out / "scene").write_bytes(SCENE.read_bytes())
    print(f"wrote 1 seed to {out}")


if __name__ == "__main__":
    main()

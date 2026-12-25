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
"""Write the seed corpus for the http_response target: the conformance
cases and the hostile responses under ../vectors, each as its own seed,
so the fuzzer starts from heads and bodies the parser reads and the ways
they go wrong (heads cut or too large, lengths too large or unreadable,
chunk sizes that are no size, codings that do not undo or stack deep)."""

import argparse
import pathlib

VECTORS = pathlib.Path(__file__).resolve().parent.parent / "vectors"
SETS = ("cases", "hostile")


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--out", default="corpus/http_response", help="corpus directory")
    args = ap.parse_args()
    out = pathlib.Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    n = 0
    for name in SETS:
        for raw in sorted((VECTORS / name).glob("*.raw")):
            (out / f"{name}-{raw.stem}").write_bytes(raw.read_bytes())
            n += 1
    print(f"wrote {n} seeds to {out}")


if __name__ == "__main__":
    main()

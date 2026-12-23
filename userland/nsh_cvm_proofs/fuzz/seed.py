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
"""Seed nsh_cvm's fuzz targets with the public vectors under ../vectors,
each with its source in its SOURCES.md."""

import argparse
import pathlib

VECTORS = pathlib.Path(__file__).resolve().parent.parent / "vectors"

SEEDS = {
    "cvm_x509": ["snp/*.der", "snp/crl/*.crl", "snp/crl/test/*", "tdx/crl/*.crl"],
    "cvm_evidence": ["snp/*.report", "tdx/*.quote"],
    "cvm_collateral": ["tdx/collateral/*.json"],
}


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--out", type=pathlib.Path, required=True)
    a = ap.parse_args()
    for target, globs in SEEDS.items():
        out = a.out / target
        out.mkdir(parents=True, exist_ok=True)
        for g in globs:
            for p in sorted(VECTORS.glob(g)):
                (out / p.name).write_bytes(p.read_bytes())


if __name__ == "__main__":
    main()

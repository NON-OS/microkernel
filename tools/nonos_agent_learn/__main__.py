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

"""nonos-agent-learn.py --examples <jsonl> --base <model dir> --out <dir>"""

import argparse
import sys

from .train import train


def main():
    ap = argparse.ArgumentParser(description="train a LoRA adapter on verified examples")
    ap.add_argument("--examples", required=True, help="forge examples output, one JSON line each")
    ap.add_argument("--base", required=True, help="the base model's Hugging Face folder")
    ap.add_argument("--out", required=True, help="where the adapter is written")
    ap.add_argument("--epochs", type=int, default=3)
    ap.add_argument("--rank", type=int, default=16)
    ap.add_argument("--lr", type=float, default=2e-4)
    ap.add_argument("--max-len", type=int, default=2048)
    ap.add_argument("--seed", type=int, default=1)
    a = ap.parse_args()
    for line in train(a.examples, a.base, a.out, a.epochs, a.rank, a.lr, a.max_len, a.seed):
        print(line, flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())

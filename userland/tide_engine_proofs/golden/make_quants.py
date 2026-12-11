# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Golden vectors for the weight formats of Tide, from the reference of llama.cpp.

For each format Tide reads, a few blocks of seeded random bytes, their f16
multipliers set to finite values, dequantized by gguf-py reference
dequantizers (llama.cpp Python port of ggml-quants.c), written as the
block bytes and the f32 bits of each value. tide_engine_proofs' golden test
dequantizes the same bytes and wants the same bits.

    pip install --target DIR gguf==0.19.0 numpy
    python3 -I golden/make_quants.py DIR golden/

The files are committed; this is how to make them again.
"""

import sys

SEED = 20261204
BLOCKS = 3
# name, ggml type number, byte offsets of each f16 multiplier in a block
FORMATS = [
    ("q8_0", 8, [0]),
    ("q4_0", 2, [0]),
    ("q5_0", 6, [0]),
    ("q5_1", 7, [0, 2]),
    ("q4_k", 12, [0, 2]),
    ("q5_k", 13, [0, 2]),
    ("q6_k", 14, [208]),
    ("q2_k", 10, [80, 82]),
    ("q3_k", 11, [108]),
    ("iq4_nl", 20, [0]),
]


def main(lib, out):
    sys.path.insert(0, lib)
    import numpy as np
    from importlib.metadata import version as installed
    from gguf import GGMLQuantizationType, GGML_QUANT_SIZES
    from gguf.quants import dequantize

    version = installed("gguf")
    rng = np.random.default_rng(SEED)
    for name, code, halves in FORMATS:
        ty = GGMLQuantizationType(code)
        values, size = GGML_QUANT_SIZES[ty]
        blocks = rng.integers(0, 256, size=(BLOCKS, size), dtype=np.uint8)
        for b in range(BLOCKS):
            for at in halves:
                h = np.array([rng.uniform(-0.05, 0.05)], dtype=np.float16).view(np.uint8)
                blocks[b, at:at + 2] = h
        flat = dequantize(blocks.reshape(-1), ty).astype(np.float32).reshape(BLOCKS, values)
        with open(f"{out}/{name}.txt", "w") as f:
            f.write(f"# {name}: gguf-py {version} reference, seed {SEED}; made by make_quants.py\n")
            for b in range(BLOCKS):
                f.write("block " + blocks[b].tobytes().hex() + "\n")
                bits = flat[b].view(np.uint32)
                f.write("values " + " ".join(f"{v:08x}" for v in bits) + "\n")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("usage: make_quants.py GGUF_PY_DIR OUT_DIR")
    main(sys.argv[1], sys.argv[2])

# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""tools/mutate.py: which lines it mutates, which changes it makes, and
that a mutant with the bytecode of the unmutated source is told apart."""

import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tools"))
import mutate  # noqa: E402

SRC = '''# pragma version 0.4.3
"""
@notice a < b in a docstring is not code,
        nor x + 1 on its second line
"""
# a comment: x + 1
LIMIT: constant(uint256) = 10


@internal
@pure
def f(a: uint256, b: uint256) -> uint256:
    if a < b and b != 0:
        return a + b // 2
    return a - b
'''


def _changes(src):
    return [(n, what) for n, what, _ in mutate.mutants(src, mutate.code_lines(src))]


def test_only_code_lines_are_mutated():
    assert mutate.code_lines(SRC) == [7, 12, 13, 14, 15]


def test_every_operator_and_literal_is_changed_once_per_swap():
    got = _changes(SRC)
    assert (7, "10 -> 11") in got
    assert (13, "< -> <=") in got
    assert (13, "and -> or") in got
    assert (13, "!= -> ==") in got
    assert (13, "0 -> 1") in got
    assert (14, "+ -> -") in got
    assert (14, "// -> *") in got
    assert (14, "2 -> 3") in got
    assert (15, "- -> +") in got
    assert len(got) == 9


def test_the_return_arrow_is_not_an_operator():
    assert not [w for n, w in _changes(SRC) if n == 12]


def test_a_mutant_rewrites_one_place_only():
    for n, what, text in mutate.mutants(SRC, mutate.code_lines(SRC)):
        before, after = SRC.splitlines(), text.splitlines()
        assert len(before) == len(after)
        assert [i + 1 for i in range(len(before)) if before[i] != after[i]] == [n], what


def test_comparisons_flip_both_ways():
    for a, b in (("<", "<="), (">", ">="), ("==", "!=")):
        assert mutate.swaps(a) == [b] and mutate.swaps(b) == [a]


def test_dead_code_is_equivalent_not_survived(tmp_path):
    src = tmp_path / "m.vy"
    src.write_text("# pragma version 0.4.3\n\n@external\n@pure\ndef g(x: uint256) -> uint256:\n    return x\n")
    base = mutate.bytecode(str(src))
    assert base is not None
    src.write_text(src.read_text() + "\n\n@internal\n@pure\ndef unused(x: uint256) -> uint256:\n    return x + 7\n")
    assert mutate.bytecode(str(src)) == base
    src.write_text(src.read_text().replace("return x\n", "return x + 1\n", 1))
    assert mutate.bytecode(str(src)) not in (None, base)

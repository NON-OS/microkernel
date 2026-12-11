import copy

import pytest

from matrix import ShapeError, add, multiply, shape, transpose


def test_shape_and_transpose():
    m = [[1, 2, 3], [4, 5, 6]]
    assert shape(m) == (2, 3)
    assert transpose(m) == [[1, 4], [2, 5], [3, 6]]
    assert transpose([[7]]) == [[7]]


def test_add():
    assert add([[1, 2], [3, 4]], [[10, 20], [30, 40]]) == [[11, 22], [33, 44]]
    assert add([[1.5]], [[2]]) == [[3.5]]


def test_multiply():
    a = [[1, 2], [3, 4], [5, 6]]
    b = [[1, 0, 2], [0, 1, 3]]
    assert multiply(a, b) == [[1, 2, 8], [3, 4, 18], [5, 6, 28]]
    assert multiply([[1, 2, 3]], [[4], [5], [6]]) == [[32]]


def test_inputs_not_modified():
    a = [[1, 2], [3, 4]]
    b = [[5, 6], [7, 8]]
    a0, b0 = copy.deepcopy(a), copy.deepcopy(b)
    r = add(a, b)
    multiply(a, b)
    t = transpose(a)
    assert a == a0 and b == b0
    r[0][0] = 99
    t[0][0] = 99
    assert a == a0 and b == b0


def test_shape_mismatch_errors():
    assert issubclass(ShapeError, ValueError)
    with pytest.raises(ShapeError):
        add([[1, 2]], [[1], [2]])
    with pytest.raises(ShapeError):
        multiply([[1, 2]], [[1, 2]])


def test_invalid_matrices():
    for bad in ([], [[]], [[1, 2], [3]], [[1], []]):
        with pytest.raises(ShapeError):
            shape(bad)
        with pytest.raises(ShapeError):
            transpose(bad)
    with pytest.raises(ShapeError):
        add([[1, 2], [3]], [[1, 2], [3]])

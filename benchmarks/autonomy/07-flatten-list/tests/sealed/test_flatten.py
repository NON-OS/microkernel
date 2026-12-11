import pytest
from flatten import flatten


def test_already_flat():
    assert flatten([1, 2, 3]) == [1, 2, 3]
    assert flatten([]) == []


def test_nested():
    assert flatten([1, [2, [3, [4]], 5], []]) == [1, 2, 3, 4, 5]
    assert flatten([[[[]]], [["a"]]]) == ["a"]


def test_keeps_non_list_containers():
    assert flatten([(1, 2), "ab", [{"k": 1}, None]]) == [(1, 2), "ab", {"k": 1}, None]


def test_input_not_modified():
    data = [1, [2, [3]]]
    flatten(data)
    assert data == [1, [2, [3]]]


def test_deep_nesting():
    x = [0]
    for i in range(1, 200):
        x = [x, i]
    assert flatten(x) == list(range(200))


@pytest.mark.parametrize("bad", [(1, 2), "abc", None, 5])
def test_not_a_list(bad):
    with pytest.raises(TypeError):
        flatten(bad)

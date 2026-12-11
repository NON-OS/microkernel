import pytest

from graphs import Graph, shortest_path, distances
from graphs.graph import Graph as G2
from graphs.dijkstra import shortest_path as sp2


def build():
    g = Graph()
    g.add_edge("a", "b", 4)
    g.add_edge("a", "c", 1)
    g.add_edge("c", "b", 2)
    g.add_edge("b", "d", 1)
    g.add_edge("c", "d", 6)
    g.add_edge("e", "a", 1)
    return g


def test_graph_basics():
    assert G2 is Graph and sp2 is shortest_path
    g = build()
    assert g.nodes() == {"a", "b", "c", "d", "e"}
    assert g.neighbors("a") == {"b": 4, "c": 1}
    assert g.neighbors("d") == {}
    g.add_edge("a", "b", 9)
    assert g.neighbors("a")["b"] == 4
    g.add_edge("a", "b", 2)
    assert g.neighbors("a")["b"] == 2


def test_negative_weight():
    with pytest.raises(ValueError):
        Graph().add_edge(1, 2, -1)


def test_shortest_path():
    g = build()
    assert shortest_path(g, "a", "d") == (4, ["a", "c", "b", "d"])
    assert shortest_path(g, "e", "b") == (4, ["e", "a", "c", "b"])
    assert shortest_path(g, "c", "c") == (0, ["c"])


def test_unreachable_and_unknown():
    g = build()
    assert shortest_path(g, "d", "a") is None
    with pytest.raises(KeyError):
        shortest_path(g, "zz", "a")
    with pytest.raises(KeyError):
        shortest_path(g, "a", "zz")


def test_distances():
    g = build()
    assert distances(g, "a") == {"a": 0, "c": 1, "b": 3, "d": 4}
    assert distances(g, "d") == {"d": 0}


def test_zero_weight_and_int_nodes():
    g = Graph()
    g.add_edge(1, 2, 0)
    g.add_edge(2, 3, 5)
    g.add_edge(1, 3, 6)
    assert shortest_path(g, 1, 3) == (5, [1, 2, 3])

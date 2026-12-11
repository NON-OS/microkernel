import http.client
import json

import pytest

from notes.server import start_server
from notes.client import NotesClient


@pytest.fixture
def srv():
    port, stop = start_server(0)
    try:
        yield port, NotesClient(f"http://127.0.0.1:{port}")
    finally:
        stop()


def raw(port, method, path, body=None):
    c = http.client.HTTPConnection("127.0.0.1", port, timeout=5)
    c.request(method, path, body=None if body is None else json.dumps(body),
              headers={"Content-Type": "application/json"})
    r = c.getresponse()
    data = r.read()
    c.close()
    return r.status, (json.loads(data) if data else None)


def test_crud_raw(srv):
    port, _ = srv
    st, n = raw(port, "POST", "/notes", {"title": "Groceries", "body": "milk, eggs"})
    assert st == 201 and n == {"id": 1, "title": "Groceries", "body": "milk, eggs", "tags": []}
    assert raw(port, "GET", "/notes/1") == (200, n)
    st, n2 = raw(port, "PUT", "/notes/1", {"tags": ["home"]})
    assert st == 200 and n2 == {"id": 1, "title": "Groceries", "body": "milk, eggs", "tags": ["home"]}
    assert raw(port, "DELETE", "/notes/1") == (204, None)
    assert raw(port, "GET", "/notes/1")[0] == 404
    assert raw(port, "PUT", "/notes/1", {"title": "x"})[0] == 404
    assert raw(port, "DELETE", "/notes/1")[0] == 404


def test_validation_raw(srv):
    port, _ = srv
    for bad in ({"body": "x"}, {"title": "", "body": "x"}, {"title": "t"},
                {"title": "t", "body": "b", "tags": "work"}, {"title": "t", "body": "b", "tags": [1]}):
        assert raw(port, "POST", "/notes", bad)[0] == 400
    raw(port, "POST", "/notes", {"title": "t", "body": "b"})
    assert raw(port, "PUT", "/notes/1", {"title": ""})[0] == 400
    assert raw(port, "GET", "/search")[0] == 400


def test_search_text_case_insensitive(srv):
    port, c = srv
    c.create("Python tips", "use list comprehensions", ["dev"])
    c.create("Shopping", "buy PYTHON book", ["home"])
    c.create("Garden", "water the plants", ["home"])
    assert [n["id"] for n in c.search(q="python")] == [1, 2]
    assert [n["id"] for n in c.search(q="PLANT")] == [3]
    assert c.search(q="nothing-matches") == []
    st, body = raw(port, "GET", "/search?q=the+plants")
    assert st == 200 and [n["id"] for n in body] == [3]


def test_search_by_tag_and_combined(srv):
    _, c = srv
    c.create("a", "alpha", ["x", "y"])
    c.create("b", "beta", ["y"])
    c.create("c", "alphabet", ["z"])
    assert [n["title"] for n in c.search(tag="y")] == ["a", "b"]
    assert [n["title"] for n in c.search(q="alpha", tag="y")] == ["a"]
    assert c.search(tag="Y") == []


def test_client_methods(srv):
    _, c = srv
    n = c.create("Title", "Body", ("t1", "t2"))
    assert n == {"id": 1, "title": "Title", "body": "Body", "tags": ["t1", "t2"]}
    assert c.get(1) == n
    assert c.get(99) is None
    assert c.update(1, body="New body")["body"] == "New body"
    assert c.get(1)["title"] == "Title"
    assert c.update(99, body="x") is None
    assert c.delete(1) is True and c.delete(1) is False
    assert c.create("again", "")["id"] == 2


def test_client_raises_value_error(srv):
    _, c = srv
    with pytest.raises(ValueError):
        c.create("", "body")
    with pytest.raises(ValueError):
        c.search()
    c.create("ok", "ok")
    with pytest.raises(ValueError):
        c.update(1, tags="notalist")

import http.client
import json

import pytest

from todoapi.server import start_server
from todoapi import client


@pytest.fixture
def base():
    s = start_server(0)
    try:
        yield f"http://127.0.0.1:{s.port}", s.port
    finally:
        s.stop()


def raw(port, method, path, body=None):
    c = http.client.HTTPConnection("127.0.0.1", port, timeout=5)
    c.request(method, path, body=None if body is None else json.dumps(body),
              headers={"Content-Type": "application/json"})
    r = c.getresponse()
    data = r.read()
    c.close()
    return r.status, (json.loads(data) if data else None)


def test_create_and_list_raw(base):
    _, port = base
    assert raw(port, "POST", "/todos", {"title": "milk"}) == (201, {"id": 1, "title": "milk", "done": False})
    assert raw(port, "POST", "/todos", {"title": "eggs"})[1]["id"] == 2
    st, body = raw(port, "GET", "/todos")
    assert st == 200
    assert [t["title"] for t in body] == ["milk", "eggs"]


def test_validation_and_404_raw(base):
    _, port = base
    for bad in ({}, {"title": ""}, {"title": "   "}, {"title": 5}):
        st, body = raw(port, "POST", "/todos", bad)
        assert st == 400 and "error" in body
    assert raw(port, "GET", "/todos/99") == (404, {"error": "not found"})
    assert raw(port, "DELETE", "/todos/99")[0] == 404
    assert raw(port, "PATCH", "/todos/99", {"done": True})[0] == 404


def test_patch_and_delete_raw(base):
    _, port = base
    raw(port, "POST", "/todos", {"title": "a"})
    assert raw(port, "PATCH", "/todos/1", {"done": True}) == (200, {"id": 1, "title": "a", "done": True})
    assert raw(port, "GET", "/todos/1")[1]["done"] is True
    assert raw(port, "DELETE", "/todos/1") == (204, None)
    assert raw(port, "GET", "/todos/1")[0] == 404


def test_ids_not_reused(base):
    url, _ = base
    a = client.add(url, "one")
    client.add(url, "two")
    assert client.remove(url, a["id"]) is True
    c = client.add(url, "three")
    assert c["id"] == 3
    assert [t["id"] for t in client.list_todos(url)] == [2, 3]


def test_client_functions(base):
    url, _ = base
    t = client.add(url, "write tests")
    assert t == {"id": 1, "title": "write tests", "done": False}
    assert client.get_todo(url, 1) == t
    assert client.get_todo(url, 42) is None
    assert client.complete(url, 1)["done"] is True
    assert client.complete(url, 42) is None
    assert client.remove(url, 1) is True
    assert client.remove(url, 1) is False
    assert client.list_todos(url) == []


def test_client_add_rejects_blank(base):
    url, _ = base
    with pytest.raises(ValueError):
        client.add(url, "  ")
    assert client.list_todos(url) == []

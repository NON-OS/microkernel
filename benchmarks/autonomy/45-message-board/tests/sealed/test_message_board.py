import http.client
import json

import pytest

from board.server import start_server
from board.client import BoardClient


@pytest.fixture
def srv():
    port, stop = start_server(0)
    try:
        yield port, f"http://127.0.0.1:{port}"
    finally:
        stop()


def raw(port, method, path, body=None):
    c = http.client.HTTPConnection("127.0.0.1", port, timeout=5)
    c.request(method, path, body=None if body is None else json.dumps(body),
              headers={"Content-Type": "application/json"})
    r = c.getresponse()
    data = r.read()
    c.close()
    return r.status, json.loads(data)


def test_post_and_list_raw(srv):
    port, _ = srv
    assert raw(port, "GET", "/messages") == (200, {"messages": [], "last_id": 0})
    assert raw(port, "POST", "/messages", {"author": "ann", "text": "hi"}) == (
        201, {"id": 1, "author": "ann", "text": "hi"})
    raw(port, "POST", "/messages", {"author": "bob", "text": "yo"})
    st, d = raw(port, "GET", "/messages?since=1")
    assert st == 200
    assert d == {"messages": [{"id": 2, "author": "bob", "text": "yo"}], "last_id": 2}
    assert raw(port, "GET", "/messages?since=2")[1] == {"messages": [], "last_id": 2}


def test_validation(srv):
    port, base = srv
    for bad in ({}, {"author": "a"}, {"author": "", "text": "x"}, {"author": "a", "text": 3}):
        assert raw(port, "POST", "/messages", bad)[0] == 400
    assert raw(port, "GET", "/messages?since=abc")[0] == 400
    assert raw(port, "GET", "/messages?since=-1")[0] == 400
    with pytest.raises(ValueError):
        BoardClient(base).post("a", "")


def test_author_filter(srv):
    port, base = srv
    c = BoardClient(base)
    c.post("ann", "1")
    c.post("bob", "2")
    c.post("ann", "3")
    assert [m["text"] for m in c.fetch(author="ann")] == ["1", "3"]
    assert [m["text"] for m in c.fetch(since=1, author="ann")] == ["3"]
    st, d = raw(port, "GET", "/messages?author=zed")
    assert d == {"messages": [], "last_id": 3}


def test_client_post_fetch_text_with_specials(srv):
    _, base = srv
    c = BoardClient(base)
    assert c.post("ann", "hello & goodbye = ünïcode?") == 1
    assert c.post("b o b", "second") == 2
    assert c.fetch() == [
        {"id": 1, "author": "ann", "text": "hello & goodbye = ünïcode?"},
        {"id": 2, "author": "b o b", "text": "second"},
    ]
    assert c.fetch(author="b o b")[0]["id"] == 2


def test_poll_tracks_seen(srv):
    _, base = srv
    writer = BoardClient(base)
    reader = BoardClient(base)
    assert reader.poll() == []
    writer.post("w", "a")
    writer.post("w", "b")
    assert [m["text"] for m in reader.poll()] == ["a", "b"]
    assert reader.poll() == []
    writer.post("w", "c")
    assert [m["text"] for m in reader.poll()] == ["c"]
    other = BoardClient(base)
    assert len(other.poll()) == 3

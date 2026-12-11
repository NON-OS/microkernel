import http.client
import json

import pytest

from shorty.server import start_server
from shorty import client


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
    loc = r.getheader("Location")
    c.close()
    return r.status, loc, (json.loads(data) if data else None)


def test_shorten_and_redirect_raw(srv):
    port, _ = srv
    st, _, body = raw(port, "POST", "/shorten", {"url": "https://example.com/a"})
    assert st == 201 and body == {"code": "1", "url": "https://example.com/a"}
    st, loc, _ = raw(port, "GET", "/1")
    assert st == 302 and loc == "https://example.com/a"
    st, _, body = raw(port, "POST", "/shorten", {"url": "https://example.com/a"})
    assert st == 200 and body["code"] == "1"
    assert raw(port, "POST", "/shorten", {"url": "http://b.org"})[2]["code"] == "2"


def test_invalid_input(srv):
    port, base = srv
    for bad in ({}, {"url": "ftp://x"}, {"url": "example.com"}, {"url": "http://x", "code": "has space"},
                {"url": "http://x", "code": ""}):
        assert raw(port, "POST", "/shorten", bad)[0] == 400
    assert raw(port, "GET", "/nothing")[0] == 404
    assert raw(port, "GET", "/stats/nothing")[0] == 404
    with pytest.raises(ValueError):
        client.shorten(base, "not-a-url")


def test_custom_codes_and_conflict(srv):
    port, base = srv
    assert client.shorten(base, "https://docs.python.org", "py") == "py"
    assert client.shorten(base, "https://docs.python.org", "py") == "py"
    with pytest.raises(client.CodeTakenError):
        client.shorten(base, "https://other.example", "py")
    assert raw(port, "POST", "/shorten", {"url": "https://other.example", "code": "py"})[0] == 409


def test_auto_codes_skip_taken(srv):
    _, base = srv
    client.shorten(base, "https://one.example", "2")
    assert client.shorten(base, "https://a.example") == "1"
    assert client.shorten(base, "https://b.example") == "3"


def test_resolve_and_stats(srv):
    _, base = srv
    code = client.shorten(base, "https://example.com/page?x=1")
    assert client.stats(base, code) == {"code": code, "url": "https://example.com/page?x=1", "hits": 0}
    assert client.resolve(base, code) == "https://example.com/page?x=1"
    assert client.resolve(base, code) == "https://example.com/page?x=1"
    assert client.stats(base, code)["hits"] == 2
    assert client.resolve(base, "zzz") is None
    assert client.stats(base, "zzz") is None

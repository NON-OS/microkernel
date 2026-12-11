import http.client
import json

import pytest

from kvstore.server import start_server
from kvstore.client import KVClient


@pytest.fixture
def srv():
    port, stop = start_server(0)
    try:
        yield port
    finally:
        stop()


def raw(port, method, path, body=None):
    c = http.client.HTTPConnection("127.0.0.1", port, timeout=5)
    c.request(method, path, body=body, headers={"Content-Type": "application/json"})
    r = c.getresponse()
    data = r.read()
    c.close()
    return r.status, (json.loads(data) if data else None)


def test_put_get_raw(srv):
    assert isinstance(srv, int) and srv > 0
    st, body = raw(srv, "PUT", "/kv/color", json.dumps({"value": "blue"}))
    assert st == 200 and body == {"key": "color", "value": "blue"}
    st, body = raw(srv, "GET", "/kv/color")
    assert st == 200 and body == {"key": "color", "value": "blue"}


def test_missing_and_bad_body(srv):
    st, body = raw(srv, "GET", "/kv/nope")
    assert st == 404 and body == {"error": "not found"}
    st, body = raw(srv, "PUT", "/kv/x", "not json")
    assert st == 400 and "error" in body
    st, body = raw(srv, "PUT", "/kv/x", json.dumps({"val": 1}))
    assert st == 400
    st, _ = raw(srv, "DELETE", "/kv/nope")
    assert st == 404


def test_delete_and_list_raw(srv):
    raw(srv, "PUT", "/kv/b", json.dumps({"value": 2}))
    raw(srv, "PUT", "/kv/a", json.dumps({"value": 1}))
    assert raw(srv, "GET", "/kv") == (200, {"keys": ["a", "b"]})
    assert raw(srv, "DELETE", "/kv/a") == (204, None)
    assert raw(srv, "GET", "/kv") == (200, {"keys": ["b"]})


def test_client_roundtrip_json_values(srv):
    c = KVClient(f"http://127.0.0.1:{srv}")
    c.put("cfg", {"n": [1, 2, 3], "ok": True})
    c.put("zero", 0)
    c.put("none", None)
    assert c.get("cfg") == {"n": [1, 2, 3], "ok": True}
    assert c.get("zero") == 0
    assert c.get("none") is None
    c.put("zero", "overwritten")
    assert c.get("zero") == "overwritten"


def test_client_errors_and_keys(srv):
    c = KVClient(f"http://127.0.0.1:{srv}")
    with pytest.raises(KeyError):
        c.get("missing")
    assert c.keys() == []
    c.put("k2", 1)
    c.put("k1", 1)
    assert c.keys() == ["k1", "k2"]
    assert c.delete("k1") is True
    assert c.delete("k1") is False
    assert c.keys() == ["k2"]


def test_two_servers_independent():
    p1, s1 = start_server(0)
    p2, s2 = start_server(0)
    try:
        assert p1 != p2
        KVClient(f"http://127.0.0.1:{p1}").put("only", 1)
        with pytest.raises(KeyError):
            KVClient(f"http://127.0.0.1:{p2}").get("only")
    finally:
        s1()
        s2()

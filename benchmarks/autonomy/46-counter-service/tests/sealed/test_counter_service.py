import http.client
import json
import threading

import pytest

from counters.server import start_server
from counters import client


@pytest.fixture
def srv():
    port, stop = start_server(0)
    try:
        yield port, f"http://127.0.0.1:{port}"
    finally:
        stop()


def raw(port, method, path, body=None):
    c = http.client.HTTPConnection("127.0.0.1", port, timeout=5)
    c.request(method, path, body=body, headers={"Content-Type": "application/json"})
    r = c.getresponse()
    data = r.read()
    c.close()
    return r.status, json.loads(data)


def test_incr_default_and_by_raw(srv):
    port, _ = srv
    assert raw(port, "POST", "/counters/hits/incr") == (200, {"name": "hits", "value": 1})
    assert raw(port, "POST", "/counters/hits/incr", json.dumps({"by": 5})) == (200, {"name": "hits", "value": 6})
    assert raw(port, "POST", "/counters/hits/incr", json.dumps({"by": -10})) == (200, {"name": "hits", "value": -4})
    assert raw(port, "GET", "/counters/hits") == (200, {"name": "hits", "value": -4})


def test_errors(srv):
    port, base = srv
    assert raw(port, "GET", "/counters/never")[0] == 404
    for bad in ({"by": "2"}, {"by": 1.5}, {"by": True}):
        assert raw(port, "POST", "/counters/x/incr", json.dumps(bad))[0] == 400
    assert raw(port, "POST", "/counters/Bad-Name/incr")[0] == 404
    assert raw(port, "GET", "/counters/x")[0] == 404
    with pytest.raises(ValueError):
        client.incr(base, "x", by="3")


def test_reset_and_list(srv):
    port, base = srv
    client.incr(base, "a", 3)
    client.incr(base, "b")
    client.reset(base, "a")
    client.reset(base, "fresh")
    assert client.all_counters(base) == {"a": 0, "b": 1, "fresh": 0}
    assert raw(port, "POST", "/counters/b/reset") == (200, {"name": "b", "value": 0})


def test_client_get(srv):
    _, base = srv
    assert client.get(base, "visits") is None
    assert client.incr(base, "visits") == 1
    assert client.incr(base, "visits", 10) == 11
    assert client.get(base, "visits") == 11


def test_concurrent_increments(srv):
    _, base = srv
    errors = []

    def worker():
        try:
            for _ in range(20):
                client.incr(base, "shared")
        except Exception as e:  # pragma: no cover
            errors.append(e)

    ts = [threading.Thread(target=worker) for _ in range(8)]
    for t in ts:
        t.start()
    for t in ts:
        t.join()
    assert errors == []
    assert client.get(base, "shared") == 160

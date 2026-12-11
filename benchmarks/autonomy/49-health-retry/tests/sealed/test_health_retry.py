import http.client
import json
import socket
import time

import pytest

from healthcheck.server import start_server
from healthcheck import client


def raw(port, method, path, body=None):
    c = http.client.HTTPConnection("127.0.0.1", port, timeout=5)
    c.request(method, path, body=None if body is None else json.dumps(body),
              headers={"Content-Type": "application/json"})
    r = c.getresponse()
    data = r.read()
    c.close()
    return r.status, json.loads(data)


@pytest.fixture
def server():
    started = []

    def make(fail_first=0):
        port, stop = start_server(0, fail_first=fail_first)
        started.append(stop)
        return port

    yield make
    for stop in started:
        stop()


@pytest.fixture
def sleeps(monkeypatch):
    calls = []
    monkeypatch.setattr(time, "sleep", lambda s: calls.append(s))
    return calls


def free_port():
    s = socket.socket()
    s.bind(("127.0.0.1", 0))
    p = s.getsockname()[1]
    s.close()
    return p


def test_server_fail_first_raw(server):
    port = server(fail_first=2)
    assert raw(port, "GET", "/health") == (503, {"status": "starting"})
    assert raw(port, "GET", "/health") == (503, {"status": "starting"})
    assert raw(port, "GET", "/health") == (200, {"status": "ok"})
    assert raw(port, "GET", "/stats") == (200, {"health_requests": 3})


def test_fail_endpoint(server):
    port = server()
    assert raw(port, "POST", "/fail", {"count": 1}) == (200, {"remaining": 1})
    assert raw(port, "GET", "/health")[0] == 503
    assert raw(port, "GET", "/health")[0] == 200
    for bad in ({"count": -1}, {"count": "2"}, {}):
        assert raw(port, "POST", "/fail", bad)[0] == 400


def test_probe(server):
    port = server(fail_first=1)
    base = f"http://127.0.0.1:{port}"
    assert client.probe(base) == 503
    assert client.probe(base) == 200
    assert client.probe(f"http://127.0.0.1:{free_port()}") is None


def test_check_health_retries_until_ok(server, sleeps):
    port = server(fail_first=3)
    base = f"http://127.0.0.1:{port}"
    assert client.check_health(base, retries=3, delay=0.25) is True
    assert sleeps == [0.25, 0.25, 0.25]
    assert raw(port, "GET", "/stats")[1] == {"health_requests": 4}


def test_check_health_gives_up(server, sleeps):
    port = server(fail_first=10)
    base = f"http://127.0.0.1:{port}"
    assert client.check_health(base, retries=2, delay=1.5) is False
    assert sleeps == [1.5, 1.5]
    assert raw(port, "GET", "/stats")[1] == {"health_requests": 3}


def test_check_health_defaults_and_unreachable(server, sleeps):
    port = server()
    base = f"http://127.0.0.1:{port}"
    assert client.check_health(base) is True
    assert sleeps == []
    raw(port, "POST", "/fail", {"count": 1})
    assert client.check_health(base) is False
    assert client.check_health(f"http://127.0.0.1:{free_port()}", retries=1, delay=0.5) is False
    assert sleeps == [0.5]

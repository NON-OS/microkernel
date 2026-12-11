import socket
import time

import pytest

from pubsub.server import start_server
from pubsub.client import PubSubClient


@pytest.fixture
def port():
    p, stop = start_server(0)
    try:
        yield p
    finally:
        stop()


@pytest.fixture
def clients(port):
    made = []

    def make():
        c = PubSubClient("127.0.0.1", port)
        made.append(c)
        return c

    yield make
    for c in made:
        c.close()


class Raw:
    def __init__(self, port):
        self.s = socket.create_connection(("127.0.0.1", port), timeout=5)
        self.f = self.s.makefile("rb")

    def send(self, line):
        self.s.sendall((line + "\n").encode())

    def line(self):
        return self.f.readline().decode()

    def close(self):
        self.f.close()
        self.s.close()


def test_raw_protocol(port):
    a, b = Raw(port), Raw(port)
    try:
        a.send("SUB news")
        assert a.line() == "OK\n"
        b.send("PUB news hello there world")
        assert b.line() == "OK 1\n"
        assert a.line() == "MSG news hello there world\n"
        b.send("PUB sports goal")
        assert b.line() == "OK 0\n"
        b.send("JUMP")
        assert b.line().startswith("ERR")
        b.send("PUB onlytopic")
        assert b.line().startswith("ERR")
        b.send("SUB")
        assert b.line().startswith("ERR")
    finally:
        a.close()
        b.close()


def test_publisher_subscribed_gets_msg_before_ok(port):
    a = Raw(port)
    try:
        a.send("SUB echo")
        assert a.line() == "OK\n"
        a.send("PUB echo me too")
        assert a.line() == "MSG echo me too\n"
        assert a.line() == "OK 1\n"
    finally:
        a.close()


def test_client_fanout(clients):
    s1, s2, s3, pub = clients(), clients(), clients(), clients()
    s1.subscribe("t")
    s2.subscribe("t")
    s3.subscribe("other")
    assert pub.publish("t", "first message") == 2
    assert pub.publish("t", "second") == 2
    for s in (s1, s2):
        assert s.get_message() == ("t", "first message")
        assert s.get_message() == ("t", "second")
    assert s3.get_message(timeout=0.2) is None
    assert pub.get_message(timeout=0.2) is None


def test_unsubscribe(clients):
    s, pub = clients(), clients()
    s.subscribe("a")
    s.subscribe("b")
    s.unsubscribe("a")
    assert pub.publish("a", "x") == 0
    assert pub.publish("b", "y") == 1
    assert s.get_message() == ("b", "y")
    assert s.get_message(timeout=0.2) is None


def test_self_delivery_and_errors(clients):
    c = clients()
    c.subscribe("loop")
    assert c.publish("loop", "hi") == 1
    assert c.publish("loop", "again") == 1
    assert c.get_message() == ("loop", "hi")
    assert c.get_message() == ("loop", "again")
    with pytest.raises(ValueError):
        c.subscribe("two words")


def test_disconnected_subscriber_is_dropped(port, clients):
    pub = clients()
    r = Raw(port)
    r.send("SUB gone")
    assert r.line() == "OK\n"
    r.close()
    # the server must keep serving; the closed subscriber eventually stops counting
    counts = []
    for _ in range(50):
        counts.append(pub.publish("gone", "ping"))
        if counts[-1] == 0:
            break
        time.sleep(0.02)
    assert counts[-1] == 0
    assert pub.publish("other", "still alive") == 0

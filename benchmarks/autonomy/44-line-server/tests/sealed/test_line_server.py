import socket

import pytest

from linesrv.server import start_server
from linesrv.client import LineClient


@pytest.fixture
def port():
    p, stop = start_server(0)
    try:
        yield p
    finally:
        stop()


def raw_exchange(port, payload, nlines):
    s = socket.create_connection(("127.0.0.1", port), timeout=5)
    f = s.makefile("rb")
    try:
        s.sendall(payload)
        return [f.readline().decode("utf-8") for _ in range(nlines)]
    finally:
        f.close()
        s.close()


def test_commands_via_client(port):
    with LineClient("127.0.0.1", port) as c:
        assert c.request("ECHO hello  world") == "hello  world"
        assert c.request("UPPER héllo") == "HÉLLO"
        assert c.request("REV abc def") == "fed cba"
        assert c.request("COUNT  one two   three ") == "3"
        assert c.request("COUNT ") == "0"
        assert c.request("ECHO ") == ""


def test_unknown_commands(port):
    with LineClient("127.0.0.1", port) as c:
        assert c.request("SHOUT hi") == "ERR unknown command"
        assert c.request("echo lowercase") == "ERR unknown command"
        assert c.request("") == "ERR unknown command"
        assert c.request("UPPER still works") == "STILL WORKS"


def test_pipelined_lines_in_one_packet(port):
    out = raw_exchange(port, b"ECHO a\nREV xyz\r\nUPPER q\n", 3)
    assert out == ["a\n", "zyx\n", "Q\n"]


def test_quit_closes_connection(port):
    s = socket.create_connection(("127.0.0.1", port), timeout=5)
    f = s.makefile("rb")
    try:
        s.sendall(b"QUIT\n")
        assert f.readline() == b"BYE\n"
        assert f.readline() == b""
    finally:
        f.close()
        s.close()


def test_concurrent_clients(port):
    a = LineClient("127.0.0.1", port)
    b = LineClient("127.0.0.1", port)
    try:
        assert a.request("ECHO from a") == "from a"
        assert b.request("ECHO from b") == "from b"
        assert a.request("REV ab") == "ba"
    finally:
        a.close()
        b.close()

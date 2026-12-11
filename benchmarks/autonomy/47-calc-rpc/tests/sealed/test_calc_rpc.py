import json
import socket

import pytest

from calcrpc.server import start_server
from calcrpc.client import CalcClient, RPCError


@pytest.fixture
def port():
    p, stop = start_server(0)
    try:
        yield p
    finally:
        stop()


class Raw:
    def __init__(self, port):
        self.s = socket.create_connection(("127.0.0.1", port), timeout=5)
        self.f = self.s.makefile("rb")

    def send(self, text):
        self.s.sendall(text.encode())

    def recv(self):
        return json.loads(self.f.readline())

    def close(self):
        self.f.close()
        self.s.close()


def test_raw_protocol(port):
    r = Raw(port)
    try:
        r.send(json.dumps({"id": 7, "method": "add", "params": [2, 3]}) + "\n")
        assert r.recv() == {"id": 7, "result": 5}
        r.send(json.dumps({"id": "x", "method": "div", "params": [7, 2]}) + "\n")
        assert r.recv() == {"id": "x", "result": 3.5}
    finally:
        r.close()


def test_raw_errors(port):
    r = Raw(port)
    try:
        r.send("this is not json\n")
        assert r.recv()["error"]["code"] == -32700
        r.send("[1, 2]\n")
        resp = r.recv()
        assert resp["id"] is None and resp["error"]["code"] == -32700
        r.send(json.dumps({"id": 1, "method": "pow", "params": [2, 3]}) + "\n")
        assert r.recv()["error"]["code"] == -32601
        r.send(json.dumps({"id": 2, "method": "div", "params": [1, 0]}) + "\n")
        resp = r.recv()
        assert resp["id"] == 2 and resp["error"]["code"] == 1
        assert isinstance(resp["error"]["message"], str)
    finally:
        r.close()


def test_pipelined_requests_answered_in_order(port):
    r = Raw(port)
    try:
        batch = "".join(json.dumps({"id": i, "method": "mul", "params": [i, 10]}) + "\n" for i in range(1, 6))
        r.send(batch)
        assert [r.recv() for _ in range(5)] == [{"id": i, "result": i * 10} for i in range(1, 6)]
    finally:
        r.close()


def test_client_calls(port):
    with CalcClient("127.0.0.1", port) as c:
        assert c.call("add", 1, 2) == 3
        assert c.call("sub", 1, 2.5) == -1.5
        assert c.call("mul", -3, 4) == -12
        assert c.call("div", 9, 3) == 3
        assert c.call("sum", 1, 2, 3, 4) == 10
        assert c.call("sum") == 0


def test_client_errors_and_recovery(port):
    with CalcClient("127.0.0.1", port) as c:
        with pytest.raises(RPCError) as e:
            c.call("div", 5, 0)
        assert e.value.code == 1
        with pytest.raises(RPCError) as e:
            c.call("add", 1)
        assert e.value.code == -32602
        with pytest.raises(RPCError) as e:
            c.call("add", 1, "2")
        assert e.value.code == -32602
        with pytest.raises(RPCError) as e:
            c.call("mul", True, 2)
        assert e.value.code == -32602
        with pytest.raises(RPCError) as e:
            c.call("sqrt", 4)
        assert e.value.code == -32601 and isinstance(e.value.message, str)
        assert c.call("add", 20, 22) == 42


def test_client_ids_sequential(port):
    srv_sock = socket.socket()
    srv_sock.bind(("127.0.0.1", 0))
    srv_sock.listen(1)
    fake_port = srv_sock.getsockname()[1]
    try:
        c = CalcClient("127.0.0.1", fake_port)
        conn, _ = srv_sock.accept()
        conn.settimeout(5)
        f = conn.makefile("rb")
        seen = []
        import threading

        def serve():
            for _ in range(2):
                req = json.loads(f.readline())
                seen.append(req)
                conn.sendall((json.dumps({"id": req["id"], "result": 0}) + "\n").encode())

        t = threading.Thread(target=serve)
        t.start()
        c.call("add", 1, 1)
        c.call("sum", 5)
        t.join(5)
        c.close()
        f.close()
        conn.close()
        assert [q["id"] for q in seen] == [1, 2]
        assert seen[0]["method"] == "add" and seen[0]["params"] == [1, 1]
        assert seen[1]["params"] == [5]
    finally:
        srv_sock.close()

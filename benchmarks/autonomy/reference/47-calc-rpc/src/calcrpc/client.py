import json
import socket


class RPCError(Exception):
    def __init__(self, code, message):
        super().__init__(f"{code}: {message}")
        self.code = code
        self.message = message


class CalcClient:
    def __init__(self, host, port):
        self._sock = socket.create_connection((host, port), timeout=10)
        self._r = self._sock.makefile("rb")
        self._next = 1

    def call(self, method, *params):
        rid = self._next
        self._next += 1
        msg = {"id": rid, "method": method, "params": list(params)}
        self._sock.sendall((json.dumps(msg) + "\n").encode())
        line = self._r.readline()
        if not line:
            raise ConnectionError("closed")
        resp = json.loads(line)
        if "error" in resp:
            raise RPCError(resp["error"]["code"], resp["error"]["message"])
        return resp["result"]

    def close(self):
        self._r.close()
        self._sock.close()

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.close()

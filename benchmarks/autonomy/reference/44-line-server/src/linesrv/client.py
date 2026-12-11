import socket


class LineClient:
    def __init__(self, host, port):
        self._sock = socket.create_connection((host, port), timeout=10)
        self._r = self._sock.makefile("rb")

    def request(self, line):
        self._sock.sendall((line + "\n").encode("utf-8"))
        resp = self._r.readline()
        if not resp:
            raise ConnectionError("connection closed")
        return resp.decode("utf-8").rstrip("\n")

    def close(self):
        try:
            self._r.close()
        finally:
            self._sock.close()

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.close()

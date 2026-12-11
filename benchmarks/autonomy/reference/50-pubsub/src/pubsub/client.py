import queue
import socket
import threading


class PubSubClient:
    def __init__(self, host, port):
        self._sock = socket.create_connection((host, port), timeout=10)
        self._sock.settimeout(None)
        self._r = self._sock.makefile("rb")
        self._msgs = queue.Queue()
        self._replies = queue.Queue()
        self._lock = threading.Lock()
        self._t = threading.Thread(target=self._reader, daemon=True)
        self._t.start()

    def _reader(self):
        try:
            for raw in self._r:
                line = raw.decode("utf-8").rstrip("\n")
                if line.startswith("MSG "):
                    topic, _, msg = line[4:].partition(" ")
                    self._msgs.put((topic, msg))
                else:
                    self._replies.put(line)
        except (OSError, ValueError):
            pass
        self._replies.put(None)

    def _cmd(self, line):
        with self._lock:
            self._sock.sendall((line + "\n").encode("utf-8"))
            reply = self._replies.get(timeout=10)
        if reply is None:
            raise ConnectionError("connection closed")
        if reply.startswith("ERR"):
            raise ValueError(reply)
        return reply

    def subscribe(self, topic):
        self._cmd(f"SUB {topic}")

    def unsubscribe(self, topic):
        self._cmd(f"UNSUB {topic}")

    def publish(self, topic, message):
        return int(self._cmd(f"PUB {topic} {message}").split()[1])

    def get_message(self, timeout=2.0):
        try:
            return self._msgs.get(timeout=timeout)
        except queue.Empty:
            return None

    def close(self):
        try:
            self._sock.shutdown(socket.SHUT_RDWR)
        except OSError:
            pass
        self._sock.close()
        self._t.join(2)

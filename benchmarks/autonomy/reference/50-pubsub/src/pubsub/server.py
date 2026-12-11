import socketserver
import threading


class _Conn:
    def __init__(self, wfile):
        self.wfile = wfile
        self.lock = threading.Lock()

    def send(self, line):
        with self.lock:
            try:
                self.wfile.write((line + "\n").encode("utf-8"))
                self.wfile.flush()
            except OSError:
                pass


class _Server(socketserver.ThreadingTCPServer):
    daemon_threads = True
    allow_reuse_address = True

    def __init__(self, addr, handler):
        super().__init__(addr, handler)
        self.subs = {}  # topic -> set of _Conn
        self.subs_lock = threading.Lock()


class _Handler(socketserver.StreamRequestHandler):
    def handle(self):
        conn = _Conn(self.wfile)
        srv = self.server
        try:
            for raw in self.rfile:
                line = raw.decode("utf-8", "replace").rstrip("\n").rstrip("\r")
                cmd, _, rest = line.partition(" ")
                if cmd in ("SUB", "UNSUB"):
                    if not rest or " " in rest:
                        conn.send("ERR bad topic")
                        continue
                    with srv.subs_lock:
                        if cmd == "SUB":
                            srv.subs.setdefault(rest, set()).add(conn)
                        else:
                            srv.subs.get(rest, set()).discard(conn)
                    conn.send("OK")
                elif cmd == "PUB":
                    topic, sep, msg = rest.partition(" ")
                    if not topic or not sep:
                        conn.send("ERR usage: PUB <topic> <message>")
                        continue
                    with srv.subs_lock:
                        targets = list(srv.subs.get(topic, ()))
                    for t in targets:
                        t.send(f"MSG {topic} {msg}")
                    conn.send(f"OK {len(targets)}")
                else:
                    conn.send("ERR unknown command")
        finally:
            with srv.subs_lock:
                for s in srv.subs.values():
                    s.discard(conn)


def start_server(port=0):
    srv = _Server(("127.0.0.1", port), _Handler)
    threading.Thread(target=srv.serve_forever, daemon=True).start()

    def stop():
        srv.shutdown()
        srv.server_close()

    return srv.server_address[1], stop

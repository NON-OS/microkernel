import json
import threading
import urllib.parse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


def start_server(port=0):
    msgs = []
    lock = threading.Lock()

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *a):
            pass

        def _send(self, code, obj):
            body = json.dumps(obj).encode()
            self.send_response(code)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_POST(self):
            if self.path != "/messages":
                return self._send(404, {"error": "not found"})
            n = int(self.headers.get("Content-Length") or 0)
            try:
                d = json.loads(self.rfile.read(n) or b"null")
            except ValueError:
                d = None
            if not isinstance(d, dict) or not all(isinstance(d.get(k), str) and d.get(k) for k in ("author", "text")):
                return self._send(400, {"error": "author and text required"})
            with lock:
                m = {"id": len(msgs) + 1, "author": d["author"], "text": d["text"]}
                msgs.append(m)
            self._send(201, m)

        def do_GET(self):
            u = urllib.parse.urlsplit(self.path)
            if u.path != "/messages":
                return self._send(404, {"error": "not found"})
            q = urllib.parse.parse_qs(u.query)
            try:
                since = int(q.get("since", ["0"])[0])
                if since < 0:
                    raise ValueError
            except ValueError:
                return self._send(400, {"error": "bad since"})
            author = q.get("author", [None])[0]
            with lock:
                out = [m for m in msgs if m["id"] > since and (author is None or m["author"] == author)]
                last = len(msgs)
            self._send(200, {"messages": out, "last_id": last})

    srv = ThreadingHTTPServer(("127.0.0.1", port), Handler)
    srv.daemon_threads = True
    threading.Thread(target=srv.serve_forever, daemon=True).start()

    def stop():
        srv.shutdown()
        srv.server_close()

    return srv.server_address[1], stop

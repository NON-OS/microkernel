import json
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


def start_server(port=0, fail_first=0):
    state = {"remaining": fail_first, "hits": 0}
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

        def do_GET(self):
            if self.path == "/health":
                with lock:
                    state["hits"] += 1
                    if state["remaining"] > 0:
                        state["remaining"] -= 1
                        failing = True
                    else:
                        failing = False
                if failing:
                    return self._send(503, {"status": "starting"})
                return self._send(200, {"status": "ok"})
            if self.path == "/stats":
                with lock:
                    return self._send(200, {"health_requests": state["hits"]})
            self._send(404, {"error": "not found"})

        def do_POST(self):
            n = int(self.headers.get("Content-Length") or 0)
            raw = self.rfile.read(n)
            if self.path != "/fail":
                return self._send(404, {"error": "not found"})
            try:
                d = json.loads(raw or b"null")
            except ValueError:
                d = None
            c = d.get("count") if isinstance(d, dict) else None
            if not isinstance(c, int) or isinstance(c, bool) or c < 0:
                return self._send(400, {"error": "count must be a non-negative integer"})
            with lock:
                state["remaining"] = c
            self._send(200, {"remaining": c})

    srv = ThreadingHTTPServer(("127.0.0.1", port), Handler)
    srv.daemon_threads = True
    threading.Thread(target=srv.serve_forever, daemon=True).start()

    def stop():
        srv.shutdown()
        srv.server_close()

    return srv.server_address[1], stop

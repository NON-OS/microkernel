import json
import re
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


def start_server(port=0):
    vals = {}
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
            m = re.fullmatch(r"/counters/([a-z0-9_]+)/(incr|reset)", self.path)
            n = int(self.headers.get("Content-Length") or 0)
            raw = self.rfile.read(n)
            if not m:
                return self._send(404, {"error": "not found"})
            name, op = m.groups()
            if op == "reset":
                with lock:
                    vals[name] = 0
                return self._send(200, {"name": name, "value": 0})
            by = 1
            if raw.strip():
                try:
                    d = json.loads(raw)
                except ValueError:
                    return self._send(400, {"error": "bad json"})
                if not isinstance(d, dict):
                    return self._send(400, {"error": "bad body"})
                by = d.get("by", 1)
                if not isinstance(by, int) or isinstance(by, bool):
                    return self._send(400, {"error": "by must be an integer"})
            with lock:
                vals[name] = vals.get(name, 0) + by
                v = vals[name]
            self._send(200, {"name": name, "value": v})

        def do_GET(self):
            if self.path == "/counters":
                with lock:
                    return self._send(200, {"counters": dict(vals)})
            m = re.fullmatch(r"/counters/([a-z0-9_]+)", self.path)
            with lock:
                if not m or m.group(1) not in vals:
                    return self._send(404, {"error": "not found"})
                return self._send(200, {"name": m.group(1), "value": vals[m.group(1)]})

    srv = ThreadingHTTPServer(("127.0.0.1", port), Handler)
    srv.daemon_threads = True
    threading.Thread(target=srv.serve_forever, daemon=True).start()

    def stop():
        srv.shutdown()
        srv.server_close()

    return srv.server_address[1], stop

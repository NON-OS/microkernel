import json
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


def start_server(port=0):
    store = {}
    lock = threading.Lock()

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *a):
            pass

        def _send(self, code, obj=None):
            body = b"" if obj is None else json.dumps(obj).encode()
            self.send_response(code)
            if obj is not None:
                self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def _key(self):
            if self.path.startswith("/kv/") and len(self.path) > 4:
                return self.path[4:]
            return None

        def do_GET(self):
            if self.path == "/kv":
                with lock:
                    return self._send(200, {"keys": sorted(store)})
            k = self._key()
            if k is None:
                return self._send(404, {"error": "not found"})
            with lock:
                if k not in store:
                    return self._send(404, {"error": "not found"})
                return self._send(200, {"key": k, "value": store[k]})

        def do_PUT(self):
            k = self._key()
            if k is None:
                return self._send(404, {"error": "not found"})
            n = int(self.headers.get("Content-Length") or 0)
            try:
                data = json.loads(self.rfile.read(n) or b"null")
            except ValueError:
                data = None
            if not isinstance(data, dict) or "value" not in data:
                return self._send(400, {"error": "body must be an object with 'value'"})
            with lock:
                store[k] = data["value"]
            self._send(200, {"key": k, "value": data["value"]})

        def do_DELETE(self):
            k = self._key()
            with lock:
                if k is None or k not in store:
                    return self._send(404, {"error": "not found"})
                del store[k]
            self._send(204)

    srv = ThreadingHTTPServer(("127.0.0.1", port), Handler)
    srv.daemon_threads = True
    t = threading.Thread(target=srv.serve_forever, daemon=True)
    t.start()

    def stop():
        srv.shutdown()
        srv.server_close()

    return srv.server_address[1], stop

import json
import re
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


class _Running:
    def __init__(self, srv):
        self._srv = srv
        self.port = srv.server_address[1]

    def stop(self):
        self._srv.shutdown()
        self._srv.server_close()


def start_server(port=0):
    todos = {}
    state = {"next": 1}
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

        def _body(self):
            n = int(self.headers.get("Content-Length") or 0)
            try:
                return json.loads(self.rfile.read(n) or b"null")
            except ValueError:
                return None

        def _id(self):
            m = re.fullmatch(r"/todos/(\d+)", self.path)
            return int(m.group(1)) if m else None

        def do_POST(self):
            if self.path != "/todos":
                return self._send(404, {"error": "not found"})
            d = self._body()
            t = d.get("title") if isinstance(d, dict) else None
            if not isinstance(t, str) or not t.strip():
                return self._send(400, {"error": "title required"})
            with lock:
                todo = {"id": state["next"], "title": t, "done": False}
                todos[todo["id"]] = todo
                state["next"] += 1
            self._send(201, todo)

        def do_GET(self):
            if self.path == "/todos":
                with lock:
                    return self._send(200, [todos[k] for k in sorted(todos)])
            i = self._id()
            with lock:
                if i not in todos:
                    return self._send(404, {"error": "not found"})
                return self._send(200, todos[i])

        def do_PATCH(self):
            i = self._id()
            d = self._body()
            with lock:
                if i not in todos:
                    return self._send(404, {"error": "not found"})
                if not isinstance(d, dict) or not isinstance(d.get("done"), bool):
                    return self._send(400, {"error": "done must be a boolean"})
                todos[i]["done"] = d["done"]
                return self._send(200, todos[i])

        def do_DELETE(self):
            i = self._id()
            with lock:
                if i not in todos:
                    return self._send(404, {"error": "not found"})
                del todos[i]
            self._send(204)

    srv = ThreadingHTTPServer(("127.0.0.1", port), Handler)
    srv.daemon_threads = True
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    return _Running(srv)

import json
import re
import threading
import urllib.parse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


def _validate(d, partial):
    if not isinstance(d, dict):
        return "body must be an object"
    if not partial or "title" in d:
        if not isinstance(d.get("title"), str) or not d.get("title"):
            return "title required"
    if not partial or "body" in d:
        if not isinstance(d.get("body"), str):
            return "body must be a string"
    if "tags" in d:
        t = d["tags"]
        if not isinstance(t, list) or not all(isinstance(x, str) for x in t):
            return "tags must be a list of strings"
    return None


def start_server(port=0):
    notes = {}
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
            m = re.fullmatch(r"/notes/(\d+)", self.path)
            return int(m.group(1)) if m else None

        def do_POST(self):
            if self.path != "/notes":
                return self._send(404, {"error": "not found"})
            d = self._body()
            e = _validate(d, False)
            if e:
                return self._send(400, {"error": e})
            with lock:
                n = {"id": state["next"], "title": d["title"], "body": d["body"], "tags": list(d.get("tags", []))}
                notes[n["id"]] = n
                state["next"] += 1
            self._send(201, n)

        def do_GET(self):
            u = urllib.parse.urlsplit(self.path)
            if u.path == "/search":
                qs = urllib.parse.parse_qs(u.query)
                q = qs.get("q", [None])[0]
                tag = qs.get("tag", [None])[0]
                if q is None and tag is None:
                    return self._send(400, {"error": "q or tag required"})
                with lock:
                    out = []
                    for i in sorted(notes):
                        n = notes[i]
                        if q is not None and q.lower() not in n["title"].lower() and q.lower() not in n["body"].lower():
                            continue
                        if tag is not None and tag not in n["tags"]:
                            continue
                        out.append(n)
                return self._send(200, out)
            i = self._id()
            with lock:
                if i not in notes:
                    return self._send(404, {"error": "not found"})
                return self._send(200, notes[i])

        def do_PUT(self):
            i = self._id()
            d = self._body()
            with lock:
                if i not in notes:
                    return self._send(404, {"error": "not found"})
                e = _validate(d, True)
                if e:
                    return self._send(400, {"error": e})
                for k in ("title", "body", "tags"):
                    if k in d:
                        notes[i][k] = d[k]
                return self._send(200, notes[i])

        def do_DELETE(self):
            i = self._id()
            with lock:
                if i not in notes:
                    return self._send(404, {"error": "not found"})
                del notes[i]
            self._send(204)

    srv = ThreadingHTTPServer(("127.0.0.1", port), Handler)
    srv.daemon_threads = True
    threading.Thread(target=srv.serve_forever, daemon=True).start()

    def stop():
        srv.shutdown()
        srv.server_close()

    return srv.server_address[1], stop

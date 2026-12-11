import json
import re
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

CODE_RE = re.compile(r"[A-Za-z0-9_-]{1,32}")


def start_server(port=0):
    links = {}      # code -> {"url", "hits"}
    by_url = {}     # url -> first code
    state = {"n": 0}
    lock = threading.Lock()

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *a):
            pass

        def _send(self, code, obj=None, headers=()):
            body = b"" if obj is None else json.dumps(obj).encode()
            self.send_response(code)
            for k, v in headers:
                self.send_header(k, v)
            if obj is not None:
                self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_POST(self):
            if self.path != "/shorten":
                return self._send(404, {"error": "not found"})
            n = int(self.headers.get("Content-Length") or 0)
            try:
                d = json.loads(self.rfile.read(n) or b"null")
            except ValueError:
                d = None
            if not isinstance(d, dict):
                return self._send(400, {"error": "bad body"})
            url, code = d.get("url"), d.get("code")
            if not isinstance(url, str) or not url.startswith(("http://", "https://")):
                return self._send(400, {"error": "bad url"})
            if code is not None and (not isinstance(code, str) or not CODE_RE.fullmatch(code)):
                return self._send(400, {"error": "bad code"})
            with lock:
                if code is None:
                    if url in by_url:
                        return self._send(200, {"code": by_url[url], "url": url})
                    while True:
                        state["n"] += 1
                        code = str(state["n"])
                        if code not in links:
                            break
                else:
                    if code in links:
                        if links[code]["url"] == url:
                            return self._send(200, {"code": code, "url": url})
                        return self._send(409, {"error": "code taken"})
                links[code] = {"url": url, "hits": 0}
                by_url.setdefault(url, code)
            self._send(201, {"code": code, "url": url})

        def do_GET(self):
            path = self.path
            with lock:
                if path.startswith("/stats/"):
                    c = path[len("/stats/"):]
                    if c not in links:
                        return self._send(404, {"error": "not found"})
                    return self._send(200, {"code": c, "url": links[c]["url"], "hits": links[c]["hits"]})
                c = path[1:]
                if c not in links:
                    return self._send(404, {"error": "not found"})
                links[c]["hits"] += 1
                url = links[c]["url"]
            self._send(302, None, [("Location", url)])

    srv = ThreadingHTTPServer(("127.0.0.1", port), Handler)
    srv.daemon_threads = True
    threading.Thread(target=srv.serve_forever, daemon=True).start()

    def stop():
        srv.shutdown()
        srv.server_close()

    return srv.server_address[1], stop

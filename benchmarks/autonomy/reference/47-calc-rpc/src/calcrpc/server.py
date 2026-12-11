import json
import socketserver
import threading


def _num(x):
    return isinstance(x, (int, float)) and not isinstance(x, bool)


def dispatch(line):
    try:
        req = json.loads(line)
    except ValueError:
        req = None
    if not isinstance(req, dict):
        return {"id": None, "error": {"code": -32700, "message": "parse error"}}
    rid, method, params = req.get("id"), req.get("method"), req.get("params", [])

    def err(code, msg):
        return {"id": rid, "error": {"code": code, "message": msg}}

    if method not in ("add", "sub", "mul", "div", "sum"):
        return err(-32601, "method not found")
    if not isinstance(params, list) or not all(_num(p) for p in params):
        return err(-32602, "invalid params")
    if method == "sum":
        return {"id": rid, "result": sum(params)}
    if len(params) != 2:
        return err(-32602, "invalid params")
    a, b = params
    if method == "add":
        r = a + b
    elif method == "sub":
        r = a - b
    elif method == "mul":
        r = a * b
    else:
        if b == 0:
            return err(1, "division by zero")
        r = a / b
    return {"id": rid, "result": r}


class _Handler(socketserver.StreamRequestHandler):
    def handle(self):
        for raw in self.rfile:
            line = raw.decode("utf-8", "replace").strip()
            if not line:
                continue
            self.wfile.write((json.dumps(dispatch(line)) + "\n").encode())
            self.wfile.flush()


class _Server(socketserver.ThreadingTCPServer):
    daemon_threads = True
    allow_reuse_address = True


def start_server(port=0):
    srv = _Server(("127.0.0.1", port), _Handler)
    threading.Thread(target=srv.serve_forever, daemon=True).start()

    def stop():
        srv.shutdown()
        srv.server_close()

    return srv.server_address[1], stop

import json
import urllib.error
import urllib.request

_opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))


def _req(base, method, path, body=None):
    data = None if body is None else json.dumps(body).encode()
    req = urllib.request.Request(base.rstrip("/") + path, data=data, method=method,
                                 headers={"Content-Type": "application/json"})
    try:
        with _opener.open(req) as r:
            raw = r.read()
            return r.status, (json.loads(raw) if raw else None)
    except urllib.error.HTTPError as e:
        raw = e.read()
        return e.code, (json.loads(raw) if raw else None)


def add(base, title):
    code, body = _req(base, "POST", "/todos", {"title": title})
    if code == 400:
        raise ValueError(body.get("error"))
    return body


def list_todos(base):
    return _req(base, "GET", "/todos")[1]


def get_todo(base, id):
    code, body = _req(base, "GET", f"/todos/{id}")
    return body if code == 200 else None


def complete(base, id):
    code, body = _req(base, "PATCH", f"/todos/{id}", {"done": True})
    return body if code == 200 else None


def remove(base, id):
    return _req(base, "DELETE", f"/todos/{id}")[0] == 204

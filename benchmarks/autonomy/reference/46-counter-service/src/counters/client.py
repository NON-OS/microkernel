import json
import urllib.error
import urllib.request

_opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))


def _req(base, method, path, body=None):
    data = b"" if body is None and method == "POST" else (None if body is None else json.dumps(body).encode())
    req = urllib.request.Request(base.rstrip("/") + path, data=data, method=method,
                                 headers={"Content-Type": "application/json"})
    try:
        with _opener.open(req) as r:
            return r.status, json.loads(r.read())
    except urllib.error.HTTPError as e:
        return e.code, json.loads(e.read() or b"null")


def incr(base, name, by=1):
    code, d = _req(base, "POST", f"/counters/{name}/incr", {"by": by})
    if code != 200:
        raise ValueError(d and d.get("error"))
    return d["value"]


def get(base, name):
    code, d = _req(base, "GET", f"/counters/{name}")
    return d["value"] if code == 200 else None


def reset(base, name):
    _req(base, "POST", f"/counters/{name}/reset")


def all_counters(base):
    return _req(base, "GET", "/counters")[1]["counters"]

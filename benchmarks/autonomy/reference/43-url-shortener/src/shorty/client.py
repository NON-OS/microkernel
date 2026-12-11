import http.client
import json
import urllib.parse


class CodeTakenError(Exception):
    pass


def _req(base, method, path, body=None):
    u = urllib.parse.urlsplit(base)
    c = http.client.HTTPConnection(u.hostname, u.port, timeout=10)
    try:
        c.request(method, path, body=None if body is None else json.dumps(body),
                  headers={"Content-Type": "application/json"})
        r = c.getresponse()
        raw = r.read()
        return r.status, r.getheader("Location"), (json.loads(raw) if raw else None)
    finally:
        c.close()


def shorten(base, url, code=None):
    body = {"url": url}
    if code is not None:
        body["code"] = code
    st, _, d = _req(base, "POST", "/shorten", body)
    if st == 400:
        raise ValueError(d.get("error"))
    if st == 409:
        raise CodeTakenError(code)
    return d["code"]


def resolve(base, code):
    st, loc, _ = _req(base, "GET", "/" + urllib.parse.quote(code))
    return loc if st == 302 else None


def stats(base, code):
    st, _, d = _req(base, "GET", "/stats/" + urllib.parse.quote(code))
    return d if st == 200 else None

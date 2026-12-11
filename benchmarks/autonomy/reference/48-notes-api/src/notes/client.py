import json
import urllib.error
import urllib.parse
import urllib.request

_opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))


class NotesClient:
    def __init__(self, base_url):
        self.base = base_url.rstrip("/")

    def _req(self, method, path, body=None):
        data = None if body is None else json.dumps(body).encode()
        req = urllib.request.Request(self.base + path, data=data, method=method,
                                     headers={"Content-Type": "application/json"})
        try:
            with _opener.open(req) as r:
                raw = r.read()
                code, d = r.status, (json.loads(raw) if raw else None)
        except urllib.error.HTTPError as e:
            raw = e.read()
            code, d = e.code, (json.loads(raw) if raw else None)
        if code == 400:
            raise ValueError(d.get("error") if isinstance(d, dict) else "bad request")
        return code, d

    def create(self, title, body, tags=()):
        return self._req("POST", "/notes", {"title": title, "body": body, "tags": list(tags)})[1]

    def get(self, id):
        code, d = self._req("GET", f"/notes/{id}")
        return d if code == 200 else None

    def update(self, id, **fields):
        code, d = self._req("PUT", f"/notes/{id}", fields)
        return d if code == 200 else None

    def delete(self, id):
        return self._req("DELETE", f"/notes/{id}")[0] == 204

    def search(self, q=None, tag=None):
        params = {}
        if q is not None:
            params["q"] = q
        if tag is not None:
            params["tag"] = tag
        return self._req("GET", "/search?" + urllib.parse.urlencode(params))[1]

import json
import urllib.error
import urllib.request

_opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))


class KVClient:
    def __init__(self, base_url):
        self.base = base_url.rstrip("/")

    def _req(self, method, path, body=None):
        data = None if body is None else json.dumps(body).encode()
        req = urllib.request.Request(self.base + path, data=data, method=method,
                                     headers={"Content-Type": "application/json"})
        try:
            with _opener.open(req) as r:
                raw = r.read()
                return r.status, (json.loads(raw) if raw else None)
        except urllib.error.HTTPError as e:
            raw = e.read()
            return e.code, (json.loads(raw) if raw else None)

    def put(self, key, value):
        code, body = self._req("PUT", "/kv/" + key, {"value": value})
        if code != 200:
            raise ValueError(body)

    def get(self, key):
        code, body = self._req("GET", "/kv/" + key)
        if code == 404:
            raise KeyError(key)
        return body["value"]

    def delete(self, key):
        code, _ = self._req("DELETE", "/kv/" + key)
        return code == 204

    def keys(self):
        return self._req("GET", "/kv")[1]["keys"]

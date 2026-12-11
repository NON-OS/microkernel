import json
import urllib.error
import urllib.parse
import urllib.request

_opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))


class BoardClient:
    def __init__(self, base_url):
        self.base = base_url.rstrip("/")
        self._seen = 0

    def _req(self, method, path, body=None):
        data = None if body is None else json.dumps(body).encode()
        req = urllib.request.Request(self.base + path, data=data, method=method,
                                     headers={"Content-Type": "application/json"})
        try:
            with _opener.open(req) as r:
                return r.status, json.loads(r.read())
        except urllib.error.HTTPError as e:
            return e.code, json.loads(e.read() or b"null")

    def post(self, author, text):
        code, d = self._req("POST", "/messages", {"author": author, "text": text})
        if code != 201:
            raise ValueError(d and d.get("error"))
        return d["id"]

    def _get(self, since, author=None):
        q = {"since": since}
        if author is not None:
            q["author"] = author
        code, d = self._req("GET", "/messages?" + urllib.parse.urlencode(q))
        if code != 200:
            raise ValueError(d and d.get("error"))
        return d

    def fetch(self, since=0, author=None):
        return self._get(since, author)["messages"]

    def poll(self):
        d = self._get(self._seen)
        if d["messages"]:
            self._seen = max(self._seen, d["messages"][-1]["id"])
        return d["messages"]

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The public mainnet nodes behind the fork of the wallet-fork row, as one
node on 127.0.0.1. A public node limits how much it is asked, drops state
as old as the fork, or takes only a few blocks of logs at once, each on its
own days. So a request goes to one node after another until one answers it;
a node that did not is asked last for REST_S. All of them serve the same
fork block, so it does not matter which one answered."""

import http.server
import json
import threading
import time
import urllib.request
from urllib.parse import urlsplit

# Nodes that ask for no key and were seen to serve state at the fork block.
NODES = (
    "https://mainnet.rpc.buidlguidl.com",
    "https://eth-mainnet.public.blastapi.io",
    "https://eth.drpc.org",
    "https://rpc.mevblocker.io",
    "https://eth.api.pocket.network",
    "https://api.zan.top/eth-mainnet",
)
REST_S = 20
ASK_S = 15
ROUNDS = 6
# At most this many requests are out at once.
OUT = 8
# A call no node knows is not asked of the next one.
UNKNOWN = -32601


def host(url):
    return urlsplit(url).hostname or url


def ask(url, body):
    """The answer of the node at `url` to the raw request `body`."""
    head = {"content-type": "application/json", "user-agent": "curl/8"}
    with urllib.request.urlopen(urllib.request.Request(url, body, head), timeout=ASK_S) as r:
        return r.read()


def refusal(raw):
    """Why the answer `raw` is none, or None when each part of it is one."""
    try:
        said = json.loads(raw)
    except ValueError:
        return "no JSON"
    for one in said if isinstance(said, list) else [said]:
        if not isinstance(one, dict):
            return "no JSON-RPC answer"
        error = one.get("error")
        if isinstance(error, dict) and error.get("code") == UNKNOWN:
            continue
        if error is not None or "result" not in one:
            return str(error)[:160]
    return None


class Public:
    """The nodes of `urls` as one, at `url` until `close`."""

    def __init__(self, urls, ask=ask, rest=time.sleep, now=time.monotonic):
        self.urls, self.ask, self.rest, self.now = list(urls), ask, rest, now
        self.lock, self.out = threading.Lock(), threading.Semaphore(OUT)
        self.tired, self.why, self.served = {}, {}, {}
        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), self._handler())
        self.server.daemon_threads = True
        self.url = f"http://127.0.0.1:{self.server.server_address[1]}"
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def order(self):
        """The nodes as they are asked: the rested first, as listed, then
        the others, the one that failed longest ago first."""
        with self.lock:
            at = {u: self.tired.get(u, 0.0) for u in self.urls}
        now = self.now()
        return sorted(self.urls, key=lambda u: at[u] if at[u] > now else 0.0)

    def answer(self, body):
        """The first whole answer to `body`, or the last refusal."""
        last = b""
        for n in range(ROUNDS):
            for url in self.order():
                try:
                    with self.out:
                        raw = self.ask(url, body)
                    why = refusal(raw)
                    last = raw if why != "no JSON" else last
                except (OSError, ValueError) as e:
                    why = str(e)[:160]
                with self.lock:
                    if why is None:
                        self.served[url] = self.served.get(url, 0) + 1
                        return raw
                    self.tired[url], self.why[url] = self.now() + REST_S, why
            self.rest(n + 1)
        return last or json.dumps({"jsonrpc": "2.0", "id": None, "error": {
            "code": -32000, "message": "no public node answered"}}).encode()

    def said(self):
        """Each node with what it last refused, or how much it served."""
        return "; ".join(f"{host(u)}: {self.why.get(u) or 'not asked'}" for u in self.urls)

    def counts(self):
        return ", ".join(f"{host(u)} {self.served.get(u, 0)}" for u in self.urls)

    def close(self):
        self.server.shutdown()
        self.server.server_close()

    def _handler(self):
        public = self

        class Handler(http.server.BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"

            def do_POST(self):
                raw = public.answer(self.rfile.read(int(self.headers.get("content-length") or 0)))
                try:
                    self.send_response(200)
                    self.send_header("content-type", "application/json")
                    self.send_header("content-length", str(len(raw)))
                    self.end_headers()
                    self.wfile.write(raw)
                except OSError:
                    self.close_connection = True

            def log_message(self, *a):
                pass
        return Handler

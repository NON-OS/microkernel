#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A stand-in for anvil in the runners' tests: it takes anvil's arguments,
serves JSON-RPC on --port of 127.0.0.1 and behaves as FAKE_ANVIL says:

  ok            answers every call, chain 31337
  exit          exits at once, status 3
  wrong_chain   answers chain 1
  hang          takes connections and never answers
  garbled       answers bytes that are not JSON
  die_after:N   answers N calls, then exits

Each call's method is appended to FAKE_ANVIL_LOG, when set, one per line.
It reads nothing from any other host."""

import json
import os
import sys
import time
from http.server import BaseHTTPRequestHandler, HTTPServer

MODE = os.environ.get("FAKE_ANVIL", "ok")
LOG = os.environ.get("FAKE_ANVIL_LOG")
LEFT = [int(MODE.split(":")[1]) if MODE.startswith("die_after:") else -1]


class Node(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["content-length"])))
        if LOG:
            with open(LOG, "a") as f:
                f.write(body["method"] + "\n")
        if MODE == "hang":
            time.sleep(3600)
        if LEFT[0] == 0:
            os._exit(0)
        LEFT[0] -= 1
        if MODE == "garbled":
            out = b"\x00not json"
        else:
            chain = "0x1" if MODE == "wrong_chain" else "0x7a69"
            result = chain if body["method"] == "eth_chainId" else "0x0"
            out = json.dumps({"jsonrpc": "2.0", "id": body["id"], "result": result}).encode()
        self.send_response(200)
        self.send_header("content-length", str(len(out)))
        self.end_headers()
        self.wfile.write(out)


def main():
    if MODE == "exit":
        sys.exit(3)
    port = int(sys.argv[sys.argv.index("--port") + 1])
    HTTPServer(("127.0.0.1", port), Node).serve_forever()


if __name__ == "__main__":
    main()

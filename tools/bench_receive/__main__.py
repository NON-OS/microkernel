# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""python3 -m tools.bench_receive --dir <dir> [--port 8088]

Serves PUT only, on every interface, into <dir>. Answers 201 with the
name kept, 400 for a name or length it refuses, 405 for any other method.
A name already there is replaced, so a re-sent log is the newest one.
"""

import argparse
import http.server
import os
import sys

from .store import size_ok, target


def handler(root):
    class Put(http.server.BaseHTTPRequestHandler):
        def do_PUT(self):
            path = target(root, self.path)
            length = self.headers.get("Content-Length")
            if path is None or not size_ok(length):
                self.send_error(400, "refused: a plain file name and a Content-Length up to 64 MiB")
                return
            body = self.rfile.read(int(length))
            tmp = path.with_name(path.name + ".part")
            tmp.write_bytes(body)
            os.replace(tmp, path)
            sys.stderr.write(f"kept {path.name}: {len(body)} bytes from {self.client_address[0]}\n")
            self.send_response(201)
            self.end_headers()
            self.wfile.write(path.name.encode() + b"\n")

        def _refuse(self):
            self.send_error(405, "PUT only")

        do_GET = do_POST = do_DELETE = do_HEAD = _refuse

    return Put


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--dir", required=True)
    ap.add_argument("--port", type=int, default=8088)
    a = ap.parse_args()
    os.makedirs(a.dir, exist_ok=True)
    srv = http.server.ThreadingHTTPServer(("", a.port), handler(a.dir))
    sys.stderr.write(f"receiving into {a.dir} on port {a.port}\n")
    srv.serve_forever()


if __name__ == "__main__":
    main()

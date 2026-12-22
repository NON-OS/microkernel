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
"""The page server of a CMP-BRW run, on the loopback: it serves the pages
and takes each page's report, one at a time, so the run knows when a load
has finished and what the browser measured. A report must name the page
that was asked for and carry numbers; anything else is ignored."""

import http.server
import threading
import time
from urllib.parse import parse_qs, urlsplit

import pages


class Server:
    def __init__(self):
        self.reports, self.ready = [], threading.Event()
        outer = self

        class Handler(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                u = urlsplit(self.path)
                if u.path.startswith("/page/"):
                    try:
                        body, kind = pages.page(u.path[len("/page/"):]), "text/html"
                    except KeyError:
                        return self.send_error(404)
                elif u.path == "/report":
                    outer.take(parse_qs(u.query))
                    body, kind = b"", "text/plain"
                else:
                    return self.send_error(404)
                self.send_response(200)
                self.send_header("Content-Type", kind)
                self.send_header("Content-Length", str(len(body)))
                self.send_header("Cache-Control", "no-store")
                self.end_headers()
                self.wfile.write(body)

            def log_message(self, *_):
                pass

        self.httpd = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.port = self.httpd.server_address[1]
        threading.Thread(target=self.httpd.serve_forever, daemon=True).start()

    def take(self, q):
        try:
            got = (q["page"][0], float(q["load"][0]), float(q["fcp"][0]))
        except (KeyError, ValueError):
            return
        if got[0] in pages.PAGES:
            self.reports.append(got)
            self.ready.set()

    def wait(self, page, timeout, alive=lambda: True):
        """The (load ms, fcp ms) the browser reported for `page`, or None
        once `timeout` s pass or `alive()` says the browser has gone: a
        browser that dies at start fails its load at once."""
        end = time.monotonic() + timeout
        while time.monotonic() < end and alive():
            if self.ready.wait(0.2):
                self.ready.clear()
                for r in self.reports:
                    if r[0] == page:
                        self.reports.clear()
                        return r[1], r[2]
        return None

    def close(self):
        """Stops serving and frees the port."""
        self.httpd.shutdown()
        self.httpd.server_close()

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

"""One URL asked without downloading it: HEAD, or, where a server refuses
HEAD, a GET of its first byte. Redirects are followed by hand, so a
permanent one is seen and named. The size is Content-Length of the HEAD,
or the total of a range answer's Content-Range."""

import time
import urllib.error
import urllib.parse
import urllib.request
from dataclasses import dataclass

HOPS = 8
SECONDS = 45
# A server that is busy for now: asked again after a pause, then judged
# busy, which is not gone.
BUSY = (429, 502, 503, 504)
TRIES = 3
PAUSE = 10
REFUSED = (403, 405, 501)
PERMANENT = (301, 308)
AGENT = "nonos-fetch-reach"


@dataclass
class Seen:
    status: int  # the last answer's code, or 0 when none came
    size: int = None
    moved: str = None  # where a permanent redirect sends it
    why: str = ""


class _NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None


_OPENER = urllib.request.build_opener(_NoRedirect)


def _ask(url: str, method: str, opener) -> tuple:
    """(code, headers) of one request, no redirect followed."""
    headers = {"User-Agent": AGENT}
    if method == "RANGE":
        method, headers["Range"] = "GET", "bytes=0-0"
    req = urllib.request.Request(url, method=method, headers=headers)
    try:
        with opener.open(req, timeout=SECONDS) as r:
            return r.status, r.headers
    except urllib.error.HTTPError as e:
        return e.code, e.headers


def size_of(code: int, headers) -> int:
    """The whole file's size from an answer, or None."""
    if code == 206:
        total = (headers.get("Content-Range") or "").rsplit("/", 1)[-1]
        return int(total) if total.isdigit() else None
    length = headers.get("Content-Length") or ""
    return int(length) if code == 200 and length.isdigit() else None


def probe(url: str, opener=None, sleep=time.sleep) -> Seen:
    """What the network says of `url` now, a busy answer asked again."""
    for n in range(TRIES):
        seen = _once(url, opener or _OPENER)
        if seen.status not in BUSY:
            break
        if n + 1 < TRIES:
            sleep(PAUSE * (n + 1))
    return seen


def _once(url: str, opener) -> Seen:
    moved, at = None, url
    for _ in range(HOPS):
        try:
            code, headers = _ask(at, "HEAD", opener)
            if code in REFUSED:
                code, headers = _ask(at, "RANGE", opener)
        except (OSError, ValueError) as why:
            return Seen(0, moved=moved, why=str(getattr(why, "reason", why)))
        if code in (301, 302, 303, 307, 308):
            nxt = urllib.parse.urljoin(at, headers.get("Location") or "")
            if code in PERMANENT and moved is None and at == url:
                moved = nxt
            at = nxt
            continue
        return Seen(code, size_of(code, headers), moved)
    return Seen(0, moved=moved, why=f"more than {HOPS} redirects")

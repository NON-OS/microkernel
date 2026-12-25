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
"""--fetch-host: one plain HTTP page on QEMU's user network, so a booted
row fetches over TCP from a host it can reach with no internet and that
learns nothing of the guest. The guest dials GUEST, port 80, and QEMU hands
each such connection to a new run of this file, which reads one request and
answers it with PAGE. Nothing else is forwarded and nothing is reached from
here: without the lane nothing answers at GUEST. Four paths answer
otherwise, for the Browser on a small machine: /large.html is a page near
the most it reads, /dense.html one small enough to be read but far too
dense to lay out there, /large-image.html a page holding /large.png, a PNG
whose header names a picture far larger than the machine can decode.

  nix run .#qemu -- --fetch-host

QEMU runs this file once per connection, the connection on its standard
input, output and error (guestfwd cmd:):

  python3 -I fetch_host.py serve"""

import os
import shlex
import socket
import struct
import sys
import zlib

# On QEMU's user network, apart from its host (10.0.2.2), its name server
# (10.0.2.3) and the dev-chain lane (10.0.2.100).
GUEST = "10.0.2.101"
GUEST_PORT = 80
PAGE = b"NONOS fetch host: this page came from the test machine.\n"
# The large page: under the 4 MiB the Browser reads of a response, and far
# more than a machine of 256 MiB can build.
LARGE_PAGE_BYTES = 3_500_000
# The dense page: the large page's lines, cut to 512 KiB. Its size lets it be
# read, and its 10,700 paragraphs need more memory to lay out than a machine
# of 256 MiB has (capsule_browser mem_room.rs `layout_need`).
DENSE_PAGE_BYTES = 524_288
# The picture /large.png names: 400 MB of pixels decoded whole, more than
# the whole of a machine of 256 MiB.
LARGE_IMAGE_SIDE = 10000
# A request longer than this, or slower than WAIT_S, is not answered.
MAX_ASK = 16 * 1024
WAIT_S = 10


def netdev_option(python=sys.executable):
    """The user network option that forwards GUEST:80 to `serve`, one run per
    connection. A comma is written twice, or QEMU takes it as the next
    option."""
    cmd = " ".join(shlex.quote(w) for w in (python, "-I", os.path.abspath(__file__), "serve"))
    return f",guestfwd=tcp:{GUEST}:{GUEST_PORT}-cmd:" + cmd.replace(",", ",,")


def large_page(size=LARGE_PAGE_BYTES):
    """A plain HTML page of exactly `size` bytes, of short paragraphs."""
    head = b"<!doctype html><title>Large page</title>\n"
    line = b"<p>NONOS fetch host: a line of a large page.</p>\n"
    body = head + line * ((size - len(head)) // len(line))
    return body + b" " * (size - len(body))


def large_png():
    """A PNG of LARGE_IMAGE_SIDE square: its header, one empty data chunk and
    its end, each with its CRC, so a reader takes the size from it."""
    def chunk(kind, data):
        return (struct.pack(">I", len(data)) + kind + data
                + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF))
    ihdr = struct.pack(">IIBBBBB", LARGE_IMAGE_SIDE, LARGE_IMAGE_SIDE, 8, 6, 0, 0, 0)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(b""))
            + chunk(b"IEND", b""))


def body_for(path):
    """The type and body a request for `path` is answered with."""
    if path == b"/large.html":
        return b"text/html", large_page()
    if path == b"/dense.html":
        return b"text/html", large_page(DENSE_PAGE_BYTES)
    if path == b"/large-image.html":
        return b"text/html", b'<!doctype html><title>Large image</title><img src="/large.png">\n'
    if path == b"/large.png":
        return b"image/png", large_png()
    return b"text/plain", PAGE


def answer(path=b"/"):
    """The whole answer to a request for `path`, and the connection closed."""
    kind, body = body_for(path)
    return (b"HTTP/1.1 200 OK\r\nContent-Type: " + kind + b"\r\nContent-Length: "
            + str(len(body)).encode() + b"\r\nConnection: close\r\n\r\n" + body)


def path_of(asked):
    """The path of the request line in `asked`, or / when it has none."""
    words = asked.split(b"\r\n", 1)[0].split(b" ")
    return words[1] if len(words) == 3 else b"/"


def serve():
    """One guest connection: its request read to the blank line, then the
    answer for its path.
    Standard error is the connection too, so nothing is ever written there."""
    quiet = os.open(os.devnull, os.O_WRONLY)
    guest = socket.socket(fileno=os.dup(0))
    os.dup2(quiet, 2)
    guest.settimeout(WAIT_S)
    asked = b""
    try:
        while b"\r\n\r\n" not in asked:
            data = guest.recv(4096)
            if not data or len(asked) + len(data) > MAX_ASK:
                return 1
            asked += data
        guest.sendall(answer(path_of(asked)))
        guest.shutdown(socket.SHUT_WR)
    except OSError:
        return 1
    finally:
        guest.close()
    return 0


def main(argv):
    if argv[1:] != ["serve"]:
        sys.exit(__doc__)
    sys.exit(serve())


if __name__ == "__main__":
    main(sys.argv)

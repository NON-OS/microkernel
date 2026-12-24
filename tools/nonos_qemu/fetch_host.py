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
here: without the lane nothing answers at GUEST.

  nix run .#qemu -- --fetch-host

QEMU runs this file once per connection, the connection on its standard
input, output and error (guestfwd cmd:):

  python3 -I fetch_host.py serve"""

import os
import shlex
import socket
import sys

# On QEMU's user network, apart from its host (10.0.2.2), its name server
# (10.0.2.3) and the dev-chain lane (10.0.2.100).
GUEST = "10.0.2.101"
GUEST_PORT = 80
PAGE = b"NONOS fetch host: this page came from the test machine.\n"
# A request longer than this, or slower than WAIT_S, is not answered.
MAX_ASK = 16 * 1024
WAIT_S = 10


def netdev_option(python=sys.executable):
    """The user network option that forwards GUEST:80 to `serve`, one run per
    connection. A comma is written twice, or QEMU takes it as the next
    option."""
    cmd = " ".join(shlex.quote(w) for w in (python, "-I", os.path.abspath(__file__), "serve"))
    return f",guestfwd=tcp:{GUEST}:{GUEST_PORT}-cmd:" + cmd.replace(",", ",,")


def answer():
    """The whole answer to any request: PAGE, and the connection closed."""
    return (b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: "
            + str(len(PAGE)).encode() + b"\r\nConnection: close\r\n\r\n" + PAGE)


def serve():
    """One guest connection: its request read to the blank line, then PAGE.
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
        guest.sendall(answer())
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

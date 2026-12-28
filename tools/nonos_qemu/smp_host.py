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
"""--smp-host: the SimpleX rig's one SMP server, reached from the guest at
GUEST, port GUEST_PORT, on QEMU's user network. QEMU hands each connection
the guest makes there to a new run of this file, which carries its bytes
to and from the server tools/nonos-smp-rig runs on 127.0.0.1:PORT and does
nothing else with them. Nothing else is forwarded: without the lane nothing
answers at GUEST, and the server is reached from nowhere but the guests.

  nix run .#qemu -- --smp-host

QEMU runs this file once per connection, the connection on its standard
input and output (guestfwd cmd:):

  python3 -I smp_host.py relay PORT"""

import os
import selectors
import shlex
import socket
import sys

# On QEMU's user network, apart from its host (10.0.2.2), its name server
# (10.0.2.3), the dev-chain lane (10.0.2.100) and the fetch host (10.0.2.101).
GUEST = "10.0.2.102"
# The port an SMP server address names when it names none.
GUEST_PORT = 5223
# Where tools/nonos-smp-rig runs the server on this machine, by default.
DEFAULT_PORT = 15223
BLOCK = 65536


def port(text):
    """A port from 1 to 65535, or ValueError."""
    n = int(text)
    if not 0 < n < 65536:
        raise ValueError(f"{text}: not a port from 1 to 65535")
    return n


def netdev_option(at=DEFAULT_PORT, python=sys.executable):
    """The user network option that forwards GUEST:GUEST_PORT to `relay`,
    one run per connection. A comma is written twice, or QEMU takes it as
    the next option."""
    cmd = " ".join(shlex.quote(w) for w in (python, "-I", os.path.abspath(__file__), "relay", str(port(at))))
    return f",guestfwd=tcp:{GUEST}:{GUEST_PORT}-cmd:" + cmd.replace(",", ",,")


def relay(server, given=0, taken=1):
    """Carry bytes between the connection QEMU gives (`given` is read, `taken`
    written) and `server`, a connected socket, until either side ends; then
    end the other."""
    sel = selectors.DefaultSelector()
    sel.register(given, selectors.EVENT_READ, "guest")
    sel.register(server, selectors.EVENT_READ, "server")
    try:
        while True:
            for key, _ in sel.select():
                if key.data == "guest":
                    data = os.read(given, BLOCK)
                    if not data:
                        return
                    server.sendall(data)
                else:
                    data = server.recv(BLOCK)
                    if not data:
                        return
                    view = memoryview(data)
                    while view:
                        view = view[os.write(taken, view):]
    finally:
        sel.close()
        server.close()


def main(argv):
    if len(argv) != 3 or argv[1] != "relay":
        sys.exit("usage: smp_host.py relay PORT")
    try:
        server = socket.create_connection(("127.0.0.1", port(argv[2])), timeout=10)
    except (OSError, ValueError) as why:
        sys.exit(f"smp_host: the rig's SMP server does not answer on 127.0.0.1:{argv[2]}: {why}")
    server.settimeout(None)
    relay(server)


if __name__ == "__main__":
    main(sys.argv)

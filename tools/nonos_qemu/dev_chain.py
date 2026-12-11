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

"""--dev-chain [PORT]: the boot lane of the local test chain (P5), which a
development wallet lists as Local dev chain and a development nox_settle
reads. A development image dials the chain RPC name, rpc.devnet.nonos.test,
directly at GUEST, port 443 (userland/nonos_route_link/src/devnet.rs). This
lane forwards each such connection to a new run of this file, which answers
it with TLS 1.3 under the throwaway devnet chain (tools/devnet/tls) and
carries the plain stream to the node on the host loopback at PORT, 8545
unless named: the anvil node nox/vyper/tools/devnet.py fills. Nothing else
is forwarded, the node is reached on 127.0.0.1 only, and without the lane
nothing answers at GUEST. A release image has no dev-chain build to dial it.

  nix run .#qemu -- --dev-chain          the node at 127.0.0.1:8545
  nix run .#qemu -- --dev-chain 8761     the node at 127.0.0.1:8761

QEMU runs this file once per connection, the connection on its standard
input, output and error (guestfwd cmd:):

  python3 -I dev_chain.py serve PORT CHAIN_PEM"""

import argparse
import base64
import os
import selectors
import shlex
import socket
import ssl
import sys

# The address and port the guest dials, as DEVNET_RPC_AT and route link say.
GUEST = "10.0.2.100"
GUEST_PORT = 443
DEFAULT_PORT = 8545
TLS = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "devnet", "tls")
# A connection with nothing to carry for this long is closed.
IDLE_S = 120


def port(text):
    """A host port, 1 to 65535, for --dev-chain."""
    if not str(text).isdigit() or not 0 < int(text) < 65536:
        raise argparse.ArgumentTypeError(f"{text!r} is not a port from 1 to 65535")
    return int(text)


def chain_pem(into):
    """The served chain, the leaf then the root, and the leaf key, as one PEM
    file under `into` (QEMU target dir); its path."""
    def der(name):
        with open(os.path.join(TLS, name), "rb") as f:
            return f.read()
    key = base64.encodebytes(der("leaf-key.throwaway.der")).decode().replace("\n", "")
    lines = [key[i:i + 64] for i in range(0, len(key), 64)]
    text = (ssl.DER_cert_to_PEM_cert(der("leaf.der")) + ssl.DER_cert_to_PEM_cert(der("root.der"))
            + "-----BEGIN PRIVATE KEY-----\n" + "\n".join(lines) + "\n-----END PRIVATE KEY-----\n")
    os.makedirs(into, exist_ok=True)
    path = os.path.abspath(os.path.join(into, "dev-chain.pem"))
    with open(path, "w") as f:
        f.write(text)
    return path


def netdev_option(node_port, pem, python=sys.executable):
    """The user network option that forwards GUEST:443 to `serve`, one run
    per connection. A comma is written twice, or QEMU takes it as the next
    option."""
    cmd = " ".join(shlex.quote(w) for w in
                   (python, "-I", os.path.abspath(__file__), "serve", str(node_port), pem))
    return f",guestfwd=tcp:{GUEST}:{GUEST_PORT}-cmd:" + cmd.replace(",", ",,")


def pump(guest, node):
    """Each side to the other until either ends or both are quiet."""
    sel = selectors.DefaultSelector()
    sel.register(guest, selectors.EVENT_READ, node)
    sel.register(node, selectors.EVENT_READ, guest)
    while True:
        ready = sel.select(IDLE_S)
        if not ready:
            return
        for key, _ in ready:
            src, dst = key.fileobj, key.data
            data = src.recv(1 << 16)
            if not data:
                return
            dst.sendall(data)
            # A TLS record read whole may hold more than recv handed over.
            while isinstance(src, ssl.SSLSocket) and src.pending():
                dst.sendall(src.recv(src.pending()))


def serve(node_port, pem):
    """One guest connection: TLS 1.3 answered, the plain stream carried to
    127.0.0.1:node_port. Standard error is the connection too, so nothing is
    ever written there."""
    quiet = os.open(os.devnull, os.O_WRONLY)
    guest = socket.socket(fileno=os.dup(0))
    os.dup2(quiet, 2)
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    ctx.minimum_version = ssl.TLSVersion.TLSv1_3
    ctx.load_cert_chain(pem)
    try:
        tls = ctx.wrap_socket(guest, server_side=True)
        with socket.create_connection(("127.0.0.1", node_port), timeout=10) as node:
            node.settimeout(None)
            pump(tls, node)
        tls.settimeout(1)
        try:
            tls.unwrap()
        except (OSError, ValueError):
            pass
    except (OSError, ssl.SSLError):
        return 1
    return 0


def main(argv):
    if len(argv) != 4 or argv[1] != "serve":
        sys.exit(__doc__)
    sys.exit(serve(port(argv[2]), argv[3]))


if __name__ == "__main__":
    main(sys.argv)

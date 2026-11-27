#!/usr/bin/env python3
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
"""The host end of spawn_proof's TLS check: TLS 1.3 on port 4593.

QEMU's user network reaches the host at 10.0.2.2, so a development image's
spawn_proof dials 10.0.2.2:4593. This serves the throwaway leaf for
tls-proof.std.nonos.test with its root, reads the client's one line and
answers with 64 KiB the client checks byte by byte, then closes. A client
that asks for any other name gets the same leaf and must refuse it.
    tools/std-tls/serve.py [--port 4593]"""

import argparse
import socket
import ssl
import subprocess
import tempfile
import threading
from pathlib import Path

HERE = Path(__file__).resolve().parent
HELLO = b"NONOS std tls proof\n"
TOTAL = 64 * 1024
ANSWER = bytes((i * 13 + 5) % 251 for i in range(TOTAL))


def pem(der, kind):
    args = ["openssl", kind, "-inform", "DER", "-in", str(HERE / der)]
    return subprocess.run(args, check=True, capture_output=True).stdout


def context(tmp):
    chain, key = Path(tmp) / "chain.pem", Path(tmp) / "key.pem"
    chain.write_bytes(pem("leaf.der", "x509") + pem("root.der", "x509"))
    key.write_bytes(pem("leaf-key.throwaway.der", "pkey"))
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    ctx.minimum_version = ssl.TLSVersion.TLSv1_3
    ctx.load_cert_chain(chain, key)
    return ctx


def serve(conn, ctx):
    try:
        with ctx.wrap_socket(conn, server_side=True) as tls:
            line = b""
            while not line.endswith(b"\n") and len(line) < len(HELLO):
                part = tls.recv(len(HELLO) - len(line))
                if not part:
                    return
                line += part
            if line == HELLO:
                tls.sendall(ANSWER)
                # close_notify: rustls takes an end without it as truncation.
                tls.unwrap()
    except (ssl.SSLError, OSError):
        # The refused-name handshake ends here, by the client's alert.
        pass


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--port", type=int, default=4593)
    args = ap.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        ctx = context(tmp)
        with socket.create_server(("0.0.0.0", args.port), reuse_port=True) as srv:
            while True:
                conn, _ = srv.accept()
                conn.settimeout(60)
                threading.Thread(target=serve, args=(conn, ctx), daemon=True).start()


if __name__ == "__main__":
    raise SystemExit(main())

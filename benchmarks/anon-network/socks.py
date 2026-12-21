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
"""A SOCKS5 client, enough for one CONNECT through a local Tor or Arti
proxy. Given a username it offers username and password authentication
alone: C Tor and Arti put streams with different credentials on different
circuits, so a new username is a new circuit, and a fetch timed with one
is timed from a cold circuit. Given none it offers no authentication, for
the Nym client, which routes each packet on a path of its own and has no
circuit to isolate.
Every reply is checked; a refusal raises, so it is never timed."""

import socket


class Refused(OSError):
    """The proxy said no, or said something that is not SOCKS5."""


def recv_exact(s, n):
    buf = b""
    while len(buf) < n:
        part = s.recv(n - len(buf))
        if not part:
            raise Refused(f"the proxy closed after {len(buf)} of {n} bytes")
        buf += part
    return buf


def connect(port, host, dport, user, timeout):
    """A socket through the proxy on 127.0.0.1:`port` to `host`:`dport`;
    `user` None asks for no authentication."""
    if not (0 < len(host) < 256 and (user is None or 0 < len(user) < 256)):
        raise ValueError("a SOCKS5 host or username is 1 to 255 bytes")
    s = socket.create_connection(("127.0.0.1", port), timeout=timeout)
    try:
        if user is None:
            s.sendall(b"\x05\x01\x00")
            if recv_exact(s, 2) != b"\x05\x00":
                raise Refused("the proxy did not take a connection without authentication")
        else:
            s.sendall(b"\x05\x01\x02")
            if recv_exact(s, 2) != b"\x05\x02":
                raise Refused("the proxy did not take username authentication")
            u = user.encode()
            s.sendall(b"\x01" + bytes([len(u)]) + u + b"\x01x")
            if recv_exact(s, 2)[1] != 0:
                raise Refused("the proxy refused the credentials")
        h = host.encode()
        s.sendall(b"\x05\x01\x00\x03" + bytes([len(h)]) + h + dport.to_bytes(2, "big"))
        head = recv_exact(s, 4)
        if head[0] != 5 or head[1] != 0:
            raise Refused(f"the proxy answered the CONNECT with {head[1]}")
        addr = {1: 4, 4: 16}.get(head[3])
        if addr is None:
            if head[3] != 3:
                raise Refused(f"the proxy answered with address type {head[3]}")
            addr = recv_exact(s, 1)[0]
        recv_exact(s, addr + 2)
        return s
    except BaseException:
        s.close()
        raise

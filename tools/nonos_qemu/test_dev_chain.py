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

"""--dev-chain: the forward sits at the address the guest dials for the local
test chain RPC, carries to the host node at the port named (8545 unless
named), and answers TLS 1.3 under the devnet chain the guest trusts for that
one name. Nothing here starts QEMU; the forwarder runs as QEMU runs it, one
process with the connection on its standard input, output and error, in
front of a stand-in node on the loopback that answers one request."""

import json
import os
import re
import socket
import ssl
import subprocess
import sys
import tempfile
import threading
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_qemu import dev_chain, machine  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(HERE))
DEVNET_RS = os.path.join(ROOT, "userland", "nonos_route_link", "src", "devnet.rs")
NAME = "rpc.devnet.nonos.test"


def rust_const(name):
    with open(DEVNET_RS) as f:
        return re.search(rf'pub const {name}: &str = "([^"]+)";', f.read()).group(1)


def guest_context():
    """A client that trusts the throwaway root alone, as a dev-chain build
    does for the one name. The devnet certificates carry no key identifiers,
    which nonos_tls does not ask for, so the strict X.509 checks are off."""
    with open(os.path.join(dev_chain.TLS, "root.der"), "rb") as f:
        ctx = ssl.create_default_context(cadata=ssl.DER_cert_to_PEM_cert(f.read()))
    ctx.verify_flags &= ~ssl.VERIFY_X509_STRICT
    return ctx


class Lane(unittest.TestCase):
    def test_the_lane_forwards_the_address_the_guest_dials(self):
        self.assertEqual(dev_chain.GUEST, rust_const("DEVNET_RPC_AT"))
        self.assertEqual(rust_const("DEVNET_RPC_HOST"), NAME)
        self.assertNotEqual(dev_chain.GUEST, "10.0.2.2", "QEMU forwards no guest connection to its host")

    def test_the_keyring_signs_on_the_chain_the_wallet_lists(self):
        """A development wallet offers chain 31337, and the keyring parses a
        transaction by the same table (sign_tx_parse.rs): built without the
        chain, it refused every payment of the test walk."""
        for capsule, feature in (("capsule_wallet_nonos", "dev-chain"), ("capsule_keyring", "devnet")):
            home = os.path.join(ROOT, "userland", capsule)
            with open(os.path.join(home, "Capsule.mk")) as f:
                line = re.search(r"^CAPSULE_DEV_CARGO_FEATURES := (.*)$", f.read(), re.M)
            self.assertIn(feature, line[1].split(","), capsule)
            with open(os.path.join(home, "Cargo.toml")) as f:
                self.assertRegex(f.read(), rf'(?m)^{feature} = \[[^\]]*"nonos_nox_config/devnet"', capsule)

    def test_the_option_names_the_node_port_and_8545_by_default(self):
        self.assertEqual(dev_chain.DEFAULT_PORT, 8545)
        opt = dev_chain.netdev_option(8545, "/x/dev-chain.pem", python="/bin/python3")
        self.assertTrue(opt.startswith(",guestfwd=tcp:10.0.2.100:443-cmd:/bin/python3 -I "), opt)
        self.assertTrue(opt.endswith(" serve 8545 /x/dev-chain.pem"), opt)
        self.assertIn(" serve 8761 ", dev_chain.netdev_option(8761, "/x/p.pem"))

    def test_a_comma_in_a_path_is_written_twice(self):
        opt = dev_chain.netdev_option(8545, "/a,b/dev-chain.pem", python="/bin/python3")
        self.assertIn("/a,,b/dev-chain.pem", opt)
        self.assertEqual(opt.replace(",,", "").count(","), 1, "one option, not two")

    def test_the_uplink_carries_it_and_nothing_else_does(self):
        extra = dev_chain.netdev_option(8545, "/x/p.pem")
        argv = machine.devices("isolated", None, None, net_extra=extra)
        dev = argv[argv.index("-netdev") + 1]
        self.assertTrue(dev.startswith("user,id=net0,restrict=on,guestfwd=tcp:10.0.2.100:443-cmd:"), dev)
        self.assertNotIn("guestfwd", machine.devices("nat", None, None)[
            machine.devices("nat", None, None).index("-netdev") + 1])
        self.assertNotIn("-netdev", machine.devices("off", None, None, net_extra=extra))

    def test_the_port_is_one_to_65535(self):
        self.assertEqual(dev_chain.port("8545"), 8545)
        for bad in ["0", "65536", "-1", "x", ""]:
            with self.assertRaises(Exception):
                dev_chain.port(bad)


class Node(threading.Thread):
    """One HTTP request on the loopback, answered with a chain id and closed,
    as anvil answers a request that says Connection: close."""

    def __init__(self):
        super().__init__(daemon=True)
        self.listener = socket.create_server(("127.0.0.1", 0))
        self.port = self.listener.getsockname()[1]
        self.asked = b""

    def run(self):
        conn, _ = self.listener.accept()
        self.listener.close()
        with conn:
            while b"\r\n\r\n" not in self.asked:
                data = conn.recv(4096)
                if not data:
                    return
                self.asked += data
            body = json.dumps({"jsonrpc": "2.0", "id": 1, "result": "0x7a69"}).encode()
            conn.sendall(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: "
                         + str(len(body)).encode() + b"\r\nConnection: close\r\n\r\n" + body)


class Serve(unittest.TestCase):
    def test_one_connection_is_tls_13_to_the_node(self):
        node = Node()
        node.start()
        with tempfile.TemporaryDirectory() as tmp:
            pem = dev_chain.chain_pem(tmp)
            guest, lane = socket.socketpair()
            proc = subprocess.Popen([sys.executable, "-I", dev_chain.__file__, "serve", str(node.port), pem],
                                    stdin=lane, stdout=lane, stderr=lane)
            lane.close()
            try:
                ctx = guest_context()
                guest.settimeout(20)
                with ctx.wrap_socket(guest, server_hostname=NAME) as tls:
                    self.assertEqual(tls.version(), "TLSv1.3")
                    tls.sendall(b"POST / HTTP/1.1\r\nHost: " + NAME.encode() + b"\r\nConnection: close\r\n"
                                b"Content-Length: 2\r\n\r\n{}")
                    answer = b""
                    while True:
                        try:
                            data = tls.recv(4096)
                        except ssl.SSLError:
                            break
                        if not data:
                            break
                        answer += data
            finally:
                self.assertEqual(proc.wait(timeout=20), 0)
        node.join(5)
        self.assertTrue(node.asked.startswith(b"POST / HTTP/1.1\r\n"), node.asked)
        self.assertTrue(answer.startswith(b"HTTP/1.1 200 OK\r\n"), answer)
        self.assertTrue(answer.endswith(b'"result": "0x7a69"}'), answer)

    def test_another_name_is_not_vouched_for(self):
        """The handshake fails on the guest side, so no node is ever asked."""
        with tempfile.TemporaryDirectory() as tmp:
            pem = dev_chain.chain_pem(tmp)
            guest, lane = socket.socketpair()
            proc = subprocess.Popen([sys.executable, "-I", dev_chain.__file__, "serve", "1", pem],
                                    stdin=lane, stdout=lane, stderr=lane)
            lane.close()
            ctx = guest_context()
            guest.settimeout(20)
            with self.assertRaises(ssl.SSLCertVerificationError):
                ctx.wrap_socket(guest, server_hostname="rpc.mainnet.example")
            guest.close()
            self.assertEqual(proc.wait(timeout=20), 1)


if __name__ == "__main__":
    unittest.main()

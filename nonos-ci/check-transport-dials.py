#!/usr/bin/env python3
# NONOS Operating System (AGPL-3.0-or-later)
"""The anonymity transports may open TCP connections under any network
choice (the gate of the net.core lets them), so they must open them only to the
the nodes of network: Tor directory authorities and relays, Nym
directory and gateway. A client destination crosses inside a circuit
(a RELAY_BEGIN, a sphinx packet), never as a dial of its own. This check
holds every dial in net.anon and net.nym to the list below, each with where
its address comes from; a new dial, a renamed import of the dial, or the
connect op used outside the TCP client fails it.

Usage: check-transport-dials.py [root]      check the tree
       check-transport-dials.py --selftest  also show planted dials caught
"""
import os
import re
import sys
import tempfile

TOP = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CRATES = ("userland/capsule_net_anon/src", "userland/capsule_net_nym/src")
# (file, the call as written): where its address comes from.
DIALS = {
    ("userland/capsule_net_anon/src/manager/dir_job/start.rs", "connect(tcp_port, address, dir_port)"):
        "a directory authority's address and DirPort (manager/dir_job/turn.rs names it)",
    ("userland/capsule_net_anon/src/link/socket.rs", "connect(port, address, or_port)"):
        "a relay's address and ORPort, from the verified consensus",
    ("userland/capsule_net_nym/src/gateway_client/ops.rs", "tcp_client::connect(tcp_port, gateway.ip, gateway.port)"):
        "a gateway from the verified topology, or set by net.admin, which no capsule holds",
    ("userland/capsule_net_nym/src/directory_sync/fetch_at.rs", "tcp_client::connect(tcp_port, ip, HTTPS_PORT)"):
        "one of the Nym directory host's addresses, authenticated as that host over TLS",
    ("userland/capsule_net_nym/src/directory_sync/http.rs", "tcp_client::connect(tcp_port, source.ip, source.port)"):
        "a built-in directory source",
}
CLIENT = re.compile(r"/tcp_client/")
CALL = re.compile(r"(?:tcp_client::)?\bconnect\s*\(")
IMPORTS_DIAL = re.compile(r"use\s+crate::tcp_client::(?:connect\b|\{[^}]*\bconnect\b)")
RENAMED = re.compile(r"tcp_client::(?:connect\s+as\b|\{[^}]*\bconnect\s+as\b)")
RAW_OP = re.compile(r"\bOP_CONNECT\b")


def balanced(text, m):
    """The call `m` starts, through its closing parenthesis."""
    depth, i = 0, m.end() - 1
    while i < len(text):
        depth += {"(": 1, ")": -1}.get(text[i], 0)
        if depth == 0:
            return text[m.start():i + 1]
        i += 1
    return text[m.start():]


def dials(root):
    """Every dial in the transports the list does not hold, as `file: text`."""
    found = []
    for crate in CRATES:
        for dirpath, _, files in os.walk(os.path.join(root, crate)):
            for name in files:
                if not name.endswith(".rs"):
                    continue
                rel = os.path.relpath(os.path.join(dirpath, name), root)
                with open(os.path.join(dirpath, name), encoding="utf-8") as f:
                    text = f.read()
                if CLIENT.search("/" + rel):
                    continue
                if RENAMED.search(text):
                    found.append(f"{rel}: the dial imported under another name")
                if RAW_OP.search(text):
                    found.append(f"{rel}: the connect op outside the TCP client")
                imported = bool(IMPORTS_DIAL.search(text))
                for m in CALL.finditer(text):
                    call = " ".join(balanced(text, m).split())
                    if not call.startswith("tcp_client::") and not imported:
                        continue
                    if (rel, call) not in DIALS:
                        found.append(f"{rel}: {call}")
    return found


PLANTED = {
    "userland/capsule_net_anon/src/server/socks/direct.rs":
        "use crate::tcp_client::{connect, send};\nfn go(p: u32, r: Req) { let _ = connect(p, r.ip, r.port); }\n",
    "userland/capsule_net_nym/src/server/handlers/out.rs":
        "fn go(p: u32, r: Req) { let _ = crate::tcp_client::connect(p, r.ip, r.port); }\n",
    "userland/capsule_net_anon/src/server/alias.rs":
        "use crate::tcp_client::connect as dial;\nfn go(p: u32) { let _ = dial(p, [1, 2, 3, 4], 80); }\n",
    "userland/capsule_net_nym/src/server/raw.rs": "const OP: u16 = OP_CONNECT;\n",
    "userland/capsule_net_anon/src/link/socket.rs":
        "use crate::tcp_client::{close, connect};\nfn s() { connect(port, address, or_port); }\n",
    "userland/capsule_net_anon/src/server/socks/request.rs": "pub fn connect(buf: &[u8]) -> u8 { 0 }\n",
}
WANT = ["userland/capsule_net_anon/src/server/alias.rs", "userland/capsule_net_anon/src/server/socks/direct.rs",
        "userland/capsule_net_nym/src/server/handlers/out.rs", "userland/capsule_net_nym/src/server/raw.rs"]


def selftest():
    with tempfile.TemporaryDirectory() as root:
        for rel, text in PLANTED.items():
            os.makedirs(os.path.dirname(os.path.join(root, rel)), exist_ok=True)
            with open(os.path.join(root, rel), "w") as f:
                f.write(text)
        got = sorted({line.split(":")[0] for line in dials(root)})
    if got != WANT:
        print(f"check-transport-dials selftest: caught {got}, want {WANT}", file=sys.stderr)
        return False
    return True


def main(argv):
    if argv[1:2] == ["--selftest"]:
        if not selftest():
            return 1
        argv = argv[:1]
    found = dials(argv[1] if len(argv) > 1 else TOP)
    for line in found:
        print(f"a transport dials outside its network's nodes: {line}", file=sys.stderr)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The local fork the wallet runners talk to, and nothing else.

Every JSON-RPC call of run.py and image.py goes through `post`, which
refuses any URL but http://127.0.0.1:PORT before a socket is opened. anvil
is started only on a free port, is given up as soon as it exits, and is
taken only once it answers chain 31337; a node that dies or garbles an
answer is a `Down` with the reason, never a hang. Results are written
whole or not at all."""

import json
import os
import re
import shutil
import socket
import subprocess
import time
import urllib.error
import urllib.request

LOCAL = re.compile(r"^http://127\.0\.0\.1:([0-9]{1,5})$")
CHAIN = "0x7a69"  # 31337
# The pool cases need the depth 26 shield pool on the fork: the block its
# whole runtime was read at and checked against its source, after its first
# deployment transaction (MAINNET_SHIELD_POOL, nonos_nox_config
# deploy/mainnet.rs), and the block tools/nonos_qemu/pool_run.sh forks at.
FORK_BLOCK = "26627896"
FORK_BLOCK_HEX = hex(int(FORK_BLOCK))


class NotLocal(ValueError):
    """An RPC URL that is not the local fork."""


class Down(RuntimeError):
    """The local node did not answer, or not as a node answers."""


def local(port):
    return f"http://127.0.0.1:{port}"


def refuse_unless_local(url):
    """The port of a local fork URL; NotLocal for anything else."""
    m = LOCAL.match(url)
    if not m or not 0 < int(m.group(1)) < 65536:
        raise NotLocal(f"{url}: only the local fork at http://127.0.0.1:PORT")
    return int(m.group(1))


def post(url, method, *params, timeout=30):
    """One call to the local fork; its result, or Down with why."""
    refuse_unless_local(url)
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method,
                       "params": list(params)}).encode()
    ask = urllib.request.Request(url, body, {"content-type": "application/json"})
    try:
        raw = urllib.request.urlopen(ask, timeout=timeout).read()
        answer = json.loads(raw)
    except (OSError, urllib.error.URLError, ValueError) as e:
        raise Down(f"{method}: the node did not answer ({e.__class__.__name__})") from e
    if not isinstance(answer, dict) or ("result" not in answer and "error" not in answer):
        raise Down(f"{method}: not a JSON-RPC answer")
    if "error" in answer:
        raise Down(f"{method}: {answer['error']}")
    return answer["result"]


def port_free(port):
    """Whether nothing listens on 127.0.0.1:port. The connections of a node
    stopped a moment ago still close there, which keeps no other from it."""
    with socket.socket() as s:
        s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        try:
            s.bind(("127.0.0.1", port))
        except OSError:
            return False
    return True


def anvil_up(url, port, wait_s=60.0, anvil=None):
    """anvil on `port`, a fork of mainnet read through url: (node, None),
    or (None, why) without starting anything that could be mistaken for it."""
    anvil = anvil or os.environ.get("NOX_ANVIL") or shutil.which("anvil")
    if not anvil:
        return None, "anvil not found"
    if not port_free(port):
        return None, f"port {port} is taken"
    node = subprocess.Popen(
        [anvil, "--port", str(port), "--chain-id", "31337", "--hardfork", "osaka",
         "--fork-url", url, "--fork-block-number", FORK_BLOCK,
         # A public node that asks for less is asked again, a second later at first.
         "--retries", "10", "--fork-retry-backoff", "1000"],
        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    until = time.monotonic() + wait_s
    while time.monotonic() < until:
        if node.poll() is not None:
            return None, f"anvil exited ({node.returncode}) before it answered"
        try:
            chain = post(local(port), "eth_chainId", timeout=2)
        except Down:
            time.sleep(0.2)
            continue
        if chain == CHAIN:
            return node, None
        stop(node)
        return None, f"the node on port {port} is chain {chain}, not 31337"
    stop(node)
    return None, f"anvil did not answer within {wait_s:.0f} s"


def stop(node, wait_s=10.0):
    """Stop a node this runner started, by force if it does not go."""
    if node is None or node.poll() is not None:
        return
    node.terminate()
    try:
        node.wait(timeout=wait_s)
    except subprocess.TimeoutExpired:
        node.kill()
        node.wait()


def write_whole(path, lines):
    """Write `lines` to path whole: a cut write leaves the last file."""
    part = path + ".part"
    with open(part, "w") as f:
        f.write("".join(line + "\n" for line in lines))
        f.flush()
        os.fsync(f.fileno())
    os.replace(part, path)

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What this machine learned of each crate, kept for one checkout and one
user and never inside the checkout: under XDG_CACHE_HOME (or ~/.cache),
in a directory named by the host, the user and the checkout's path, or
where NONOS_PROOFS_STATE says. A directory that would fall inside the
checkout is refused, and nothing is kept."""

import hashlib
import json
import os
import socket
import tempfile
from pathlib import Path


def directory(root, env=os.environ):
    root = Path(root).resolve()
    if env.get("NONOS_PROOFS_STATE"):
        d = Path(env["NONOS_PROOFS_STATE"])
    else:
        home = env.get("XDG_CACHE_HOME") or str(Path.home() / ".cache")
        key = f"{socket.gethostname()}\0{os.getuid()}\0{root}"
        d = Path(home) / "nonos-proofs" / hashlib.sha256(key.encode()).hexdigest()[:16]
    d = d.resolve()
    return None if d == root or d.is_relative_to(root) else d


def load(d, name):
    if d is None:
        return {}
    try:
        data = json.loads((d / name).read_text())
    except (OSError, ValueError):
        return {}
    return data if isinstance(data, dict) else {}


def save(d, name, data):
    """Write `name` whole or not at all."""
    if d is None:
        return
    d.mkdir(parents=True, exist_ok=True, mode=0o700)
    fd, tmp = tempfile.mkstemp(dir=d, prefix=f".{name}.")
    with os.fdopen(fd, "w") as f:
        json.dump(data, f, sort_keys=True, indent=1)
    os.replace(tmp, d / name)

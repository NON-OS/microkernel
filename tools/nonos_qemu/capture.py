# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Attach private capture filters to a booted guest through its QMP socket."""

import json
from pathlib import Path
import socket

from .machine import ingress_path


MAX_REPLY = 65536


def _message(stream):
    data = stream.readline(MAX_REPLY + 1)
    if not data or len(data) > MAX_REPLY:
        raise ValueError("capture monitor sent an invalid reply")
    message = json.loads(data)
    if not isinstance(message, dict):
        raise ValueError("capture monitor reply is not an object")
    return message


def _request(stream, name, arguments=None):
    command = {"execute": name}
    if arguments is not None:
        command["arguments"] = arguments
    stream.write(json.dumps(command).encode() + b"\n")
    stream.flush()
    for _ in range(64):
        reply = _message(stream)
        if "return" in reply:
            return
        if "event" not in reply:
            raise ValueError(f"capture monitor refused {name}")
    raise ValueError(f"capture monitor did not answer {name}")


class Capture:
    """The output path and duration of a capture owned by one boot."""

    def __init__(self, qmp, output, seconds):
        self.qmp = qmp
        self.output = output
        self.seconds = seconds

    def start(self):
        """Attach both fresh filters or raise before starting the timer."""
        outputs = (self.output, ingress_path(self.output))
        if any(Path(path).exists() or Path(path).is_symlink() for path in outputs):
            raise ValueError("capture output already exists")
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as monitor:
            monitor.settimeout(10)
            monitor.connect(self.qmp)
            with monitor.makefile("rwb") as stream:
                if "QMP" not in _message(stream):
                    raise ValueError("capture monitor did not greet")
                _request(stream, "qmp_capabilities")
                for name, queue, path in zip(("egress0", "ingress0"), ("rx", "tx"), outputs):
                    _request(stream, "object-add", {"qom-type": "filter-dump", "id": name,
                                                     "netdev": "net0", "queue": queue, "file": path})

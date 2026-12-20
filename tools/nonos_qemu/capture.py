# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Attach private capture filters to a booted guest through its QMP socket."""

from contextlib import contextmanager
import json
from pathlib import Path
import socket
import time

from .link_change import Schedule, after_path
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


def _dumps(stream, tag, egress):
    """Attach the egress and ingress filter-dump pair that writes `egress`."""
    for name, queue, path in ((f"egress{tag}", "rx", egress), (f"ingress{tag}", "tx", ingress_path(egress))):
        _request(stream, "object-add", {"qom-type": "filter-dump", "id": name,
                                         "netdev": "net0", "queue": queue, "file": path})


@contextmanager
def _monitor(qmp):
    """One QMP session, past the greeting and capabilities. The socket serves
    one client at a time, so each use opens and closes its own."""
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as monitor:
        monitor.settimeout(10)
        monitor.connect(qmp)
        with monitor.makefile("rwb") as stream:
            if "QMP" not in _message(stream):
                raise ValueError("capture monitor did not greet")
            _request(stream, "qmp_capabilities")
            yield stream


class Capture:
    """The output path and duration of a capture owned by one boot, and the
    link changes (link_change.py) made while it runs."""

    def __init__(self, qmp, output, seconds, links=(), clock=time.monotonic):
        self.qmp = qmp
        self.output = output
        self.seconds = seconds
        self.clock = clock
        self.links = Schedule(links, output, time.time) if links else None
        self.began = None

    def start(self):
        """Attach both fresh filters or raise before starting the timer, and
        refuse any file this capture or its link changes would write."""
        links = self.links.outputs() if self.links else []
        written = links[:1] + [p for o in [self.output] + links[1:] for p in (o, ingress_path(o))]
        if any(Path(path).exists() or Path(path).is_symlink() for path in written):
            raise ValueError("capture output already exists")
        with _monitor(self.qmp) as stream:
            _dumps(stream, "0", self.output)
        self.began = self.clock()

    def tick(self):
        """Make the link changes now due, or raise if QEMU refuses one."""
        if self.links is None:
            return
        offset = self.clock() - self.began
        for up in self.links.due(offset):
            after = after_path(self.output, self.links.returns() + 1) if up else None
            with _monitor(self.qmp) as stream:
                if after:
                    _dumps(stream, f"up{self.links.returns() + 1}", after)
                _request(stream, "set_link", {"name": "net0", "up": up})
            self.links.note(up, offset, after)

    def complete(self):
        """Whether every link change asked for was made."""
        return self.links is None or self.links.complete()

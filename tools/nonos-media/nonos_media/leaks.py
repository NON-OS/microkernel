# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Text that must never reach a delivered film: a host name, a path, an
address, a prompt naming a user or a machine, or a development key notice.
scan() reads every text a film carries (captions, the manifest, the edit,
the step scripts typed into the guest) and each frame text the optional OCR
pass found (`media check --ocr`, tesseract on the build host). The host
names and users to look for come from the machine that built the film
(own_names) as well as the fixed patterns, so a name never seen before is
still caught on the machine it belongs to."""

import getpass
import re
import socket

# The guest the films show: its user and its machine name, the only ones a
# frame may hold (scenes/README.md sets them at first boot).
GUEST_USER = "nonos"
GUEST_HOST = "nonos"

PATTERNS = [
    ("ipv4", re.compile(r"\b(?:(?:25[0-5]|2[0-4]\d|1?\d?\d)\.){3}(?:25[0-5]|2[0-4]\d|1?\d?\d)\b")),
    ("ipv6", re.compile(r"\b(?:[0-9a-f]{1,4}:){4,7}[0-9a-f]{1,4}\b", re.I)),
    ("host path", re.compile(r"(?<![\w/])/(?:home|Users|root|tmp|var|nix/store|mnt|srv)/[\w.\-]+")),
    ("windows path", re.compile(r"\b[A-Z]:\\\\?[\w]")),
    ("prompt", re.compile(r"\b[\w.\-]+@[\w.\-]+[:~]\S*[$#]")),
    ("email", re.compile(r"\b[\w.+\-]+@[\w\-]+\.[\w.\-]+\b")),
    ("dev key", re.compile(r"dev(elopment)?[\s_-]*(signing\s*)?key|DEV KEY|unsigned|insecure key", re.I)),
    ("serial host", re.compile(r"\bqemu-system|\bkvm-host|\bbuild host\b", re.I)),
]
# A guest path in a caption or step is no leak: the guest has its own tree.
GUEST_PATHS = re.compile(r"^/(?:home/nonos|root/m\.db|tmp/out)\b")


def own_names():
    """This machine name and this user, the names a frame must not show."""
    names = set()
    for n in (socket.gethostname(), socket.getfqdn(), getpass.getuser()):
        n = (n or "").strip()
        if n and n.lower() not in ("localhost", GUEST_USER, "root") and len(n) >= 3:
            names.add(n)
    return names


def scan(text, where="", names=()):
    """Each leak in `text` as (where, kind, the text found)."""
    found = []
    for kind, pat in PATTERNS:
        for m in pat.finditer(text):
            s = m.group(0)
            if kind == "host path" and GUEST_PATHS.match(s):
                continue
            found.append((where, kind, s))
    low = text.lower()
    for n in names:
        if re.search(r"(?<![\w])" + re.escape(n.lower()) + r"(?![\w])", low):
            found.append((where, "machine or user name", n))
    return found


def scan_files(paths, names=None):
    names = own_names() if names is None else names
    out = []
    for p in paths:
        out += scan(open(p, encoding="utf-8", errors="replace").read(), str(p), names)
    return out

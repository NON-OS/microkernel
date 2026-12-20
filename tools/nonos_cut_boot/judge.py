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
"""What the serial text of a boot after a power cut says about the data
volume. The boot that follows a cut must open the volume, stream the
256 MiB probe file of capsule_records again and read it back, and say
`[RECORD] done`; a refusal, a panic or a skipped figure fails it.

The kernel says `[DATA] volume open:` when it opens the volume on disk
(src/fs/blockfs_volume/opened.rs) and `[DATA] refused with EIO:` when a
data call fails on it (src/syscall/microkernel/data/errno.rs). The probe
prints one `[RECORD]` line for each figure, or `skipped <why>`
(userland/capsule_records/src/disk.rs)."""

import re

from nonos_records import parse

OPEN = "[DATA] volume open:"
REFUSED = "[DATA] refused with EIO"
PANIC = re.compile(r"KERNEL PANIC|\[PANIC")
# The last figure before the probe writes to the volume (capsule_records
# src/run.rs): a cut is timed from this line.
BEFORE_DISK = "virtio_net_tcp_throughput"
WRITE, READ = "storage_seq_write", "storage_seq_read"


def why_not_whole(text):
    """Why the boot did not find the volume whole after a cut, or None."""
    if PANIC.search(text):
        return "the kernel panicked"
    for line in text.splitlines():
        if REFUSED in line:
            return line[line.find(REFUSED):].strip()
    if OPEN not in text:
        return "the volume never opened on disk"
    lines, done = parse.record_lines(text)
    figures = {line.split()[1]: line for line in lines if len(line.split()) > 2}
    for name in (WRITE, READ):
        line = figures.get(name)
        if line is None:
            return f"no {name} line"
        if " skipped " in line:
            return line
    if not done:
        return "the probe never said done"
    return None


def write_seconds(text):
    """How long the probe took to stream its file, from the rate it printed,
    or None: the window a cut is drawn from."""
    for line in parse.record_lines(text)[0]:
        m = parse.FIGURE.match(line)
        if m and m.group(1) == WRITE and m.group(3) == "MiB/s" and float(m.group(2)) > 0:
            return 256 / float(m.group(2))
    return None

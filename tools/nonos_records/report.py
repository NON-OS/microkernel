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
"""the parts of records.json: one set of boots reduced to its records, and the
storage the figures were taken on."""

from nonos_records import parse

# Both kinds of boot give the volume a virtio-blk disk: the live data disk,
# and the installed disk on the target=virtio-blk lane.
DISK = "virtio-blk"


def section(boots, qemu):
    """The boots' runs, the median of each record, the figures no boot took, and
    what the storage figures measured: `ram` when any boot held the data
    volume in memory, where they measure no disk."""
    records, skipped = parse.summarize(boots)
    in_memory = any(b["volume_in_memory"] for b in boots)
    return {
        "qemu": qemu,
        "runs": [{"run": i + 1, "done": b["done"], "volume_in_memory": b["volume_in_memory"],
                  "lines": b["lines"],
                  # Each `linux true` status and its ms from spawn to exit.
                  "linux_true": b["launches"]}
                 for i, b in enumerate(boots)],
        "records": records, "skipped": skipped,
        # A live boot holds the data volume in RAM: storage figures then
        # measure no disk, and the line of the kernel says so.
        "data_volume_in_memory": in_memory,
        "storage": "ram" if in_memory else DISK,
    }

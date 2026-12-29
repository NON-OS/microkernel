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
"""The real tree read end to end: its parsers agree with what the kernel says.
Read by cap_audit_selftest."""

import cap_audit
import cap_audit_kernel as kern


def check_tree(root):
    """The real tree parses, and its parsers agree with what the kernel says."""
    gates = kern.syscall_gates(root)
    assert gates["MMAP"].kind == "all" and gates["MMAP"].names == {"Memory"}
    assert gates["MDLS"].kind == "all" and gates["MDLS"].names == {"DeviceEnum"}
    # MkDriveProof answers a ForeignExec loader, but reading the drive stays
    # the drive rights' alone: ForeignExec never reaches MkDriveRead.
    assert gates["MDVR"].names == {"DrivePackages", "DriveModels"}, gates["MDVR"].names
    assert "ForeignExec" not in gates["MDVR"].names
    assert gates["MDVP"].kind == "any" and gates["MDVP"].names == {"DrivePackages", "ForeignExec"}
    assert gates["MENR"].kind == "any" and gates["MENR"].names == {"DeviceSecret", "Enrol"}
    assert gates["MDBG"].strength == kern.DIAGNOSTIC
    kern.handler_gates(root)
    names, _ = kern.network_services(root)
    assert "net.tcp" in names and "net.socks5" in names, names
    reports = cap_audit.audit(root)
    assert len(reports) >= 90, len(reports)
    for r in reports:
        for b in r["bits"]:
            if b["status"] != "no evidence":
                assert b["evidence"], f"{r['capsule']} {b['name']} credited with no site"
    acls = kern.service_acls(root, {"vfs": "vfs_pool", "driver-virtio-blk": "driver.virtio_blk0"})
    assert any(4104 in a.ports and a.names == {"FileSystem"} for a in acls), "vfs gate not read"
    bits = kern.bits(root)
    sandbox, _ = kern.tool_sandbox(root, bits)
    assert sandbox & bits["FileSystem"], "the tool sandbox no longer holds FileSystem"
    tools = [r for r in reports if r["sandbox"]]
    assert len(tools) >= 7 and all(not r["sandbox"]["lacks"] and not r["sandbox"]["vfs_unheld"]
                                   for r in tools), [r["sandbox"] for r in tools]
    pm = next(r for r in reports if r["capsule"] == "process-manager")
    assert not [m for m in pm["missing"] if m["needs"] == "FileSystem"], \
        "the table of critical names of process-manager was read as a call to vfs"
    # The keep role, which feeds the data volume, is the linux capsule's
    # alone: the box builds the shared tree without it (box-only), so no
    # call of the box reaches StreamImport, and linux still does.
    box = next(r for r in reports if r["capsule"] == "linux_box")
    assert not [m for m in box["missing"] if m["needs"] == "StreamImport"], box["missing"]
    sites = [e["at"] for b in box["bits"] for e in b["evidence"]]
    assert not [s for s in sites if "/keep/volume.rs" in s or "/keep/serve.rs" in s], sites
    linux = next(r for r in reports if r["capsule"] == "linux")
    fed = next(b for b in linux["bits"] if b["name"] == "StreamImport")
    assert any("/keep/volume.rs" in e["at"] for e in fed["evidence"]), fed
    return len(reports)

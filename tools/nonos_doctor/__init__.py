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

"""What make doctor reads of the machine past Nix and KVM: free disk where
the checkout is, the cores a boot is given, and the host ports a forwarded
boot listens on. Each line is ok or note; none of these stops a build."""

import os
import shutil
import socket
import sys

# tools/kvm-host/gate.sh stops below this many GB free.
GATE_FREE_GB = 70
# QEMU_SMP of mk/10-qemu.mk and the gate's boots.
BOOT_CORES = 4
# QEMU_HOST_SSH_PORT and QEMU_HOST_HTTP_PORT of mk/10-qemu.mk (hostfwd).
PORTS = (2222, 8080)


def disk_line(free_bytes):
    gb = free_bytes // (1 << 30)
    if gb >= GATE_FREE_GB:
        return f"ok    {gb} GB free, enough for the release gate"
    return f"note  {gb} GB free: tools/kvm-host/gate.sh stops below {GATE_FREE_GB} GB"


def cores_line(cores):
    if cores >= BOOT_CORES:
        return f"ok    {cores} cores, a boot takes {BOOT_CORES}"
    return f"note  {cores} cores: a boot takes {BOOT_CORES} (QEMU_SMP), so it shares them with the build"


def port_free(port, host="localhost"):
    s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    try:
        s.bind((host, port))
        return True
    except OSError:
        return False
    finally:
        s.close()


def ports_line(free):
    taken = [p for p, ok in free if not ok]
    if not taken:
        return f"ok    ports {', '.join(str(p) for p, _ in free)} free for a forwarded boot"
    return (f"note  port {', '.join(map(str, taken))} in use: a hostfwd boot needs "
            "QEMU_HOST_SSH_PORT=... QEMU_HOST_HTTP_PORT=...")


def lines(root):
    return [disk_line(shutil.disk_usage(root).free), cores_line(os.cpu_count() or 1),
            ports_line([(p, port_free(p)) for p in PORTS])]


def main():
    print("\n".join(lines(os.getcwd())))
    return 0


if __name__ == "__main__":
    sys.exit(main())

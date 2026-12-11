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
"""Every command the lane runs, as argument lists, so a test can read them
without running them. The bridge has no address on the host and carries
no default route; vault and the client namespace are its only members, and
the one DHCP server, inside the namespace, hands vault its address with no
router and no name server. Names resolve from a hosts file the namespace
alone sees: there is no DNS on the lane at all."""

from dataclasses import dataclass


@dataclass(frozen=True)
class Lane:
    bridge: str = "nshlane0"
    tap: str = "nshvault0"
    netns: str = "nsh-client"
    veth_ns: str = "nshcli0"
    veth_br: str = "nshcli0br"
    subnet: str = "10.77.0"
    vault_mac: str = "52:54:00:4e:53:01"
    vault_name: str = "vault.lane"
    port: int = 2222

    @property
    def vault_ip(self):
        return f"{self.subnet}.2"

    @property
    def client_ip(self):
        return f"{self.subnet}.3"


def up(l=Lane()):
    """Make the bridge, the vault tap, the namespace and its link, in order."""
    ns = ["ip", "netns", "exec", l.netns]
    return [
        ["ip", "link", "add", l.bridge, "type", "bridge"],
        ["ip", "tuntap", "add", "dev", l.tap, "mode", "tap"],
        ["ip", "link", "set", l.tap, "master", l.bridge],
        ["ip", "netns", "add", l.netns],
        ["ip", "link", "add", l.veth_br, "type", "veth", "peer", "name", l.veth_ns],
        ["ip", "link", "set", l.veth_ns, "netns", l.netns],
        ["ip", "link", "set", l.veth_br, "master", l.bridge],
        ns + ["ip", "addr", "add", f"{l.client_ip}/24", "dev", l.veth_ns],
        ns + ["ip", "link", "set", "lo", "up"],
        ns + ["ip", "link", "set", l.veth_ns, "up"],
        ["ip", "link", "set", l.veth_br, "up"],
        ["ip", "link", "set", l.tap, "up"],
        ["ip", "link", "set", l.bridge, "up"],
    ]


def down(l=Lane()):
    """Undo `up`; each step may find its part already gone."""
    return [
        ["ip", "netns", "del", l.netns],
        ["ip", "link", "del", l.veth_br],
        ["ip", "link", "del", l.tap],
        ["ip", "link", "del", l.bridge],
    ]


def dhcp(l=Lane(), leases="/run/nsh-lane.leases"):
    """dnsmasq in the namespace: DHCP for vault alone, by its MAC, with no
    router (option 3) and no name server (option 6), and no DNS (port 0)."""
    return ["ip", "netns", "exec", l.netns, "dnsmasq", "--keep-in-foreground",
            "--port=0", f"--interface={l.veth_ns}", "--bind-interfaces",
            f"--dhcp-range={l.vault_ip},static", f"--dhcp-host={l.vault_mac},{l.vault_ip}",
            "--dhcp-option=3", "--dhcp-option=6", f"--dhcp-leasefile={leases}",
            "--no-resolv", "--no-hosts"]


def hosts(l=Lane()):
    """The hosts file bind-mounted for the namespace: vault, and nothing else."""
    return f"127.0.0.1 localhost\n{l.vault_ip} {l.vault_name}\n"


def client_policy(nsh_enrol, key, fleet, serial, authority, releases, out, l=Lane()):
    """nsh-enrol client-policy for the lane: vault by name at its lane address
    and port, so a client given `--policy` dials it with no hosts file and no
    name lookup (docs/nsh/nsh-v1-client-policy.md)."""
    return [nsh_enrol, "client-policy", "--key", key, "--fleet", fleet, "--serial", str(serial),
            "--authority", authority, "--releases", releases,
            "--host", f"{l.vault_name}={l.vault_ip}@{l.port}", "--out", out]


def vault_extra(l=Lane()):
    """NONOS_QEMU_EXTRA for vault, booted with --net off: its one NIC, on the
    tap, with the MAC the DHCP server knows. No user network exists."""
    return (f"-device virtio-net-pci,netdev=lane0,mac={l.vault_mac} "
            f"-netdev tap,id=lane0,ifname={l.tap},script=no,downscript=no")


def vault(image, out, steps, l=Lane()):
    """nonos-drive for vault: the image, its software TPM, setup walked by
    `steps`, and the NIC on the lane."""
    return (["tools/nonos-drive", "--image", image, "--out", out, "--steps", steps,
             "--qemu-arg=--net", "--qemu-arg=off"], {"NONOS_QEMU_EXTRA": vault_extra(l)})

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

"""Pulling a device out of the running machine, a USB stick or a headset:
QEMU removes the device by its id (QMP device_del), and the
guest sees it leave its port. The lane gives each device it adds an id.
Plugging one in is QMP device_add, with the driver and properties a
-device option would take (usb-kbd,bus=xhci.0,id=lane-usb-kbd).
A network device's link is taken down and up again by its netdev's name,
net0 on every machine nonos-qemu starts with a card."""


def unplug(q, ident):
    """Remove device `ident`; say whether QEMU took it. False when QEMU
    refused, as it does for an id it does not have."""
    reply = q.cmd("device_del", id=ident)
    ok = "error" not in reply
    print(f"  unplug {ident}: {'done' if ok else reply['error'].get('desc', reply['error'])}",
          flush=True)
    return ok


def power(q, what):
    """Press the machine's power button (QMP system_powerdown), the ACPI
    button NONOS reads; say whether QEMU took it. `what` is "button", the
    one thing this presses."""
    if what != "button":
        print(f"  power {what!r}: only the button is pressed", flush=True)
        return False
    reply = q.cmd("system_powerdown")
    ok = "error" not in reply
    print(f"  power button: {'pressed' if ok else reply['error'].get('desc', reply['error'])}",
          flush=True)
    return ok


# The words a -device option takes for a flag, as QMP takes them.
FLAGS = {"on": True, "off": False, "true": True, "false": False}


def plug(q, spec):
    """Add the device `spec` names, DRIVER,PROP=VALUE,...; say whether QEMU
    took it. False when QEMU refused, or a property has no =. A value of on,
    off, true or false goes as a boolean, which QMP takes for a flag such as
    removable and refuses as text; any other value goes as text, as the
    bus, port and id of a USB device do."""
    driver, *props = spec.split(",")
    args = {"driver": driver}
    for prop in props:
        name, eq, value = prop.partition("=")
        if not name or not eq:
            print(f"  plug {spec}: {prop!r} is not PROP=VALUE", flush=True)
            return False
        args[name] = FLAGS.get(value, value)
    reply = q.cmd("device_add", **args)
    ok = "error" not in reply
    print(f"  plug {spec}: {'done' if ok else reply['error'].get('desc', reply['error'])}",
          flush=True)
    return ok


def link(q, arg):
    """Take the link of network device NAME up or down, as a cable put in or
    pulled out (the monitor's set_link, through QMP, whose own set_link takes
    an argument `name` that Qmp.cmd keeps for the command): `arg` is NAME:up
    or NAME:down. False when QEMU refused, which the monitor says as text,
    or `arg` names no state."""
    name, _, state = arg.rpartition(":")
    if not name or state not in ("up", "down"):
        print(f"  link {arg}: not NAME:up or NAME:down", flush=True)
        return False
    line = f"set_link {name} {'on' if state == 'up' else 'off'}"
    reply = q.cmd("human-monitor-command", **{"command-line": line})
    said = reply["error"].get("desc", "") if "error" in reply else str(reply.get("return", ""))
    ok = "error" not in reply and not said.strip()
    print(f"  link {name} {state}: {'done' if ok else said.strip()}", flush=True)
    return ok

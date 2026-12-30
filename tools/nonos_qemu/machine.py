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

"""The QEMU command line, one device at a time. These are the devices
mk/10-qemu.mk always gave the image."""

import os
import platform

INSTALL_TARGET_GB = 8


def accel():
    """KVM where /dev/kvm opens read-write on an x86_64 host, the hypervisor
    framework on an Intel Mac, the emulator otherwise: an arm64 host, Apple
    silicon included, virtualizes arm64 guests only. Under TCG the CPU is
    emulated, so it is `max`."""
    if platform.machine() == "x86_64" and os.access("/dev/kvm", os.R_OK | os.W_OK):
        return ["-accel", "kvm", "-cpu", "host,+rdrand,+rdseed"]
    if platform.system() == "Darwin" and platform.machine() == "x86_64":
        return ["-accel", "hvf", "-cpu", "host,+rdrand,+rdseed"]
    # Emulated: one host thread per guest CPU, and a translation cache large
    # enough that the inner loops of a model stay translated. AVX2 is left out:
    # the emulator reads every lane of a masked load (vpmaskmovd), so a lane
    # a real CPU skips can fault, and the image code of Qt relies on the skip.
    return ["-accel", "tcg,thread=multi,tb-size=1024", "-cpu", "max,-avx2"]


def cpus(asked):
    """The CPUs of the guest: as asked, else eight, or every core this machine has
    when it has fewer. Every profile is built with SMP on, and a model or a
    proof uses every core it is given. Emulated, each guest CPU runs on its
    own host thread, so more of them is the largest speed-up there."""
    if asked > 0:
        return asked
    return max(1, min(8, os.cpu_count() or 1))


# The window a recording films (nonos-drive --record): GTK on the X display
# in DISPLAY, the whole screen, the guest scaled to it, and no menu bar.
SHOWN = "gtk,zoom-to-fit=on,full-screen=on,show-menubar=off"


def display(headless, shown=False, vnc=None):
    """No display at all, the window a recording films (`shown`), a VNC
    server on 127.0.0.1:(5900+vnc) for a remote viewer (vnc_secret below sets
    its password), or a window to use."""
    if headless:
        return ["-display", "none"]
    if shown:
        return ["-vga", "none", "-display", SHOWN]
    if vnc is not None:
        return ["-display", "none", "-vnc", f"127.0.0.1:{vnc},password-secret=vncpw0,lossy=on"]
    ui = "cocoa" if platform.system() == "Darwin" else "gtk"
    return ["-vga", "none", "-display", f"{ui},zoom-to-fit=on"]


def vnc_secret(password):
    """The VNC password display() names, as a QEMU secret object: never a
    bare password=on, which (the set_password of QEMU aside) takes none."""
    return ["-object", f"secret,id=vncpw0,data={password}"]


def serial(path, to_file):
    """The serial console to the file at `path`, as a drive reads it, or to
    this terminal with the monitor beside it."""
    return ["-serial", f"file:{path}"] if to_file else ["-serial", "mon:stdio"]


def firmware(code, vars_copy):
    return ["-drive", f"if=pflash,format=raw,unit=0,readonly=on,file={code}",
            "-drive", f"if=pflash,format=raw,unit=1,file={vars_copy}"]


def disks(boot, target, installed, usb=False, data="virtio-blk-pci", usb_data=False, cache=None, target_dev=None,
          throttle=None):
    """What the image boots from: the stick alone, or (a pair) the ESP as a
    FAT drive with the virtio data disk; and the NVMe disk the installer
    writes to, on NVMe or a target= lane `target_dev`; alone when installed.
    With `usb` the stick is left to `usb_stick`, plugged into the xHCI
    controller as real hardware sees it. `data` is the device of the data disk:
    virtio-blk, or those of a data= lane. With `usb_data` the data disk gets no
    device here: `usb_data_disk` gives it one on the xHCI controller, and
    must follow `devices`, which makes that controller. `cache` is the data
    the QEMU cache mode of the disk, QEMU (host-cached) when None; "none" reads
    the disk with O_DIRECT, so the page cache of the host holds none of it.
    `throttle`, bytes a second, holds the data disk to that rate read and
    written together (QEMU throttling.bps-total), as a slow disk is."""
    if installed or (usb and not isinstance(boot, tuple)):
        args = []
    elif isinstance(boot, tuple):
        esp_dir, data_disk = boot
        args = ["-drive", f"format=raw,file=fat:rw:{esp_dir}", "-drive", f"file={data_disk},if=none,id=vd0,format=raw" + (f",cache={cache}" if cache else "")
                + (f",throttling.bps-total={throttle}" if throttle else "")]
        if not usb_data:
            args += ["-device", f"{data},drive=vd0"]
    else:
        args = ["-drive", f"format=raw,file={boot}"]
    if target:
        args += ["-drive", f"file={target},if=none,id=tgt,format=raw", "-device", f"{target_dev or 'nvme,serial=NONOS-TARGET'},drive=tgt"]
    return args


def usb_data_disk(pull=False):
    """The data disk (drive vd0) as USB mass storage on the xHCI controller,
    so the store is served by driver.xhci0 and driver.usb_msc0. QEMU wants
    the controller made first, so this goes after `devices`. `pull`, the
    usb-data-pull lane, gives it an id a row can pull it by."""
    return ["-device", "usb-storage,bus=xhci.0,drive=vd0,removable=on" + (",id=lane-usb-data" if pull else "")]


def usb_stick(path, block_size=512, pull=False):
    """A USB mass-storage stick on the xHCI controller `devices` adds, first
    to boot: driver.xhci0 and driver.usb_msc0 serve it, not a disk driver of
    the kernel. A `block_size` past 512 gives it logical blocks of that
    many bytes, as a 4Kn drive in a USB case has. `pull`, from the
    usb-stick-pull lane, gives it an id a row can pull it by."""
    stick = "usb-storage,bus=xhci.0,drive=usbstick,removable=on,bootindex=0" + (",id=lane-usb-stick" if pull else "")
    if block_size != 512:
        stick += f",logical_block_size={block_size},physical_block_size={block_size}"
    return ["-drive", f"file={path},if=none,id=usbstick,format=raw", "-device", stick]


def capture_folder(path):
    """The folder of the capture at `path`: QEMU opens the file and makes no
    folder for it, and a machine whose capture has none never starts."""
    os.makedirs(os.path.dirname(path) or ".", exist_ok=True)


def ingress_path(path):
    """Where `capture` writes what the network sent the guest, beside `path`."""
    root, ext = os.path.splitext(path)
    return root + "-in" + (ext or ".pcap")


def capture(path):
    """Two filter-dumps on net0. queue=rx is the receive queue of the netdev, so
    every frame the guest sent and nothing else, to `path` (the egress the
    judge reads); queue=tx is what the network sent the guest, to
    ingress_path(path), read only for relays. A comma in an option value is
    written twice, or QEMU takes it as the next option."""
    def esc(p):
        return p.replace(",", ",,")

    return ["-object", f"filter-dump,id=egress0,netdev=net0,queue=rx,file={esc(path)}",
            "-object", f"filter-dump,id=ingress0,netdev=net0,queue=tx,file={esc(ingress_path(path))}"]


def audio():
    return "coreaudio" if platform.system() == "Darwin" else "none"


def forward(spec):
    """A `HOST:GUEST` port pair for `--forward`, each 1 to 65535, or None."""
    parts = spec.split(":")
    if len(parts) != 2 or not all(p.isdigit() for p in parts):
        return None
    host, guest = int(parts[0]), int(parts[1])
    return (host, guest) if 0 < host < 65536 and 0 < guest < 65536 else None


def netdev(forwards, isolated=False, extra=""):
    """The user-mode network, with each forward bound to the host loopback
    only, so the listener of a guest is never reachable from another machine.
    `isolated` keeps the guest inside it: QEMU still answers DHCP and the
    forwards still reach the guest, but nothing the guest sends leaves the
    host, so a boot cannot depend on what the internet answers. `extra` is
    options a lane adds, already escaped: --dev-chain (dev_chain.py)."""
    restrict = ",restrict=on" if isolated else ""
    return ("user,id=net0" + restrict + "".join(f",hostfwd=tcp:127.0.0.1:{h}-:{g}" for h, g in forwards)
            + extra)


# The second card of a lab image (profile lab): a virtio-net at 00:10.0, the
# location the image is built to pin (nonos.toml [lab] nic), on a user network
# of its own whose host, 10.9.0.2, answers for this machine loopback
# listeners. QEMU gives a device with no addr the lowest free slot as it reads
# it, so the lab card sits well past the slots the machine other devices
# take, and the uplink is pinned beside it: at 00:0f.0, found before the lab
# card, or with `first` at 00:11.0, found after it. The bus is walked by slot,
# so the two orders are the two a driver that took cards by order could get
# wrong.
LAB_SLOT = 0x10
LAB_NET = "user,id=lab0,net=10.9.0.0/24,host=10.9.0.2,dhcpstart=10.9.0.15"


def lab_card(first):
    """The lab card device and network, and the slot of the uplink."""
    card = ["-device", f"virtio-net-pci,netdev=lab0,addr={LAB_SLOT:#x}", "-netdev", LAB_NET]
    return card, LAB_SLOT + (1 if first else -1)


def devices(net, tpm_sock, qmp, swaps=None, forwards=(), size=(1920, 1080), lab=None, net_extra=""):
    """`swaps`, a lane (lanes.py), puts a model in place of the virtio GPU,
    the virtio NIC or tpm-crb, or takes the HDA away. `forwards` are (host, guest) TCP ports. `lab`,
    "after" or "first", adds the second card of a lab image (lab_card).
    `net_extra` goes on the uplink network (netdev)."""
    swap = swaps or {}
    gpu = swap.get("gpu", f"virtio-vga,vectors=0,edid=on,xres={size[0]},yres={size[1]}")
    # Always -vga none: q35 adds a standard VGA (1234:1111, which driver.bga
    # takes) of its own unless a VGA-class device is named, and ramfb or
    # bochs-display is none. The display a lane names is then the only one;
    # gpu=none names none at all.
    args = ["-vga", "none"] + ([] if gpu == "none" else ["-device", gpu]) + \
        ["-device", "qemu-xhci,id=xhci", "-device", "virtio-rng-pci"]
    card, uplink_slot = lab_card(lab == "first") if lab else ([], None)
    if lab == "first":
        args += card
    if net in ("nat", "isolated"):
        at = f",addr={uplink_slot:#x}" if uplink_slot else ""
        args += ["-device", f"{swap.get('nic', 'virtio-net-pci')},netdev=net0{at}",
                 "-netdev", netdev(forwards, isolated=net == "isolated", extra=net_extra)]
    else:
        # No NIC at all: without this, q35 adds its default e1000e.
        args += ["-nic", "none"]
    if lab == "after":
        args += card
    if tpm_sock:
        args += ["-chardev", f"socket,id=chrtpm,path={tpm_sock}", "-tpmdev", "emulator,id=tpm0,chardev=chrtpm",
                 "-device", f"{swap.get('tpm', 'tpm-crb')},tpmdev=tpm0"]
    if swap.get("sound") != "none":
        args += ["-audiodev", f"{audio()},id=snd0", "-device", "intel-hda", "-device", "hda-duplex,audiodev=snd0"]
    if qmp:
        args += ["-qmp", f"unix:{qmp},server,nowait"]
    return args

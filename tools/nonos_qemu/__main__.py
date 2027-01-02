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

"""nix run .#qemu [-- options]: boot the image the seal wrote.

  nix run .#qemu                          the sealed image, in a window
  nix run .#qemu -- --tpm                 with a software TPM (measured boot)
  nix run .#qemu -- --fresh --model auto  a new data disk carrying the Qwen tier
                                          setup picks for the memory (--model
                                          small, qwen3-4b ... names one), each
                                          imported on its first use
  nix run .#qemu -- --stick               the sealed stick alone, as hardware
                                          boots it (no data volume)
  nix run .#qemu -- --stick --usb         that stick on a USB port, served by
                                          driver.xhci0 and driver.usb_msc0
  The data disk is kept between boots, and the encrypted volume with it; a
  new seal or --fresh starts it again from the sealed image.
  nix run .#qemu -- --install-target      with a blank NVMe disk to install to
  nix run .#qemu -- --stick --install-target 16
                                          that disk at 16 GiB beside the whole
                                          stick, whose tools partition the
                                          installer copies (install_target.py)
  nix run .#qemu -- --installed           the installed disk alone
  nix run .#qemu -- --lane nic=e1000e --lane emmc
                                          device lanes, to boot a driver (lanes.py)
  nix run .#qemu -- --dev-chain           a development image with Local dev
                                          chain served by the anvil node on
                                          127.0.0.1:8545 (dev_chain.py)
  nix run .#qemu -- --headless --timeout 300 --expect '\\[BOOT-ATTEST\\].*enrolled'
                                          a boot smoke: passes when every
                                          pattern is on the serial console
  nix run .#qemu -- --esp target/esp --data-disk target/qemu-virtio-blk.img
                                          an image of your own, as make
                                          boot-image starts it
  nix run .#qemu -- --arch aarch64 --image target/esp-aarch64
                                          QEMU virt with edk2, a virtio GPU at
                                          --size and virtio input (arm.py);
                                          --lane gpu=gop-only: no GPU, the
                                          framebuffer edk2 leaves alone;
                                          --lane usb: keyboard, tablet and an
                                          --image file on an xHCI controller
  DISPLAY=:99 nix run .#qemu -- --shown   full screen on that X display, with
                                          no menu bar, the serial to --serial:
                                          what nonos-drive --record films"""

import os
import sys

from . import arm, options, x86

TARGET = "target/qemu"


def screen(a):
    """Return the requested width and height, or the default screen size."""
    if a.size:
        w, h = a.size.lower().split("x")
        return int(w), int(h)
    return (1920, 1080)


def args():
    """Parse the boot options with the launcher usage text."""
    return options.parse(__doc__, TARGET)


def main():
    """Start the selected guest architecture and report its result."""
    a = args()
    os.makedirs(a.state, exist_ok=True)
    runner = arm if a.arch == "aarch64" else x86
    sys.exit(runner.run(a, a.state, screen(a)))


if __name__ == "__main__":
    main()

# HP laptop, 8 GB, GeForce MX550 (row H1)

The reference laptop for bare metal: 8 GB of RAM, an Intel CPU with its
integrated graphics driving the panel, and an NVIDIA GeForce MX550 beside
it. Step 1 records the exact model. Row H1 passes when the laptop boots
NONOS from a USB stick to the desktop, with a photograph and the boot log
kept. The other HP rows (H2 the installer, H3 Wi-Fi, touchpad, battery
and suspend) follow from the same bench.

## The bench

- The laptop, on a switched power outlet, so the machine beside it can
  power it off and on.
- A network KVM on its HDMI output and USB, for the screen and keyboard.
  The internal panel and HDMI show the same picture once the desktop is
  up; until then the photograph is of the panel.
- The machine beside it, on the same network, receiving the logs the
  laptop sends:

      python3 -m tools.bench_receive --dir evidence/hp --port 8088

  It keeps each file a `push` sends, under the name the push gives, and
  refuses anything else.
- A USB Ethernet adapter NONOS drives, for `push`: ASIX AX88179
  (`capsule_driver_ax88179`), Realtek RTL8153 (`capsule_driver_rtl8153`),
  or any CDC ECM or NCM adapter. The Wi-Fi of the laptop is row H3 and may
  have no driver yet; `push` needs the Direct network up.

## Firmware setup

Press F10 at power-on for the firmware setup. Under Advanced, Secure Boot
Configuration: Secure Boot off (a development image is not signed for it),
legacy support off. Under Boot Options: USB boot on. Write down every
setting changed. F9 at power-on opens the boot menu.

## Steps

1. Before NONOS, from a Linux live stick: `cat
   /sys/class/dmi/id/product_name > model.txt`, `lspci -nn > lspci.txt`,
   `lsusb > lsusb.txt`. No serial numbers: leave out `dmidecode` and `-v`.
2. Build and write the stick as every plan does ([README](README.md),
   steps 1 and 2). Record the commit and the sha256 of the image.
3. Plug in the Ethernet adapter, cabled to the network of the bench. Power on,
   press F9, choose the stick, and choose Standard in the NONOS boot menu.
   Time it from the power button to the desktop.
4. Photograph the whole panel with the desktop up, and About open on the
   commit.
5. In the Terminal:

       log > hp-boot.txt
       push hp-boot.txt <bench address>:8088/hp-boot.txt

6. The same for each part, one file each, pushed the same way:
   `log intel_display bootfb > display.txt`, `log nvme block > nvme.txt`,
   `log i2c hid > input.txt`, `log ax88179 rtl8153 dhcp > net.txt`.

## What passes

- The desktop appears from the stick, photographed, with the commit in
  About, and the time it took.
- `hp-boot.txt` reached the bench: the log of the kernel from the loader
  handoff to the desktop, with no `[FATAL]` line.
- `net.txt`: the driver of the adapter spawned, an interface up and a DHCP
  lease, which is what carried the files.

Anything else that is on screen when it stops is the evidence instead:
photograph it, and send the files that did arrive.

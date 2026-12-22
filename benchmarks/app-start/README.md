# Application start on GNOME

The first part of the CMP-APP row of the 0.9.4 release table: GNOME, the
desktop each NONOS application is compared against on the same machine,
pinned and booted, with a way to see every screen of it before the timing
is written.

## How it works

`fetch_pins.sh` fetches the GNOME OS 51.2 install image, the stable release
on 2026-12-21, and refuses it unless its sha256 matches the pin. GNOME
publishes no sum beside the image, so the pin is the sha256 of the file as
fetched that day
([`benchmarks/app-start/fetch_pins.sh:29`](fetch_pins.sh#L29 "iso_sha")).
The image is the one GNOME Boxes installs from: GNOME offers no disk image
for virtual machines, so a session has to be installed from it once.

`explore.py` boots the image under UEFI with the q35 machine, accelerator,
CPU model, 4 GB and 4 CPUs of the other guests
([`benchmarks/app-start/explore.py:75`](explore.py#L75 "main")), with the
firmware `nix run .#qemu` names, or the system copy outside the flake
([`benchmarks/app-start/explore.py:48`](explore.py#L48 "firmware")). It
saves a screenshot every few seconds and sends keys and clicks at the
times given
([`benchmarks/app-start/explore.py:56`](explore.py#L56 "parse_key")).
The installer answers Return only in the field that has focus, so its
buttons take clicks: a USB tablet in the guest, and the pointer moved to
the pixel on the tablet axes and pressed through QMP
([`benchmarks/app-start/screen.py:71`](screen.py#L71 "click")). Each
screendump becomes a PNG only when it is a whole 8-bit PPM; a cut one
stops the run
([`benchmarks/app-start/screen.py:35`](screen.py#L35 "png")). It
measures nothing: its pictures are what the installer and session steps of
the timing harness are written from.

## Limits

- Under emulation, without KVM, the installer reaches its welcome screen in
  about 3 minutes and draws little else in 15, so the steps have to be found
  on a machine with KVM.
- The timing of each application, start to first usable frame with the
  key-to-frame probe of [`../terminal-latency`](../terminal-latency/README.md),
  is the next part.
- macOS and Windows, the other two systems of the row, need machines of
  their own.

## Check it yourself

```sh
python3 -m unittest benchmarks/app-start/test_explore.py benchmarks/app-start/test_screen.py
bash benchmarks/app-start/fetch_pins.sh <pins>
python3 benchmarks/app-start/explore.py --pins <pins> --minutes 20 --every 5
```

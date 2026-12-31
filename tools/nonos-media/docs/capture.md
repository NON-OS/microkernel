# nonos-media: capture

This page covers how a take is filmed from the guest screen, and how to
capture one scene.

## The capture path

The guest is given the master raster (`nonos-qemu --size 1920x1080` or
`3840x2160`) and shown full screen in a GTK window on an Xvfb display of
the same raster, so one guest pixel is one screen pixel. Its GPU is
virtio-gpu, which pushes each frame it draws; nothing polls a framebuffer
at 30 Hz. ffmpeg grabs that display with x11grab on a 60 Hz clock and
encodes it lossless (libx264rgb at qp 0, the one lossless encoder that
keeps 4K at 60 fps on a many-core host), then the grab is transcoded to an
FFV1 master and compared frame by frame (framemd5 in bgr24).

The grab runs two seconds before the guest starts. The take begins on a
marked frame a second after that, and the master starts on that frame:
what ffmpeg counted while x11grab and the encoder spun up is not part of
the take. The 60 Hz grid starts a period before the first grabbed frame,
because x11grab stamps each frame when it wakes and so is only ever late;
on a grid started on that first frame, the first frame half a period late
gave every take one repeated frame.

A take is kept only when ffmpeg reports no frame dropped and none
duplicated after the mark: a host that fell behind its clock fails the
take. QMP
screendump stepping cannot hold 60 frames a second at 4K, and a VNC
recording is lossy and paced by its client, so neither films motion;
screendump stays the source of stills and posters.

Only the guest is on that display: no window manager, no host desktop, no
host pointer. The serial log goes to a file. Each step is logged with the
frame it began on (`marks.tsv`), so an edit names in and out points by step,
`@shot:desktop+30`, and a new take of a scene lines up with the last.

`--machine aarch64-serial` films the aarch64 kernel ELF (as `--image`) under
QEMU with no display device: its real serial console, shown as text in the
QEMU window and logged to `serial.log`. The Apple chapter shows it, labelled
as emulation, until an aarch64 display lane exists.

The guest is the city development image booted live: its user is `nonos`,
its home `/home/nonos`. A scene types nothing that names the host: `media
capture` stops before boot when a typed line holds a path, an address, a
prompt or the name of the host or its user (`leaks.py`).

## Capturing a scene

On the KVM build host, from a clean checkout at the film commit, with the
image built by `make dev-image PROFILE=city`, and 210 GB free beside the
takes at 1080p60 or 390 GB at 2160p60 (the command refuses with less):

```sh
image=target/dev/tree/target/release/city-dev/nonos.img
for scene in boot desktop city tide python docs kernel linux speed proofs terminal \
             privacy-route privacy-amnesic-1 privacy-amnesic-2 linux-apps python-code; do
  for raster in 1080p60 2160p60; do
    tools/nonos-media/media capture --image "$image" --scene "$scene" \
      --raster "$raster" --out "tools/nonos-media/takes/$scene-$raster"
  done
done
tools/nonos-media/media capture --image "$image" --scene nsh --raster 1080p60 \
  --set server=NAME --out tools/nonos-media/takes/nsh-1080p60
```

The film in one take is of the image people start from, `target/nonos.img`
as `make image` writes it, from the firmware through setup to the power off
(`scenes/showcase.steps`); it needs no other disk and no network:

```sh
tools/nonos-media/media capture --image target/nonos.img --scene showcase \
  --raster 1080p60 --out tools/nonos-media/takes/showcase-1080p60
```

`--raster 2160p60` with `--out .../showcase-2160p60` films the 4K take from the
same scene; `python3 tools/nonos-media/films/make.py` then pins each master
in `films/showcase-1080.toml` and `films/showcase-2160.toml`.

The agent is filmed from another image, the development image `make
test-image` builds with the agent and Tide, given the drive of models it packs
and the memory of the class the agent row runs in (`scenes/agent.steps`):

```sh
tools/nonos-media/media capture \
  --image target/dev/tree/target/release/standard-dev/nonos.img --scene agent \
  --raster 1080p60 --out tools/nonos-media/takes/agent-1080p60 \
  --qemu-arg=-m --qemu-arg=4096 \
  --qemu-arg=-drive \
  --qemu-arg=file=target/dev/tree/target/dev/models-test.img,format=raw,if=none,id=lane-pkg-models,readonly=on \
  --qemu-arg=-device --qemu-arg=virtio-blk-pci,drive=lane-pkg-models,serial=NONOS-MODELS
```

The rough cut of the showcase is filmed from that same image, with the same
drive and memory (`scenes/showcase-cut.steps`); `films/showcase-cut-1080.toml`
cuts each wait the scene marks WAIT and leaves setup out:

```sh
tools/nonos-media/media capture \
  --image target/dev/tree/target/release/standard-dev/nonos.img --scene showcase-cut \
  --raster 1080p60 --out tools/nonos-media/takes/showcase-cut-1080p60 \
  --qemu-arg=-m --qemu-arg=4096 \
  --qemu-arg=-drive \
  --qemu-arg=file=target/dev/tree/target/dev/models-test.img,format=raw,if=none,id=lane-pkg-models,readonly=on \
  --qemu-arg=-device --qemu-arg=virtio-blk-pci,drive=lane-pkg-models,serial=NONOS-MODELS
```

The other scenes need more than the city image booted live: `privacy-airgap`
and `install-disk` start in the boot menu, `first-run` on an image that runs
setup, `nox-install` and `transfer` on the local dev chain, `python-pip` and
`go-build` once their gates pass, and `apple` with `--machine aarch64-serial`.
`nsh` films a second local QEMU guest named `vault` on a private bridge
(`--set server=vault`), never a real host. `transfer` films a shielded
payment on a local anvil chain with the pool deployed by the test kit
(`nox/vyper/tests/shield_node.py`) and its published development key; no
public chain is touched, and the Wallet names the chain `local dev chain`.
`apple` films the aarch64 image under QEMU, labelled as emulation. All
three wait on the [open items](films.md#open-items). Each take leaves `master.mkv`, `marks.tsv`, `serial.log`, the stills
of its `shot:` steps and `take.json` (commit, image sha256, step script
sha256, command, frames and the clock verdict).

# Design review set: the City on a booted image

Every picture here is the screen of QEMU, taken over its QMP socket
(`screendump`) while a development image ran. None is drawn on the host.
Each file name carries the size and the first twelve hex digits of the
SHA-256 of the image: `<screen>_<W>x<H>-<image sha256>.png`.

## The images and the boots

| | 1920x1080 | 3840x2160 |
|---|---|---|
| Image SHA-256 | `a4a3cff801af…` | `71c08cec0106…` |

Both images are `tools/nonos-dev-image --profile city`
(`target/dev/tree/target/release/city-dev/nonos.img`; the profile is [config.nix](../../../../tools/nix/config.nix#L190 "city")). The 4K set needed
a later change: before it the City crashed opening a window that large (its
heap held no 4K layer). Each boot was
`nix run .#qemu -- --image <image> --fresh --headless --smp 1 --net isolated --size <W>x<H> --serial <log>`,
on QEMU 11.1.1 under TCG (no KVM), one vCPU (`-cpu max,-avx2`), 8 GB, on 4
cores of an Intel Xeon at 2.30 GHz.

The boot is a live session. After the desktop shell offered the installer,
Esc closed the passphrase and live-session dialogs, Ctrl+` turned the
Terminal to its console, and `city` Enter asked the shell to open the City
by its launcher name. The City replays the 16-agent recorded log
(`userland/city_proofs/vectors/terminal16.nevl`) held at its last record.

## The screens

Each was taken after its key, with time for the paints to settle, and its
key was pressed again (or W) before the next. Before each picture the
pointer is moved to the bottom right corner, so all but its tip is off the
screen.

| Screen | Key | 1920x1080 | 3840x2160 |
|---|---|---|---|
| Watch | (as opened) | [city_watch](city_watch_1920x1080-a4a3cff801af.png) | [city_watch](city_watch_3840x2160-71c08cec0106.png) |
| Legend | L | [city_legend](city_legend_1920x1080-a4a3cff801af.png) | [city_legend](city_legend_3840x2160-71c08cec0106.png) |
| Command | C | [city_command](city_command_1920x1080-a4a3cff801af.png) | [city_command](city_command_3840x2160-71c08cec0106.png) |
| Spectate | S | [city_spectate](city_spectate_1920x1080-a4a3cff801af.png) | [city_spectate](city_spectate_3840x2160-71c08cec0106.png) |
| Agora | A | [city_agora](city_agora_1920x1080-a4a3cff801af.png) | [city_agora](city_agora_3840x2160-71c08cec0106.png) |
| Receipt | K | [city_receipt](city_receipt_1920x1080-a4a3cff801af.png) | [city_receipt](city_receipt_3840x2160-71c08cec0106.png) |
| Recordings | R | [city_recordings](city_recordings_1920x1080-a4a3cff801af.png) | [city_recordings](city_recordings_3840x2160-71c08cec0106.png) |
| Street | E | [city_street](city_street_1920x1080-a4a3cff801af.png) | [city_street](city_street_3840x2160-71c08cec0106.png) |

What the screens show is what that boot had: no peer met, so the Agora
lists none and Spectate has no city to visit; no receipt handed in, so the
receipt panel says so; no recording kept, as a live session keeps nothing.

## Frame rate in the same runs

The image is built with `city-frametime`, so the City wrote `[CITY-FT]`
lines ([frametime.rs](../../../../userland/capsule_city/src/city/frametime.rs#L78 "CITY-FT")) to the serial line through each run; they are kept beside the
pictures (1920x1080).
These runs press keys, change screens and take pictures, and the 1080p one
shared the host with the static checks, so their figures are not the
frame-rate gate: 6240 paints in 323,148 ms (19.3 per second) at 1918x976,
and 9480 paints in 972,447 ms (9.7 per second) at 3836x1994
(3840x2160). The gate is measured in runs of
its own.

The Agora ran with no network (`--net isolated`); its panel says why:
"net.nym has not reached a mixnet gateway yet". A run with the Agora online
needs a machine whose QEMU user network reaches the internet.

## At 3840x2160

The City panels and text are drawn at the same pixel sizes at both
resolutions, so on the 4K screen they are half as large to the eye: the
HUD does not scale with the display. The chrome of the desktop does not
either. Both are named here as design findings.

## The top bar indicators

The privacy indicators at the top right (camera, microphone, network,
screen, lock) are drawn whole at both sizes, but sit against the top edge of the screen with
no margin above them, which reads as clipped. They are those of the desktop shell,
those of not the City, and are named here for its owner.

## Not in this set

The setup menu and the boot screen: the `city` profile skips first-boot
setup, and these runs took no picture before the desktop.

# capsule_driver_ac97: release

This page covers the release target, the release evidence, the release
checklist, explicit non-goals today, and verification.

## Release target

Sound in QEMU (`-device AC97`) and VirtualBox (AC'97 controller) through
the same player and system sounds HD Audio machines use.

## Release evidence

`ac97_proofs` runs the shipping source, port windows and mixer semaphore
included, against a model of the controller and a STAC9700 codec as QEMU
ac97 answers: the order of the grants, the cold reset, 48 kHz, the list,
every refusal and what it gives back, a stream played byte for byte after
its silence, the list wrapping three times without a halt, a late look
restarting a halted engine, underruns, stop muting first, and the audio
the wire of server against the driver. A boot is that of the project.

## Release checklist

- Signed manifest and kernel mirror present (`driver_ac97` keys).
- `ac97_proofs` and `audio_proto_proofs` pass.
- QEMU `-device AC97` and VirtualBox AC'97 play the player files and the
  desktop sounds; the log names `driver.ac97_0` as the output.

## Explicit non-goals today

No capture, no S/PDIF, no 4 or 6 channel output, no rates other than 48 kHz,
no later ICH or other vendors' AC'97 controllers, no hardware volume.

## Verification

- Build: `make -B nonos-mk-driver-ac97`
- Proofs: `cd userland/ac97_proofs && cargo test --release`
- Static gate: `bash nonos-ci/run-static-checks.sh`

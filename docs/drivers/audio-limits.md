# Intel HD Audio: what does not play

This page covers the machines this driver cannot play on, why Intel SST and
SOF are not supported, USB speakers and headsets, and the rest that is not
supported.

## Machines that cannot play

A machine whose audio the driver cannot play on is not an error. The driver gives every claim back and stays only to say why (`run_status`, [`userland/capsule_driver_hda/src/server/runner/status.rs:40-65`](../../userland/capsule_driver_hda/src/server/runner/status.rs#L40-L65 "run_status")). A machine with no audio hardware at all is different: there the driver exits with status 2 and `driver.hda0` is not served (`start`, [`userland/capsule_driver_hda/src/start.rs:40-69`](../../userland/capsule_driver_hda/src/start.rs#L40-L69 "start")). For codes 1 to 6 below the audio server refuses a new stream with `E_NODEV`; for code 7 it still opens one (`OP_STREAM_OPEN`, [`userland/capsule_audio/src/server/dispatch.rs:51-59`](../../userland/capsule_audio/src/server/dispatch.rs#L51-L59 "OP_STREAM_OPEN")). Settings and the player show the sentence for the code (`MESSAGES`, [`userland/audio_proto/src/output.rs:49-58`](../../userland/audio_proto/src/output.rs#L49-L58 "MESSAGES")):

| Code | Case | What the person reads |
|---|---|---|
| 0 | plays | `Sound plays through the speakers of this computer and headphone jack` |
| 1 | no `driver.hda0` service for the server to send to | `No sound hardware was found on this computer` |
| 2 | Intel DSP machine | `This laptop audio needs the DSP firmware of Intel (SOF), which NONOS does not support` |
| 3 | controller with no codec | `The sound controller answered, but no sound chip (codec) is connected to it` |
| 4 | HDMI or DisplayPort codecs only | `Only HDMI or DisplayPort audio was found; NONOS plays through speakers, headphones and line out only` |
| 5 | codec with no output the driver can route | `The sound chip has no speaker, headphone or line output NONOS can drive` |
| 6 | AMD audio coprocessor | `This computer audio runs through the audio coprocessor of AMD (ACP), which NONOS does not support` |
| 7 | driver not answering | `The sound driver is not answering` |

## Intel SST and SOF are not supported

On some Intel laptops the speakers and microphones hang off the Intel audio DSP over I2S or SoundWire instead of an HD Audio codec. Linux runs those machines with Sound Open Firmware: firmware loaded into the DSP, a topology for the board, and a driver for the codec on that bus. NONOS 0.9.2 has none of these. The HD Audio driver plays only through a codec on the HD Audio link, and there is no DSP driver in the tree.

What the driver does on such a machine:

- An Intel SST engine, the Haswell and Broadwell ULT audio DSP (8086:9c36, 9cb6) or the Atom LPE engine (8086:0f28, 22a8, 119a), is never run as an HD Audio controller, since its registers belong to the DSP and not to HD Audio (`intel_sst`, [`userland/capsule_driver_hda/src/controller/sst.rs:40-44`](../../userland/capsule_driver_hda/src/controller/sst.rs#L40-L44 "intel_sst")). Its presence is logged as `[HDA] intel sst dsp 8086:<id> found, needs the SOF DSP driver, which NONOS does not have` and sets the verdict to code 2 (`start`, [`userland/capsule_driver_hda/src/start.rs:42-53`](../../userland/capsule_driver_hda/src/start.rs#L42-L53 "intel_sst")).
- An Intel HD Audio function from Skylake on (the `AZX_DRIVER_SKL` ids) that reports class 0x04 and subclass 0x80 is its DSP, which only SOF runs. It is neither claimed nor driven; it is named the same way, with the same line and code 2, so a machine whose only audio function it is says it needs SOF instead of "no device present" (`intel_dsp`, `userland/capsule_driver_hda/src/controller/sst.rs`). The Intel other 0x0480 functions, the IPU cameras, are not on the id list and name nothing.
- An Intel controller that can route audio through a DSP (`dsp_capable`, [`userland/capsule_driver_hda/src/controller/intel/identity.rs:41-43`](../../userland/capsule_driver_hda/src/controller/intel/identity.rs#L41-L43 "dsp_capable")) and whose link has no codec, or only the HDMI codec of the display, is judged to need SOF, code 2 (`judge`, [`userland/capsule_driver_hda/src/controller/verdict.rs:53-64`](../../userland/capsule_driver_hda/src/controller/verdict.rs#L53-L64 "judge")).
- An AMD audio coprocessor, vendor 1022 with class 0x04 and subclass 0x80, is the same case for AMD and gives code 6 (`amd_acp`, [`userland/capsule_driver_hda/src/controller/intel/identity.rs:60-62`](../../userland/capsule_driver_hda/src/controller/intel/identity.rs#L60-L62 "amd_acp")).

A DSP-capable Intel controller that does have an analog codec plays through it as plain HD Audio.

## USB speakers and headsets

A USB Audio Class device is driven by `driver.usb_audio0` over the xHCI isochronous OUT endpoint. While it says a device is ready, the audio server plays through it instead of the fixed sink (`with_usb`, `userland/capsule_audio/src/sink/choose.rs`).

- The device counts as gone when three isochronous batches fail (`LOST_AFTER`, `userland/capsule_driver_usb_audio/src/serve/loss.rs`), or when its port connect status reads empty. The port is read about once a second, while the device plays as much as while it is idle (`look_now`, `userland/capsule_driver_usb_audio/src/serve/look.rs`).
- A device that is gone is given back: its slot is disabled and its port is searched again (`give_back`, `userland/capsule_driver_usb_audio/src/serve/gone.rs`).
- The driver then answers the server next write `E_NODEV`, and the server chooses its output again at once rather than at its two-second check, so playback moves to the fixed sink (`rechoose_now`, `userland/capsule_audio/src/server/pump_rule.rs`). The period it was writing is kept and goes out first on the fixed sink.

This is written and tested on the host (`usb_audio_proofs`, `audio_proto_proofs`); no boot of it is recorded yet, and `driver.usb_audio0` is in the Standard image ([`Cargo.toml:1297`](../../Cargo.toml#L1297 "nonos-capsule-driver-usb-audio")).

## Not supported

- Recording. The driver opens no input stream, so no microphone is read (`output_descriptor`, [`userland/capsule_driver_hda/src/setup/place.rs:56-67`](../../userland/capsule_driver_hda/src/setup/place.rs#L56-L67 "output_descriptor")).
- HDMI and DisplayPort audio.
- More than one output stream at the controller; the audio server mixes before the driver.
- Any rate or format other than 48 kHz, 16-bit stereo at the controller.
- Intel SOF and AMD ACP, as above.

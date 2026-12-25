# Sound and media

How to play music and video on NONOS, how the volume works, where the sound comes out, why a machine may stay silent, and why pictures do not open in this release.

## Parts

- [Music, video and pictures](audio-players.md)

## How sound travels

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    music["Music"] --> server["audio.server"]
    shell["desktop shell tones and volume keys"] --> server
    settings["Settings Sound panel"] --> server
    server --> driver["driver.hda0"]
    driver --> controller["HD Audio controller"]
    controller --> out["speakers, headphones or line out"]
```

- Music and the desktop shell send sound to the audio service, `audio.server`. It mixes up to four streams at once, at most two from any one program, into 16-bit stereo, and applies the master volume.
- The audio service is the only program the kernel lets send to the sound driver, `driver.hda0`. Apps never reach the hardware.
- The driver plays one output stream at 48 kHz, 16-bit, stereo, on an HD Audio controller: PCI class 0x04 subclass 0x03 from any vendor, or the Intel subclass 0x01.
- Nothing records sound. The driver opens no input stream, so no microphone is read.

## The volume

There is one master volume, from 0 to 100. Every sound passes through it, the desktop tones included.

- The volume keys step it by 5, and Mute switches it off and on. They work whatever window has focus. A step up or down also unmutes.
- Each press shows a notice: `Volume 45%`, `Muted`, or `No sound output` with the reason in a few words.
- The volume slider and the `M` key in Music set the same master volume, so the keys and the window always agree.
- The level is applied as the square of the setting, so each step down sounds about as much quieter as the last: 50 is 12 dB below full, and 0 is silence.
- The audio service starts at full volume, and the level is not kept across a reboot.

The `Volume` row in [Settings](settings.md) is something else: how loud the tones of the desktop itself are, before the master volume. `System sound` switches those tones off, and `Alert sounds` adds a tone for warnings and errors.

The volume keys: Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), hardware report of 6 October 2026; the image commit was not recorded.

## Where the sound comes out

You do not pick an output; the driver plays through every one it can. At start it walks each sound chip (codec), finds each speaker, headphone and line-out pin with a path to a converter that plays 48 kHz 16-bit sound, and drives them all on one codec, the one with speakers when there is one. It reads the headphone jack twice a second: when headphones go in, the speakers go off, and when they come out, the speakers come back.

The `Output device` row in Settings, Sound, says what the hardware reported when the panel opened, for example `Speakers and headphone jack` or `Headphones`.

HDMI and DisplayPort audio are not played: NØNOS plays through speakers, headphones and line out only.

## When nothing plays

When a machine cannot play, the driver says why rather than staying silent. Music shows the sentence on its transport bar; Settings and the volume keys show the short form, and Settings adds under the row a short line that says what to do:

| Short form | Sentence |
|---|---|
| `No sound device` | `No sound device was found on this computer` |
| `Needs Intel SOF firmware` | `This laptop's audio needs Intel's DSP firmware (SOF), which NØNOS does not support` |
| `No sound chip found` | `The sound controller answered, but no sound chip (codec) is connected to it` |
| `HDMI audio only` | `Only HDMI or DisplayPort audio was found; NØNOS plays through speakers, headphones and line out only` |
| `No usable output` | `The sound chip has no speaker, headphone or line output NØNOS can drive` |
| `Needs AMD ACP driver` | `This computer's audio runs through AMD's audio coprocessor (ACP), which NØNOS does not support` |
| `Driver not answering` | `The sound driver is not answering` |

Some machines wire their speakers to an audio DSP rather than to an HD Audio codec. Running that DSP needs firmware NONOS does not load: the Intel Sound Open Firmware, or the older Intel Smart Sound Technology engines (PCI 8086:9c36, 8086:9cb6, 8086:0f28, 8086:22a8 and 8086:119a), which the driver never runs as HD Audio controllers. The reasons are on [Audio drivers](../drivers/audio.md).

Intel HD Audio: Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), hardware report of 6 October 2026; the image commit was not recorded.

## Where this comes from

The source behind the facts above, at the commit in the footer.

- How sound travels
  - The audio service: `audio_server` in [`userland/capsule_audio/README.md:3-6`](../../userland/capsule_audio/README.md#L3-L6 "audio_server").
  - Four streams, two per program: `MAX_STREAMS` and `PER_OWNER` in [`userland/capsule_audio/src/server/streams.rs:21-23`](../../userland/capsule_audio/src/server/streams.rs#L21-L23 "PER_OWNER").
  - Only `audio.server` may send to `driver.hda0`: `src/services/registry/held_table.rs:35`.
  - The controllers the driver runs: `hda_controller` in [`userland/capsule_driver_hda/src/controller/intel/identity.rs:48-50`](../../userland/capsule_driver_hda/src/controller/intel/identity.rs#L48-L50 "hda_controller").
- The volume
  - One gain over every sample, tones included: `MasterVolume` in [`userland/capsule_audio/src/volume.rs:30-43`](../../userland/capsule_audio/src/volume.rs#L30-L43 "MasterVolume").
  - Steps of 5: `VOLUME_STEP` in [`userland/capsule_desktop_shell/src/state/volume/keys.rs:25`](../../userland/capsule_desktop_shell/src/state/volume/keys.rs#L25 "VOLUME_STEP").
  - The level applied as its square: `gain` in `userland/capsule_audio/src/volume.rs:20-37`.
- Where the sound comes out
  - Every output, on the codec with speakers: the walk over each codec `STATESTS` names, [`userland/capsule_driver_hda/src/constants/regs.rs:26-30`](../../userland/capsule_driver_hda/src/constants/regs.rs#L26-L30 "STATESTS").
  - The jack read twice a second: `POLL_MS` in [`userland/capsule_driver_hda/src/server/runner/jack_schedule.rs:24-35`](../../userland/capsule_driver_hda/src/server/runner/jack_schedule.rs#L24-L35 "POLL_MS").
  - The `Output device` row: `playing_through` in [`userland/capsule_settings/src/settings/state/audio_output.rs:70-84`](../../userland/capsule_settings/src/settings/state/audio_output.rs#L70-L84 "playing_through").
- When nothing plays
  - The short forms and sentences: `MESSAGES` and `SHORT` in [`userland/audio_proto/src/output.rs:60-73`](../../userland/audio_proto/src/output.rs#L60-L73 "SHORT").
  - The SST engines: `SST` in [`userland/capsule_driver_hda/src/controller/sst.rs:38`](../../userland/capsule_driver_hda/src/controller/sst.rs#L38 "SST").
- Music
  - The `Resonare` window: `audio_player` in [`userland/capsule_audio_player/README.md:3`](../../userland/capsule_audio_player/README.md#L3 "audio_player").
  - The formats: `DECODERS` in [`userland/capsule_audio_player/src/decode/sniff.rs:26`](../../userland/capsule_audio_player/src/decode/sniff.rs#L26 "DECODERS"), and 8, 16 or 24-bit WAV in `parse_riff`, [`userland/capsule_audio_player/src/decode/wav_pcm.rs:17-51`](../../userland/capsule_audio_player/src/decode/wav_pcm.rs#L17-L51 "parse_riff").
  - 32 MiB per track: `MAX_FILE` in [`userland/capsule_audio_player/src/track_limit.rs:26`](../../userland/capsule_audio_player/src/track_limit.rs#L26 "MAX_FILE").
  - The keys: `shortcut` in [`userland/capsule_audio_player/src/ui/shortcut.rs:36`](../../userland/capsule_audio_player/src/ui/shortcut.rs#L36 "shortcut"), and `key` in [`userland/capsule_audio_player/src/ui/event.rs:47`](../../userland/capsule_audio_player/src/ui/event.rs#L47 "key").
- Video
  - Motion-JPEG AVI only: `video_player` in [`userland/capsule_video_player/README.md:3-4`](../../userland/capsule_video_player/README.md#L3-L4 "video_player").
  - No sound: `NO_SOUND` in [`userland/capsule_video_player/src/ui/player/paint.rs:33`](../../userland/capsule_video_player/src/ui/player/paint.rs#L33 "NO_SOUND").
  - The folders listed: `ROOTS` in [`userland/capsule_video_player/src/catalog/folders.rs:23`](../../userland/capsule_video_player/src/catalog/folders.rs#L23 "ROOTS").
  - The sample media: `NONOS_STORE_MEDIA_ENTRIES` in [`mk/40-boot-disk.mk:75-78`](../../mk/40-boot-disk.mk#L75-L78 "NONOS_STORE_MEDIA_ENTRIES"), made by `tools/nonos-sample-media`.
  - The keys: `from_key` in [`userland/capsule_video_player/src/event/key.rs:60`](../../userland/capsule_video_player/src/event/key.rs#L60 "from_key"), and on the library pages `from_library_chord` in [`userland/capsule_video_player/src/event/key.rs:49`](../../userland/capsule_video_player/src/event/key.rs#L49 "from_library_chord").
- Pictures
  - Image Viewer is in `userland/capsule_image_viewer`, and no profile in `tools/nix/config.nix` turns on its `nonos-capsule-image-viewer` feature from `Cargo.toml`.

## See also

- [Settings](settings.md)
- [Files](files.md)
- [The desktop](desktop.md)
- [Audio drivers](../drivers/audio.md)
- [Privacy networks](privacy-network.md)

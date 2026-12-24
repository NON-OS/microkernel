# capsule_driver_usb_audio

Status: wired and signed. The kernel mirror
(`src/hardware/usb_audio_capsule`) embeds and spawns it under
`nonos-capsule-driver-usb-audio` (the `microkernel-driver-usb-audio` build)
wherever the inventory sees an xHCI controller, before audio.server, which
plays through it while it reports a device ready and through `driver.hda0`
otherwise. Its trust set is in `nonos-data/trust/capsules`, and the Standard
image carries it (`microkernel-full-gui`).

## Role

`capsule_driver_usb_audio` plays the stream of the audio server on a USB Audio
Class 1.0 or 2.0 device: USB speakers, headsets and DACs. It finds the device on
the ports of the driver.xhci0, sets up its playback alternate setting, and serves
audio.server the NHDA PCM wire `driver.hda0` serves, so the server plays
through it with the sink client it has.

```text
audio.server --NHDA--> driver.usb_audio0 --isoch OUT--> driver.xhci0 --> device
```

The port search and the xHCI client are `nonos_usbnet`; this capsule holds
the class binding (`src/uac`, `src/bind.rs`), the isoch ops
(`src/xhci`), and the PCM service (`src/serve`, `src/wire`).

## Binding

1. The first configuration with an AudioStreaming interface (class 1,
   subclass 2, protocol 0 for 1.0 or 0x20 for 2.0) whose alternate setting
   is PCM, 2 channels of 16 bits in 2-byte subframes, with an isochronous
   OUT endpoint. 1.0 says PCM by AS_GENERAL tag 1 and lists 48 kHz (or a
   continuous range holding it) in Format Type I; 2.0 says PCM by bit 0 of
   The bmFormats of AS_GENERAL, carries the channel count there, and leaves the
   rate to a clock. Other alternates (24-bit, mono, 44.1 kHz only) are
   passed over; an IN endpoint beside the OUT one is its clock feedback and
   is not read.
2. The speed of the port from the port status of driver.xhci0; a packet is the frames
   48 kHz plays in one service interval (192 bytes a 1 ms frame at full
   speed, 24 bytes a 125 us microframe at high speed with bInterval 1), and
   a device whose endpoint cannot carry that is refused.
3. SET_CONFIGURATION, SET_INTERFACE to the alternate, then the rate:
   - 1.0: SET_CUR of the sampling frequency of the endpoint to 48000 where its
     class endpoint descriptor says it takes one.
   - 2.0: the clock the terminal names of the alternate (bCSourceID), directly
     a Clock Source or a Clock Selector set to its first input, which must
     be one. SET CUR of its frequency to 48000 when the host may set it,
     then GET CUR, which must read 48000; a clock multiplier is refused.
   Then OP_CONFIGURE_ISOCH on driver.xhci0.
4. The Output Terminals in the AudioControl interface name what it plays
   into: a speaker, something worn (headphones, a headset), else a line out.

## Log

In a serial-debug build, `log usbnet` shows `[usbnet usb-audio]` lines (the
shared core prefix):
each port tried and why it was not taken, `bound` with the ids of the device,
and, when it is let go, one of the lines in
[`serve/why.rs`](src/serve/why.rs#L20 "UNPLUGGED"): unplugged, unplugged while it played (what it
had not played is dropped), or stopped answering while it played. An audio device with no
48 kHz 16-bit stream this driver or driver.usb_mic0 can use is named with its ids
([`uac/unplayable.rs`](src/uac/unplayable.rs#L28 "UNPLAYABLE")).

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

No capture here (`driver.usb_mic0` captures, mounting this driver `uac/`,
`rate.rs` and `xhci/` speed files), no volume or mute controls (the server
mixes), no USB Audio 3.0, no feedback endpoint, no rates but 48 kHz, no more than two channels.

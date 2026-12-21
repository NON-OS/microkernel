# capsule_driver_hda: failures and the implemented surface

How `capsule_driver_hda` fails, and what it implements today; part of [capsule_driver_hda](../README.md).

## Failure model

Broker setup failure aborts the attempt and rolls back what it took. A
controller that does not leave reset, reads all ones, reports VMAJ or GCAP
zero, has no output stream, has DMA above 4 GiB without 64-bit addressing,
or whose codec does not reach D0 fails setup; a graphics card controller
that fails is passed over. Every wait is bounded in milliseconds of uptime
([`src/controller/wait.rs`](../src/controller/wait.rs)), each verb by 100 ms, and every wait spins
only while the millisecond clock reads under two (at least one whole
millisecond) and sleeps between polls after it, so a codec or controller
that stopped answering holds no core.

A machine with audio hardware this driver cannot play on is not a failure:
the driver names it (`OP_OUTPUT_STATUS`) and the audio server, the player
and Settings show the reason, for example "the audio of this laptop needs Intel
DSP firmware (SOF), which NONOS does not support".

With no HD Audio controller in the device list the capsule logs one line and
exits `EXIT_ABSENT` (2) before claiming anything. A controller that is present
but fails setup is retried on the shared bounded schedule
(`nonos_libc::bring_up`: seven tries, sleeping between them, each failed try
having released its claim); running out logs the last cause, prints the
numbered `[HDA] setup-fail` mark, and exits `EXIT_GAVE_UP` (6).

## Current implemented surface

- Controller discovery, claim, BAR0 map, bus mastering.
- MSI-X, else MSI, else INTx when firmware routed a line, else polling. A
  line left at 0xFF does not hide the controller.
- Full controller reset and codec discovery at every address.
- CORB/RIRB verb transport with its own RIRB read pointer; unsolicited
  responses are set aside.
- Codec walk, output planning for speakers, headphones and line outs through
  mixers and selectors, EAPD, Realtek EAPD coefficients and ALC256 init, HP
  codec GPIOs, headphone jack switching.
- Plain-words verdicts for SOF-only Intel, AMD ACP, HDMI-only and codec-less
  machines.
- One output stream: BDL, 32 KiB cyclic PCM ring, 48 kHz 16-bit stereo.
- A test tone at bring-up and on `OP_PLAY_TONE`.
- PCM playback from a 64 KiB queue fed by `OP_WRITE_PCM`, refilled per period.
- Input, output and bidirectional stream descriptor offsets over IPC.

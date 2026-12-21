# capsule_driver_hda: the wire format, state, operating rules, planned capture and volume, release and verification

The wire format of `capsule_driver_hda`, the state it owns, its operating rules, and what a release must show; part of [capsule_driver_hda](../README.md).

## Wire format

Requests use the `NHDA` capsule header (magic 0x4E48_4441), version `1`, and
the shared 20-byte driver envelope. Replies start with a 4-byte status word.
Controller-info replies return a 28-byte fixed register snapshot. Codec-mask
replies return an 8-byte mask payload. Stream-layout replies return a 4-byte
count followed by 8-byte entries:

```text
u8 kind, u8 local_index, u16 global_index, u32 stream_descriptor_offset
```

Codec-list replies return a 4-byte count followed by 8-byte entries:

```text
u8 codec_address, u8 probe_ok, u16 vendor_id, u16 device_id, u16 reserved
```

An output-status reply returns a 12-byte body:

```text
u32 verdict, u16 codec_vendor, u16 codec_device, u8 outputs, u8 plugged, u16 reserved
```

`verdict` is 0 playing, 2 needs Intel SOF, 3 no codec, 4 HDMI only, 5 no
usable output, 6 AMD ACP; `outputs` has bit 0 speakers, bit 1 headphone jack,
bit 2 line out.

A write-PCM request carries up to `MAX_PCM_CHUNK` (4096) bytes of
little-endian 16-bit stereo samples after the header.

## State ownership

The capsule owns the BAR0 mapping, the IRQ grant, controller reset state, the
GCAP/GCTL snapshot, codec-presence mask, codec probe results, the CORB and
RIRB, the output path, the BDL, the PCM ring and queue, and the stream
descriptor it runs. Mixing, volume and routing belong to `audio.server`.

## Operating rules

- Keep mixer, policy routing, and permissions outside the controller driver.
- Do not persist samples or stream state.
- Any setup failure must unwind IRQ, MMIO, DMA and device claim.

## Release target

A signed audio-controller service with CORB/RIRB verb transport, codec
discovery, stream programming, BDL DMA, and playback driven by the audio
server. Capture and hardware volume are a planned unit of their own (below).

## Planned: capture and hardware volume

Not in this driver, and no capture code is written until two things exist
that do not yet: a consent gate (`audio.server` and Settings mint a token
for one capture stream, and the driver refuses an input stream without it)
and an indicator the user can see while a microphone is open (the codec
mic-mute LED and those of the compositor). The unit adds an input stream op behind
that token, opens the ADC path only for its life and closes it on stop, and
adds volume and mute ops mapped onto the steps of each amp. Until then the
microphone cannot be opened at all, which is what keeps it private.

## Release evidence

Proofs: `userland/hda_proofs`. No boot log for this driver is committed.
Release requires a QEMU `intel-hda` boot that plays, codec verb transport
validation on real silicon, IRQ completion proof, and teardown revocation
proof.

## Release checklist

- Signed manifest and kernel mirror present.
- QEMU HDA controller probe passes.
- Codec verb round trip works through CORB/RIRB.
- Playback produces completion interrupts and no underrun marks.
- Teardown proof shows no leaked MMIO/IRQ/DMA grants.

## Real hardware bring-up checklist

What only a boot on real silicon can confirm. The host proofs cover the parsers, the bring-up sequence against a model, and the bounded retry; these do not.

- On a machine without the device: the broker log shows no claim for it and the capsule exits at once with `EXIT_ABSENT` (2); the capsule `no controller present, not started` line needs the Debug capability, which only a `capsule-serial-debug` build grants, so the kernel prints `[EXIT] <service> status 2: no device present, not started` for it (`src/process/exit/end_note.rs`).
- With the device present but failing (disabled in firmware, or a forced setup error): at most seven claim and release rounds in the broker log over about six seconds, then one `device present, bring-up failed` line naming the last cause (with the Debug capability), and exit `EXIT_GAVE_UP` (6), which the kernel names as `[EXIT] <service> status 6: device present, bring-up failed and was given up`. The capsule holds no core while it waits.
- The controller leaves reset; the `[HDA] codecs mask=` line names every codec, and the `[HDA] path` lines name the speaker (0x14 on the HP 15s ALC236) and headphone (0x21) pins.
- The speakers play; plugging headphones in moves the sound to them (`[HDA] headphones in, speakers off`).
- On a DSP-only Intel laptop or an AMD ACP machine, Settings' Sound page and the player name the reason instead of staying silent.
- An `[HDA] intel pci: tcsel=` line means firmware left TCSEL or no-snoop set; the broker does not let the driver change them (see Explicit non-goals).
- The bring-up tone is heard, and PCM from the audio server plays without `[HDA] underrun` marks.
- On a laptop whose firmware leaves the interrupt line at 0xFF, the controller is still found; the driver asks for MSI-X, then MSI, then polls, and still plays.

## Verification

- Build: `make -B nonos-mk-driver-hda`
- Proofs: `(cd userland/hda_proofs && cargo test --offline)`
- Static gate: `bash nonos-ci/run-static-checks.sh`
- Documentation check: the static gate requires this README and its authority,
  privacy, current surface, non-goal, and verification sections.
- Handbook: [drivers](../../../docs/drivers/README.md),
  [audio and media](../../../docs/using/audio.md).

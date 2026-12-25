# capsule_driver_usb_mic: surface, state, privacy, lifecycle and failures

This page covers the surface implemented today, state ownership, the operating rules, privacy and persistence, the runtime lifecycle and the failure model.

## Current implemented surface

- The first capture alternate setting: an isochronous IN data endpoint and
  no OUT one, PCM, 16 bits in 2-byte subslots, one or two channels. 1.0
  lists 48 kHz; 2.0 has the clock set of its terminal and read back at 48000.
- One stream, one streaming peer at a time.
- Each batch is the packets of about 8 ms; a device that would not leave
  room for a frame more per packet (an asynchronous one catching up) is
  refused at bind.

## State ownership

The capsule owns the slot of the device from bind until it leaves, the
endpoint bandwidth while a stream runs, the capture ring and the
session (which peer streams).

## Operating rules

The kernel is asked about the bit at every OPEN and START; the answer is
never cached. No stream runs without the indicator of the compositor. The
capture interface sits at alternate 0, taking no bandwidth, whenever no
stream runs.

## Privacy and persistence

Captured sound is kept only in memory, at most 64 KiB (about a third of a
second of stereo), only while a stream runs, and only for the peer that
started it; a new START begins an empty ring. Nothing is written anywhere.

## Runtime lifecycle

Spawned once, after the USB hosts and usb_hub0. It looks for a microphone
every second until one binds, then answers its inbox; while a stream runs
once driver.xhci0 holds its depth of batches (about 100 ms) each batch call
waits on the oldest, which paces the loop. The first twelve answers after a start are
dropped: on a fresh endpoint they hold no packets, and after a stop and a
start they are the batches queued before the stop.

## Failure model

A microphone that leaves ends the stream (the compositor told) and gives
its slot back; the next search finds it again. Three failed batches in a
row end the stream; the next READ of the peer is refused (-1) and it may START
again. A rate the device will not take refuses START and leaves the
alternate at 0.

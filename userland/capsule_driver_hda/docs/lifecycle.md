# capsule_driver_hda: lifecycle

How `capsule_driver_hda` starts and serves a stream; part of [capsule_driver_hda](../README.md).

## Runtime lifecycle

One bring-up attempt ([`src/setup/sequence.rs`](../src/setup/sequence.rs), `attempt.rs`) runs over each
controller in turn until one plays:

1. Claim the controller with memory decoding on and bus mastering off, both
   read-modify-write ([`src/setup/config.rs`](../src/setup/config.rs)), map BAR0, bind the interrupt,
   map the CORB and RIRB. An owner that died without its teardown (a panic,
   a kill) left its engines armed at frames freed since, and the kernel
   release cleared only Bus Master, so it stays off until step 2 stops them.
   The write is the masked form of the broker, which names the bits it changes,
   so it clears a Bus Master left set; the plain form only ORs bits on. The
   the claim of kernel turns Bus Master off as well.
2. Stop every engine a previous owner left running and see each stopped (one
   that will not fails the attempt by name; its teardown resets the
   controller for the next, [`src/controller/stop.rs`](../src/controller/stop.rs)), then a full reset: CRST
   low and seen low, held 1 ms, high and seen high, 2 ms for the codecs, then
   STATESTS ([`src/controller/reset.rs`](../src/controller/reset.rs)). Apollo Lake DMA latency and the
   multi-link clock of Skylake-family parts are set as Linux sets them
   ([`src/controller/intel/latency.rs`](../src/controller/intel/latency.rs), [`src/controller/intel/link_clock.rs`](../src/controller/intel/link_clock.rs)).
3. Turn bus mastering on (read-modify-write), then start the rings at the
   largest size the controller offers; a CORB read pointer reset that is not
   acknowledged is carried on from, as in Linux.
4. Ask every codec STATESTS names for its identity over the CORB, walk each
   audio function group (widgets, pin configurations, connection lists in
   short and long form with ranges, amp capabilities) and plan its outputs:
   every speaker, headphone and line out pin with a path to a DAC that plays
   48 kHz 16-bit ([`src/controller/codec/`](../src/controller/codec)), the search of each pin held to a
   budget of 2048 connections followed and never through an input amp past
   the sixteenth, which the amp verb cannot name (`search.rs`, `hop.rs`). A
   codec whose graph spends the budget with nothing routed is skipped by name
   (`[HDA] codec <n> graph over budget`). The codec with speakers wins.
5. With no analog output, name the reason ([`src/controller/verdict.rs`](../src/controller/verdict.rs)):
   an Intel SST engine on the bus, an Intel HD Audio function reporting
   class 0x0480 (its DSP, never claimed), or an Intel DSP controller with
   no codec or only HDMI, needs SOF (logged `[HDA] intel sst dsp 8086:<id>
   found, needs the SOF DSP firmware, which this system has no driver for`, then
   `[HDA] no playable output: <reason>`), an AMD ACP
   on the bus explains an AMD machine, otherwise no codec, HDMI only or no
   usable output. The claims are given back and the driver serves only
   `OP_OUTPUT_STATUS` ([`src/server/runner/status.rs`](../src/server/runner/status.rs)).
6. Otherwise map the BDL and the PCM ring, fill the ring with a test tone,
   power the codec to D0 and wait for it, apply the EAPD coefficient of Realtek and
   `alc256_init` where Linux does, select the inputs of each path, unmute each amp
   at its 0 dB step, enable the pins (speakers off while headphones are in),
   raise EAPD, drive the codec GPIOs of an HP machine high, and join each DAC to
   the stream ([`src/controller/codec/program.rs`](../src/controller/codec/program.rs)).
7. Point the DMA position buffer at the BDL page on Intel, reset the first
   output stream descriptor with the full handshake and start it on four
   8 KiB periods ([`src/controller/stream_run/`](../src/controller/stream_run), `run`).

The serving loop ([`src/server/runner/run.rs`](../src/server/runner/run.rs)) reads the headphone jack every
500 ms and switches the speakers with it; a switch cut short by an
unanswered verb is made again at the next read that answers, whichever way
the jack then reads, so no speaker stays off with nothing plugged in. While
the codec does not answer
the wait doubles, and after six reads in a row unanswered (half a minute)
the codec is lost. The controller is then reset and the codec programmed
again, a playing stream started again from the top of its ring
(`codec_reset.rs`), up to three times with no answer between; after that
the loss is logged once and the jack is not read again
(`jack_schedule.rs`, `jack_poll.rs`). It waits up to 50 ms for the interrupt, then 5 ms for
a request. On each buffer completion it either marks `[HDA] play-complete`
once (tone mode) or, while a stream started with `OP_STREAM_START` is
running, copies queued PCM into each period the controller has finished, as
read from the DMA position buffer on Intel or LPIB elsewhere
([`src/controller/position.rs`](../src/controller/position.rs)), and fills a period the queue cannot cover
with silence ([`src/server/runner/refill.rs`](../src/server/runner/refill.rs)). A dry spell is one
underrun: the first is marked `[HDA] underrun`, and every period is
counted, said as `[HDA] playing: N min, P periods played, U underruns` once
a minute of stream time and as `[HDA] stream stop: ...` when the stream
stops ([`src/server/runner/refill_log.rs`](../src/server/runner/refill_log.rs)). The `nonos-driver-hda-soak`
build keeps one stream playing past its client's stop for 65 minutes, so a
boot log alone shows an hour of those lines ([`src/server/runner/soak.rs`](../src/server/runner/soak.rs)).

Teardown is the handles' Drop ([`src/handles/`](../src/handles)), and every way out of an
attempt after BAR0 is mapped goes through it, the silent verdict included,
in this order: the RUN of every stream engine cleared and seen clear, then the
CORB and RIRB engines' ([`src/controller/stop.rs`](../src/controller/stop.rs)), then DPLBASE cleared, the
controller put in reset with CRST seen low ([`src/controller/quiesce.rs`](../src/controller/quiesce.rs)), a
PCI Command write with Bus Master Enable clear, the interrupt unbound and
the register window unmapped, and only then the claim released. No DMA
grant is unmapped before the release. Each wait is bounded; an engine that
will not stop is logged by name and the teardown goes on.

The release is the real guard: the broker clears bus mastering itself and
reads it back before it drains the DMA grants (rings, BDL, PCM ring), so no
frame is freed under an engine still writing it. The Bus Master of the driver
write is defence in depth, by the masked form of the command write so that
it clears the bit: the plain form ORs a write that names only writable bits
into the register.

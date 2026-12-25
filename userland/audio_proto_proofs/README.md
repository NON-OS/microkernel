# audio_proto_proofs

Host proofs for the wire format of the audio service, `nonos_audio_proto`. The
server parses requests by fixed offset, so the format the clients build
is checked here against what the server reads.

| Tests | What they hold |
|---|---|
| `header_tests` | the 20-byte header round-trips |
| `tone_tests` | the 12-byte tone payload: frequency, duration, gain |
| `refusal_tests` | a frame the server refuses is answered under the op and request id it named, or zeros when too short |
| `stream_owner_tests` | a stream answers only the client that opened it |
| `pump_ahead_tests` | a period short of the clients' sound waits while the driver holds a period |
| `server/play_tests` | the pump and sink client from capsule source, on one busy core against drivers with their own queues at 48 kHz (`src/sim.rs`): ten minutes on HD Audio and on USB with no gap or underrun, a USB device pulled mid-play, and the master volume across every move |

`src/server/` holds the server side the tests decode with.

Run: `cargo test` in this directory. The audio path is described in
[Audio and media](../../docs/using/audio.md).

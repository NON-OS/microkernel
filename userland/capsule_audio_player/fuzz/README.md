# capsule_audio_player fuzz targets

cargo-fuzz targets for the decoders of the audio player, each driven on bytes
nobody vouched for as the player drives them, beyond the absence of a panic
holding the properties its file states at the top. Both are registered in
`fuzz/targets.json` under `ci`.

| Target | Input |
|---|---|
| `minimp3_frames` | minimp3 walked frame by frame as `decode/mp3.rs` walks a file, with the decoder state of the capsule |
| `wav_reader` | The WAV reader (`decode/wav.rs`, `decode/wav_pcm.rs`) parsed, read into a buffer of any size, sought anywhere and read again |

Run one locally with a nightly toolchain and cargo-fuzz:

    cd userland/capsule_audio_player/fuzz
    cargo fuzz run wav_reader -- -max_total_time=60

A crash leaves its input under `artifacts/<target>/`; the corpus each run
grows is under `corpus/<target>/`. CI runs each through
`nonos-ci/fuzz-run.sh`.

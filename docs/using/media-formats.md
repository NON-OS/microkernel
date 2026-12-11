# Media formats

The formats each NONOS app opens, read from the decoders it ships. A format
not listed here is not read.

## Images

| App | Formats | Limits | Where |
|---|---|---|---|
| Images (`image_viewer`) | PNG, JPEG, BMP, GIF (its first frame) | 20,000,000 pixels | `userland/capsule_image_viewer/src/viewer/budget.rs` |
| The image decode service (`image_codec`) | PNG, JPEG, BMP, GIF, raw LZ4 | 16,777,216 pixels, refused before any allocation | `userland/capsule_image_codec/src/server/handlers/decode_sized.rs` |
| Browser | PNG, JPEG, BMP, GIF, WebP (lossless VP8L, lossy VP8 key frames, alpha), ICO, SVG | the image budget of the page | `userland/capsule_browser/src/browser/image/sniff/probe.rs`, `image/webp/`, `image/svg/`, `image/ico.rs` |

GIF animation is not played: the first frame is shown
(`userland/toolkit/src/image/gif/decoder.rs`). AVIF and HEIC are not read.

## Audio

| App | Formats | Limits | Where |
|---|---|---|---|
| Music (`audio_player`) | MP3 (the vendored minimp3 decoder) | | `userland/capsule_audio_player/src/decode/minimp3_sys.rs` |
| Music | WAV, integer PCM, 8, 16 or 24 bits, any channel count | 8,000 to 384,000 samples a second, resampled to 48 kHz | `userland/capsule_audio_player/src/decode/wav_pcm.rs`, `userland/capsule_audio_player/src/resample.rs` |

FLAC, Ogg Vorbis, Opus and AAC are not read. Floating-point WAV is refused.

## Video

| App | Formats | Where |
|---|---|---|
| Video (`video_player`) | Motion-JPEG in AVI, each frame a JPEG (zune-jpeg 0.4), no sound | `userland/capsule_video_player/src/player/decode.rs`, `userland/nonos_avi` |

H.264, H.265, VP8, VP9 and AV1 are not decoded, in any container.

## Checking a claim here

Each row names the file that holds the decoder or its limit.

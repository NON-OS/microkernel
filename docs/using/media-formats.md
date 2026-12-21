# Media formats

The formats each NONOS app opens, read from the decoders it ships. A format
not listed here is not read.

## Images

| App | Formats | Limits | Where |
|---|---|---|---|
| Images (`image_viewer`) | PNG, JPEG, BMP, GIF (its first frame) | 20,000,000 pixels | [`budget.rs:35`](../../userland/capsule_image_viewer/src/viewer/budget.rs#L35 "MAX_PIXELS") |
| The image decode service (`image_codec`) | PNG, JPEG, BMP, GIF, raw LZ4 | 16,777,216 pixels, refused before any allocation | [`decode_sized.rs:27`](../../userland/capsule_image_codec/src/server/handlers/decode_sized.rs#L27 "MAX_OUT_PIXELS"), [`decode_sized.rs:23`](../../userland/capsule_image_codec/src/server/handlers/decode_sized.rs#L23 "lz4_raw") |
| Browser | PNG, JPEG, BMP, GIF, WebP (lossless VP8L, lossy VP8 key frames, alpha), ICO, SVG | the image budget of the page | [`probe.rs:26-30`](../../userland/capsule_browser/src/browser/image/sniff/probe.rs#L26-L30 "Png"), [`mod.rs:50-51`](../../userland/capsule_browser/src/browser/image/mod.rs#L50-L51 "svg"), [`mod.rs:28`](../../userland/capsule_browser/src/browser/image/mod.rs#L28 "ico") |

GIF animation is not played: the first frame is shown
([`decoder.rs:9`](../../userland/toolkit/src/image/gif/decoder.rs#L9 "first")). AVIF and HEIC are not read.

## Audio

| App | Formats | Limits | Where |
|---|---|---|---|
| Music (`audio_player`) | MP3 (the vendored minimp3 decoder) | | [`minimp3_sys.rs:49`](../../userland/capsule_audio_player/src/decode/minimp3_sys.rs#L49 "mp3dec_decode_frame") |
| Music | WAV, integer PCM, 8, 16 or 24 bits, any channel count | 8,000 to 384,000 samples a second, resampled to 48 kHz | [`wav_pcm.rs:51`](../../userland/capsule_audio_player/src/decode/wav_pcm.rs#L51 "bits"), [`resample.rs:24`](../../userland/capsule_audio_player/src/resample.rs#L24 "OUT_RATE"), [`resample.rs:29-30`](../../userland/capsule_audio_player/src/resample.rs#L29-L30 "MIN_SRC_RATE") |

FLAC, Ogg Vorbis, Opus and AAC are not read. Floating-point WAV is refused ([`wav_pcm.rs:51`](../../userland/capsule_audio_player/src/decode/wav_pcm.rs#L51 "bits")).

## Video

| App | Formats | Where |
|---|---|---|
| Video (`video_player`) | Motion-JPEG in AVI, each frame a JPEG (zune-jpeg 0.4), no sound | [`decode.rs:21`](../../userland/capsule_video_player/src/player/decode.rs#L21 "JpegDecoder"), [`Cargo.toml:32`](../../userland/capsule_video_player/Cargo.toml#L32 "zune"), [`lib.rs:34`](../../userland/nonos_avi/src/lib.rs#L34 "AviFile") |

H.264, H.265, VP8, VP9 and AV1 are not decoded, in any container.

## Checking a claim here

Each row names the file that holds the decoder or its limit.

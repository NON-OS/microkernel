# nonos_download

`nonos_download` decides everything about one file downloaded over HTTP/1.1, kept apart from the network and the file so every rule is held on the host: the URL, the request, what each response head means (follow a redirect, take the body from here, or refuse with a sentence), chunked bodies, the size limit, and whether what came is audio before anything is played ([`lib.rs:18`](src/lib.rs#L18 "download")). Music (or the Terminal) owns the stream and the file ([`lib.rs:21`](src/lib.rs#L21 "Music")). Its users are `capsule_audio_player` and `download_proofs` (their `Cargo.toml`). Pure, `no_std`, no I/O of its own.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    Url["https URL"] -->|request with Range| Head["response head"]
    Head -->|301 to 308, at most 5| Url
    Head -->|200 or 206 from here| Body["body, chunked or not"]
    Body -->|first bytes| Audio["MP3 or WAV"]
    Head -->|over 200 MiB or error status| Refused["refusal sentence"]
    Audio -->|anything else| Refused
    class Url ring3
    class Head ring3
    class Body ring3
    class Audio ring3
    class Refused refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## How it works

- [`parse`](src/url.rs#L37 "parse") takes `https` only, since over plain http an exit relay could read and change the file, and at most 2048 bytes ([`url.rs:42`](src/url.rs#L42 "http")).
- [`decide`](src/plan.rs#L39 "decide") follows 301, 302, 303, 307 and 308 up to [`MAX_REDIRECTS`](src/plan.rs#L25 "MAX_REDIRECTS") 5; a 200 starts the file over, so a server that ignores the range does not append a second copy; a 206 must start exactly where the file stopped; 416 from the end means the file was whole.
- A size over [`MAX_BYTES`](src/limit.rs#L22 "MAX_BYTES") 200 MiB is refused from the head ([`TOO_LARGE`](src/limit.rs#L25 "TOO_LARGE")).
- [`Chunked`](src/chunked.rs#L43 "Chunked") decodes a chunked body as it arrives, so no file is held whole.
- [`audio_start`](src/audio.rs#L46 "audio_start") believes an MP3 only when an ID3v2 tag holds together and a frame header has real version, layer, bit rate and sample rate, with a second frame where the first ends when the bytes reach that far; two bytes of `0xFF 0xE?` are not enough ([`audio.rs:21`](src/audio.rs#L21 "bytes")).

## What it holds

| File | Holds |
|---|---|
| [`src/url.rs`](src/url.rs#L27 "DlUrl") | the address and where a redirect points |
| [`src/request.rs`](src/request.rs#L31 "request") | the GET for a download or its rest, with a browser User-Agent ([`AGENT`](src/request.rs#L27 "AGENT")) |
| [`src/head.rs`](src/head.rs#L35 "parse_head") | the response head, read for what a download needs |
| [`src/plan.rs`](src/plan.rs#L28 "Decision") | what one head means |
| [`src/chunked.rs`](src/chunked.rs#L24 "ChunkError") | chunked decoding |
| [`src/limit.rs`](src/limit.rs#L22 "MAX_BYTES") | the size limit |
| [`src/audio.rs`](src/audio.rs#L30 "Audio") | MP3 or WAV from the first bytes |

## Run it

```
cargo test --manifest-path userland/nonos_download/Cargo.toml
```

Run here on 2026-12-14: 0 tests in the crate itself; its rules are held in `userland/download_proofs` (not run here).

## Limits

- MP3 and WAV only; any other audio is refused as not audio.
- No TLS, sockets or file writes; those belong to the caller.

# The engine ABI: frames and models

This page covers the frame every engine call travels in and the calls that open and describe models.

## Frames

Every request and every reply is a 16-byte `frame_v1` and then the
body of the call ([`abi/engine.toml:17-25`](../../abi/engine.toml#L17-L25 "frame_v1")). A reply echoes the op, sets `flags.reply`, and carries `status`: 0, or
a negative errno from `abi/syscalls.toml` `[errors]`, in which case it has
no body ([`abi/engine.toml:15-16`](../../abi/engine.toml#L15-L16 "flags.reply")). A body that carries tokens ends in a `u32` array whose length a
count field before it gives ([`abi/engine.toml:3-4`](../../abi/engine.toml#L3-L4 "u32 array")); a frame whose length disagrees with its counts
is `EINVAL` ([`userland/tide_abi/src/error.rs:34-39`](../../userland/tide_abi/src/error.rs#L34-L39 "Trailing")). A frame is at most 1 MiB, the IPC message limit ([`abi/engine.toml:11`](../../abi/engine.toml#L11 "max_frame_bytes")).

| Errno | When |
|---|---|
| `EINVAL` | Malformed frame, unknown enum value, a count that disagrees with the length ([`userland/tide_abi/src/error.rs:50-56`](../../userland/tide_abi/src/error.rs#L50-L56 "errno")) |
| `ENOSYS` | An op this engine version does not know ([`userland/tide_abi/src/error.rs:52`](../../userland/tide_abi/src/error.rs#L52 "UnknownOp")) |
| `ENOENT` | No such model handle, session, prefix or request, a session another process opened ([`userland/tide_engine/src/service/table.rs:117-123`](../../userland/tide_engine/src/service/table.rs#L117-L123 "named")), a model another process opened, named by any call ([`userland/tide_engine/src/service/table.rs:109-113`](../../userland/tide_engine/src/service/table.rs#L109-L113 "model_of")), or the close of such a model ([`userland/tide_engine/src/service/models.rs:64`](../../userland/tide_engine/src/service/models.rs#L64 "m.owner == caller")) |
| `ESRCH` | A model handle, session or request an engine.tide gave before it ended: each carries the start of the engine that gave it, and the engine started again refuses it, never taking it for one of its own ([`userland/tide_engine/src/service/table.rs:94-99`](../../userland/tide_engine/src/service/table.rs#L94-L99 "this_start"), [`userland/tide_engine/src/service/table.rs:118-121`](../../userland/tide_engine/src/service/table.rs#L118-L121 "ESRCH")) |
| `EACCES` | A model digest the signed catalogue does not pin ([`userland/capsule_tide/src/host/open.rs:61`](../../userland/capsule_tide/src/host/open.rs#L61 "EACCES")) |
| `ENOMEM` | No room in the heap for the cache a request needs ([`userland/tide_engine/src/engine/sessions.rs:87-94`](../../userland/tide_engine/src/engine/sessions.rs#L87-L94 "admit_cache")) |
| `EBUSY` | The session already has a request running ([`userland/tide_engine/src/engine/submit.rs:41-42`](../../userland/tide_engine/src/engine/submit.rs#L41-L42 "EBUSY")) |
| `ERANGE` | The request would run past the context of the model ([`userland/tide_engine/src/engine/sessions.rs:88-89`](../../userland/tide_engine/src/engine/sessions.rs#L88-L89 "ERANGE")) |
| `E2BIG` | More tokens than one frame can carry ([`userland/tide_abi/src/error.rs:53`](../../userland/tide_abi/src/error.rs#L53 "TooBig")) |
| `EIO` | The drive failed a read the tide needed ([`userland/capsule_tide/src/host/open.rs:84`](../../userland/capsule_tide/src/host/open.rs#L84 "EIO")) |

## Models

`open_model` names a model by the SHA-256 the signed model catalogue pins,
and optionally a fitted model and an adapter by theirs ([`abi/engine.toml:82-94`](../../abi/engine.toml#L82-L94 "open_model")); engine.tide keeps no
adapters, and a non-zero adapter digest is `EINVAL` ([`userland/capsule_tide/src/host/open.rs:55-60`](../../userland/capsule_tide/src/host/open.rs#L55-L60 "adapters")). `model_info_v1.streamed`
says the model is larger than the memory of the engine and rides the tide from
the SSD, a layer at a time ([`abi/engine.toml:96-97`](../../abi/engine.toml#L96-L97 "streamed")). With `allow_fitted`, the engine may serve a
fitted model (the experts of the full model the work of this machine
chooses most, kept in memory) only if it passed the same sealed
tests as the full one ([`abi/engine.toml:83-84`](../../abi/engine.toml#L83-L84 "allow_fitted")); the receipt names whichever produced the tokens.
engine.tide serves a fitted mixture when the model is streamed ([`userland/capsule_tide/src/host/open.rs:104-107`](../../userland/capsule_tide/src/host/open.rs#L104-L107 "streamed")). The file of a fitted
model is `tide.fitted.v1`, the SHA-256 of the full model, then per layer
a bitmap of the experts kept (expert e at bit e % 8 of byte e / 8), and
the fitted digest is SHA-256 of that file ([`userland/tide_engine/src/tide/fitted_file.rs:16-19`](../../userland/tide_engine/src/tide/fitted_file.rs#L16-L19 "tide.fitted.v1")). Its length follows from the
shape of the model ([`userland/tide_engine/src/tide/fitted_file.rs:51-52`](../../userland/tide_engine/src/tide/fitted_file.rs#L51-L52 "file_len")), so a host lays it on the disk plan beside the model
(`tide-fit` writes it, [`userland/tide_bench/src/bin/tide_fit.rs:16`](../../userland/tide_bench/src/bin/tide_fit.rs#L16 "tide-fit")) and engine.tide imports it as
`/tide-fitted-<digest in hex>` by digest and length, the kernel checking
the hash ([`userland/capsule_tide/src/text.rs:40-41`](../../userland/capsule_tide/src/text.rs#L40-L41 "tide-fitted-")), and serves it if it is a fit of the model opened and its
experts fit the memory left. A fitted mixture gives the
bits of the full model, so it passes every test the full model passes. Any other request
is served the full model, and says why on the kernel log ([`userland/capsule_tide/src/fitted/rule.rs:17-22`](../../userland/capsule_tide/src/fitted/rule.rs#L17-L22 "sealed test"), [`userland/capsule_tide/src/host/fit.rs:16-18`](../../userland/capsule_tide/src/host/fit.rs#L16-L18 "kernel log")).

A model split across files (the gguf-split `-00001-of-0000N` parts) is named
by the digest of its first part, the part that holds the metadata of the model; the
engine opens the other parts the catalogue pins beside it ([`userland/tide_engine/src/catalogue.rs:78-84`](../../userland/tide_engine/src/catalogue.rs#L78-L84 "files")), checks each
against its own digest, and reads them as one model ([`userland/capsule_tide/src/host/open.rs:64-84`](../../userland/capsule_tide/src/host/open.rs#L64-L84 "pinned")).

# The engine ABI: frames and models

This page covers the frame every engine call travels in and the calls that open and describe models.

## Frames

Every request and every reply is a 16-byte `frame_v1` and then the
body of the call. A reply echoes the op, sets `flags.reply`, and carries `status`: 0, or
a negative errno from `abi/syscalls.toml` `[errors]`, in which case it has
no body. A body that carries tokens ends in a `u32` array whose length a
count field before it gives; a frame whose length disagrees with its counts
is `EINVAL`. A frame is at most 1 MiB, the IPC message limit.

| Errno | When |
|---|---|
| `EINVAL` | Malformed frame, unknown enum value, a count that disagrees with the length |
| `ENOSYS` | An op this engine version does not know |
| `ENOENT` | No such model handle, session, prefix or request, or a session or request record another process opened |
| `EACCES` | A model digest the signed catalogue does not pin, or bytes that do not hash to it |
| `ENOMEM` | No room for the session cache even after hibernating idle ones |
| `EBUSY` | The session already has a request running |
| `ERANGE` | The request would run past the context of the model |
| `E2BIG` | More tokens than one frame can carry |
| `EIO` | The drive failed a read the tide needed |

## Models

`open_model` names a model by the SHA-256 the signed model catalogue pins,
and optionally a fitted model and an adapter by theirs. The engine maps the
model as a read-only kernel object, shared by every session on it: a second
agent on the same model adds only its own cache. `model_info_v1.streamed`
says the model is larger than the memory of the engine and rides the tide from
the SSD, a layer at a time. With `allow_fitted`, the engine may serve a
fitted model (a compact model of the experts and neurons the work of this machine
uses, with the full model as fallback) only if it passed the same sealed
tests as the full one; the receipt names whichever produced the tokens.
engine.tide serves a fitted mixture when the model is streamed. The file of a fitted
model is `tide.fitted.v1`, the SHA-256 of the full model, then per layer
a bitmap of the experts kept (expert e at bit e % 8 of byte e / 8), and
the fitted digest is SHA-256 of that file. Its length follows from the
shape of the model, so a host lays it on the disk plan beside the model
(`tide-fit` writes it) and engine.tide imports it as
`/tide-fitted-<digest in hex>` by digest and length, the kernel checking
the hash, and serves it if it is a fit of the model opened and its
experts fit the memory left. A fitted mixture gives the
bits of the full model, so it passes every test the full model passes. Any other request
is served the full model, and says why on the kernel log.

A model split across files (the gguf-split `-00001-of-0000N` parts) is named
by the digest of its first part, the part that holds the metadata of the model; the
engine opens the other parts the catalogue pins beside it, checks each
against its own digest, and reads them as one model.

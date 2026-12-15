# Tide interfaces

This page is for someone calling Tide or hosting it. It lists what the
engine offers and what it needs from whoever runs it. The bytes of every
call are pinned in `abi/engine.toml` (version 1) and described in
[docs/abi/engine.md](../../abi/engine.md).

## What callers get: the engine ABI

A caller sends 16-byte `frame_v1` frames and a body to the service
`engine.tide` (port 4620) and reads replies on `endpoint.tide.reply`
(4621). Errors are negative errnos from `abi/syscalls.toml`.

| Op | Number | What it does |
|---|---|---|
| `open_model` | 1 | Opens a model by the SHA-256 the signed catalogue pins |
| `close_model` | 2 | Releases a model handle |
| `put_prefix` | 3 | Runs a shared prefix once, for sessions to open on |
| `open_session` | 4 | A session with its priority, mode, cache width and sampling |
| `submit` | 5 | One request: prompt tokens and a token budget |
| `poll` | 6 | Tokens made so far and the state of the request |
| `cancel` | 7 | Stops a request |
| `hibernate` | 8 | Moves a session cache to the volume |
| `resume` | 9 | Brings it back |
| `close_session` | 10 | Releases a session |
| `receipt` | 11 | the receipt of the finished request |
| `status` | 12 | The engine counters |
| `record` | 13 | The inference record a replay re-runs |
| `replay` | 14 | Re-runs a record: a match, or the first token that differs |
| `put_source` | 15 | Text a copy draft proposes from |

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
stateDiagram-v2
    [*] --> Open: open_session
    Open --> Running: submit
    Running --> Running: poll (tokens so far)
    Running --> Finished: budget, stop token or cancel
    Finished --> Running: submit
    Open --> Asleep: hibernate
    Asleep --> Open: resume
    Finished --> [*]: close_session
    Open --> [*]: close_session
```

A session that is asleep holds no cache and rides no wave. A session
whose owning process has exited is closed before a new session opens.

## What the engine needs: traits

The engine is `no_std` with `alloc`. Its host supplies:

| Trait | Module | What it gives the engine |
|---|---|---|
| `Pool` | `pool` | `chunks(data, chunk_len, f)`: calls `f` once per chunk, on any worker, in any order |
| `Store` | `model::store` | The bytes of a tensor, for a model held in memory |
| `PartRead` | `tide::parts` | Bytes of a model part at an offset, for a streamed model |
| `Prefetch` | `tide::prefetch` | Reads of file ranges started ahead of use, taken in order |
| `Vault` | `engine::hibernate` | Where a sleeping session cache goes, with its SHA-256 |
| `Host` | `service::host` | Model opening against the catalogue, runners, the clock, the event log, whether a process is alive |

`Runner` (`engine::runner`) is the interface of the engine between a
wave and where the weights are: `run(rows, tokens, kvs, logits_for)`
returns the logits of the rows asked for. `Resident`, `Streamed`, `Held`
and `Riding` implement it.

## What the capsule needs from the kernel

`capsule_tide` holds the capabilities IPC, Memory, FileSystem,
StoreWrite and StreamImport (`0x4_0400_0058`); Debug (`0x100`) is
optional. It reads models through `MkDataRead`, has each model file held
to its pinned digest and length by `MkDataImport`, and writes each
model `engine_stats` record (NEVL kind 0x0401) once a second as a
kernel log line for the producer of the event log.

## Errors

| Errno | When |
|---|---|
| `EINVAL` | A malformed frame or a count that disagrees with the length |
| `ENOENT` | No such model, session, prefix or request, or one another process opened |
| `EACCES` | A digest the catalogue does not pin, or bytes that do not hash to it |
| `ENOMEM` | No room for a cache even after hibernating idle sessions |
| `EBUSY` | The session already has a request running |
| `ERANGE` | The request would run past the context of the model |
| `EIO` | The drive failed a read the tide needed |

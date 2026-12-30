# Tide interfaces

This page is for someone calling Tide or hosting it. It lists what the
engine offers and what it needs from whoever runs it. The bytes of every
call are pinned in `abi/engine.toml` (version 1,
[`abi/engine.toml:8`](../../../abi/engine.toml#L8 "version")) and described in
[docs/abi/engine.md](../../abi/engine.md).

## What callers get: the engine ABI

A caller sends 16-byte `frame_v1` frames and a body to the service
`engine.tide` (port 4620) and reads replies on `endpoint.tide.reply`
(4621) ([`abi/engine.toml:18`](../../../abi/engine.toml#L18 "size_bytes"),
[`capsule_tide/Capsule.mk:8`](../../../userland/capsule_tide/Capsule.mk#L8 "CAPSULE_SERVICE_ENDPOINT"),
[`capsule_tide/Capsule.mk:9`](../../../userland/capsule_tide/Capsule.mk#L9 "CAPSULE_REPLY_ENDPOINT")). Errors are
negative errnos from `abi/syscalls.toml` ([`src/error.rs:29`](../../../userland/tide_abi/src/error.rs#L29 "EINVAL")).

| Op | Number | What it does |
|---|---|---|
| `open_model` | 1 | Opens a model by the SHA-256 the signed catalogue pins ([`abi/engine.toml:31`](../../../abi/engine.toml#L31 "open_model")) |
| `close_model` | 2 | Releases a model handle ([`abi/engine.toml:32`](../../../abi/engine.toml#L32 "close_model")) |
| `put_prefix` | 3 | Runs a shared prefix once, for sessions to open on ([`abi/engine.toml:33`](../../../abi/engine.toml#L33 "put_prefix")) |
| `open_session` | 4 | A session with its priority, mode, cache width and sampling ([`abi/engine.toml:34`](../../../abi/engine.toml#L34 "open_session")) |
| `submit` | 5 | One request: prompt tokens and a token budget ([`abi/engine.toml:35`](../../../abi/engine.toml#L35 "submit")) |
| `poll` | 6 | Tokens made so far and the state of the request ([`abi/engine.toml:36`](../../../abi/engine.toml#L36 "poll")) |
| `cancel` | 7 | Stops a request ([`abi/engine.toml:37`](../../../abi/engine.toml#L37 "cancel")) |
| `hibernate` | 8 | Moves a session cache to the volume ([`abi/engine.toml:38`](../../../abi/engine.toml#L38 "hibernate")) |
| `resume` | 9 | Brings it back ([`abi/engine.toml:39`](../../../abi/engine.toml#L39 "resume")) |
| `close_session` | 10 | Releases a session ([`abi/engine.toml:40`](../../../abi/engine.toml#L40 "close_session")) |
| `receipt` | 11 | The receipt of the finished request ([`abi/engine.toml:41`](../../../abi/engine.toml#L41 "receipt")) |
| `status` | 12 | The engine counters ([`abi/engine.toml:42`](../../../abi/engine.toml#L42 "status")) |
| `record` | 13 | The inference record a replay re-runs ([`abi/engine.toml:43`](../../../abi/engine.toml#L43 "record")) |
| `replay` | 14 | Re-runs a record: a match, or the first token that differs ([`abi/engine.toml:44`](../../../abi/engine.toml#L44 "replay")) |
| `put_source` | 15 | Text a copy draft proposes from ([`abi/engine.toml:45`](../../../abi/engine.toml#L45 "put_source")) |
| `depart` | 16 | Takes a session out of its engine, as an image ([`abi/engine.toml:46`](../../../abi/engine.toml#L46 "depart")) |
| `arrive` | 17 | Opens that image as a session in another engine of the same model ([`abi/engine.toml:47`](../../../abi/engine.toml#L47 "arrive")) |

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

A session that is asleep holds no cache and rides no wave
([`engine/hibernate.rs:18`](../../../userland/tide_engine/src/engine/hibernate.rs#L18 "memory")). A session
whose owning process has exited is closed before a new session opens and before each wave
([`userland/tide_engine/src/service/sessions.rs:95`](../../../userland/tide_engine/src/service/sessions.rs#L95 "alive"), [`service/waves.rs:35`](../../../userland/tide_engine/src/service/waves.rs#L35 "reap")).

## What the engine needs: traits

The engine is `no_std` with `alloc` ([`src/lib.rs:20`](../../../userland/tide_engine/src/lib.rs#L20 "no_std")). Its host supplies:

| Trait | Module | What it gives the engine |
|---|---|---|
| `Pool` | `pool` | `chunks(data, chunk_len, f)`: calls `f` once per chunk, on any worker, in any order ([`pool/chunks.rs:22`](../../../userland/tide_engine/src/pool/chunks.rs#L22 "chunks")) |
| `Store` | `model::store` | The bytes of a tensor, for a model held in memory ([`model/store.rs:22`](../../../userland/tide_engine/src/model/store.rs#L22 "Store")) |
| `PartRead` | `tide::parts` | Bytes of a model part at an offset, for a streamed model ([`tide/parts.rs:26`](../../../userland/tide_engine/src/tide/parts.rs#L26 "PartRead")) |
| `Prefetch` | `tide::prefetch` | Reads of file ranges started ahead of use, taken in order ([`tide/prefetch.rs:32`](../../../userland/tide_engine/src/tide/prefetch.rs#L32 "Prefetch")) |
| `Vault` | `engine::hibernate` | Where a sleeping session cache goes, with its SHA-256 ([`engine/hibernate.rs:29`](../../../userland/tide_engine/src/engine/hibernate.rs#L29 "Vault")) |
| `Host` | `service::host` | Model opening against the catalogue, runners, the clock, the event log, whether a process is alive ([`service/host.rs:22`](../../../userland/tide_engine/src/service/host.rs#L22 "Host")) |

`Runner` (`engine::runner`) is the interface of the engine between a
wave and where the weights are: `run(rows, tokens, kvs, logits_for)`
returns the logits of the rows asked for ([`engine/runner.rs:25`](../../../userland/tide_engine/src/engine/runner.rs#L25 "Runner")).
`Resident`, `Streamed`, `Held`, `Riding` and `Split` implement it
([`engine/runner.rs:48`](../../../userland/tide_engine/src/engine/runner.rs#L48 "Resident"), [`userland/tide_engine/src/engine/split.rs:44`](../../../userland/tide_engine/src/engine/split.rs#L44 "Split"),
[`engine/split.rs:35`](../../../userland/tide_engine/src/engine/split.rs#L35 "Split")).

## What the capsule needs from the kernel

`capsule_tide` holds the capabilities IPC, Memory, FileSystem,
GraphicsSurfaceCreate, StoreWrite and StreamImport (`0x4_0400_1058`); Debug
(`0x100`) is optional ([`capsule_tide/Capsule.mk:18`](../../../userland/capsule_tide/Capsule.mk#L18 "CAPSULE_REQUIRED_CAPS"),
[`capsule_tide/spawn.rs:57`](../../../src/userspace/capsule_tide/spawn.rs#L57 "GraphicsSurfaceCreate")). It reads
models through `MkDataRead`, has each model file held to its pinned digest
and length by `MkDataImport` ([`src/volume.rs:56`](../../../userland/capsule_tide/src/volume.rs#L56 "mk_data_import")),
and writes each model `engine_stats` record (NEVL kind 0x0401) once a
second as a kernel log line for the producer of the event log
([`engine/stats.rs:26`](../../../userland/tide_engine/src/engine/stats.rs#L26 "KIND"), [`service/waves.rs:26`](../../../userland/tide_engine/src/service/waves.rs#L26 "STATS_EVERY_MS"),
[`src/text.rs:47`](../../../userland/capsule_tide/src/text.rs#L47 "stats_line")).

## Errors

| Errno | When |
|---|---|
| `EINVAL` | A malformed frame or a count that disagrees with the length ([`src/error.rs:49`](../../../userland/tide_abi/src/error.rs#L49 "WireError")) |
| `ENOENT` | No such model, session, prefix or request, or one another process opened ([`engine/sessions.rs:73`](../../../userland/tide_engine/src/engine/sessions.rs#L73 "ENOENT")) |
| `ESRCH` | A model, session or request of an engine.tide that ended, refused by the engine started again ([`service/table.rs:94`](../../../userland/tide_engine/src/service/table.rs#L94 "this_start")) |
| `EACCES` | A digest the catalogue does not pin, or bytes that do not hash to it ([`host/open.rs:61`](../../../userland/capsule_tide/src/host/open.rs#L61 "EACCES")) |
| `ENOMEM` | No room in the heap for the whole cache of a request ([`engine/sessions.rs:93`](../../../userland/tide_engine/src/engine/sessions.rs#L93 "ENOMEM")) |
| `EBUSY` | The session already has a request running ([`engine/submit.rs:42`](../../../userland/tide_engine/src/engine/submit.rs#L42 "EBUSY")) |
| `ERANGE` | The request would run past the context of the model ([`engine/sessions.rs:89`](../../../userland/tide_engine/src/engine/sessions.rs#L89 "ERANGE")) |
| `EIO` | The drive failed a read the tide needed ([`engine/prefix.rs:56`](../../../userland/tide_engine/src/engine/prefix.rs#L56 "EIO")) |

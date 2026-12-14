# nonos-proof-verify-wasm

The proof verifier compiled to a WebAssembly module that a page loads with plain `WebAssembly.instantiate`: no bindings and no imports ([`Cargo.toml:17`](Cargo.toml#L17 "WebAssembly")). It runs the same `cli` as the `nonos-proof-verify` command over files the page hands it, so for the same arguments and files it prints the same report and returns the same exit code ([`src/lib.rs:102`](src/lib.rs#L102 "cli")). The page in [`../web`](../web) is its only user; the parent [README](../README.md) describes the verifier itself.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    page[Page in a tab] -->|npv_file| store[File map]
    page -->|npv_run args| run[run]
    store -->|read by name| run
    run -->|same cli| verifier[nonos-proof-verify cli]
    verifier -->|stdout stderr code| out[Output buffers]
    out -->|npv_stdout npv_stderr| page
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    class page,store,run,out ring3
    class verifier trusted
```

## How it works

- Files live in a `BTreeMap` by name inside one `Mutex` state; `npv_reset` clears files and output ([`src/lib.rs:53`](src/lib.rs#L53 "State"), [`src/lib.rs:68`](src/lib.rs#L68 "npv_reset")).
- A file the arguments name and the page never handed over reads as missing, exactly as on disk, so the run returns could-not-check ([`src/lib.rs:100`](src/lib.rs#L100 "missing_file")).
- Arguments arrive NUL-separated without the program name; bytes that are not UTF-8 return 2 ([`src/lib.rs:113`](src/lib.rs#L113 "npv_run")).
- Buffers are allocated with 8-byte alignment; a zero or oversized length gives null ([`src/buffers.rs:25`](src/buffers.rs#L25 "npv_alloc")).
- Output copies at most the buffer length and always returns the full length, so the page can size a second call ([`src/output.rs:21`](src/output.rs#L21 "copy_out")).

## Interface

| Export | Returns |
|---|---|
| `npv_alloc(len)` | a buffer the page fills, or null |
| `npv_free(ptr, len)` | nothing; returns the buffer |
| `npv_reset()` | nothing; forgets files and output |
| `npv_file(name, name_len, data, len)` | 0, or 100 for a name not UTF-8 or a null buffer ([`src/lib.rs:51`](src/lib.rs#L51 "BAD")) |
| `npv_run(args, len)` | 0 verified, 1 failed, 2 could not check |
| `npv_stdout(buf, len)`, `npv_stderr(buf, len)` | full length of the report |

The table restates the module doc at [`src/lib.rs:22`](src/lib.rs#L22 "npv_alloc").

## What it holds

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | state, `npv_reset`, `npv_file`, `run`, `npv_run` |
| [`src/buffers.rs`](src/buffers.rs) | `npv_alloc`, `npv_free`, checked byte views |
| [`src/output.rs`](src/output.rs) | `npv_stdout`, `npv_stderr` |
| [`src/tests.rs`](src/tests.rs) | one host test of the whole interface |

## What the test shows

`the_page_answers_as_the_command_does` verifies a capsule trailer against the committed fixtures, then shows a changed capability bit fails with 1, a file never handed over gives 2, a flipped trailer byte fails, and a reset forgets every file ([`src/tests.rs:46`](src/tests.rs#L46 "the_page_answers_as_the_command_does")). It is one test because each instance has one state ([`src/tests.rs:44`](src/tests.rs#L44 "state")).

## Run it

```sh
cargo test --release --manifest-path nonos-proof-verify/wasm/Cargo.toml
cargo build --release --target wasm32-unknown-unknown --manifest-path nonos-proof-verify/wasm/Cargo.toml
nix build .#proof-verify-web
```

Not run here on 2026-12-14: the offline build lacks the `cc` crate in the local registry. The byte-for-byte comparison with the command line is `web/smoke.mjs`, described in the parent [README](../README.md). CI builds the module twice from source and fails unless both give the same bytes ([`ci-proof-verify-web.yml:3`](../../.github/workflows/ci-proof-verify-web.yml#L3 "proof-verify-web")).

## Limits

- One state per instance: two runs in one module share files until `npv_reset` ([`src/lib.rs:59`](src/lib.rs#L59 "STATE")).
- The module verifies only what the command line verifies; it adds no check of its own.
- The release profile aborts on panic ([`Cargo.toml:40`](Cargo.toml#L40 "panic")).

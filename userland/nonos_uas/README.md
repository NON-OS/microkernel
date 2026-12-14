# nonos_uas

`nonos_uas` is USB Attached SCSI without I/O: the UAS alternate of a mass-storage interface (protocol 62h) and its four pipes, the information units on the command and status pipes, tags, and the steps of one command ([`lib.rs:16`](src/lib.rs#L16 "UAS")). The SCSI command comes through the [`ScsiCommand`](src/command.rs#L30 "ScsiCommand") trait, so a one-file adapter fits it to whatever SCSI crate the caller has. Its user is `capsule_driver_usb_msc`, with `uas_proofs` and `usb_msc_proofs` on the host (their `Cargo.toml`).

## How it works

- [`uas_pipes`](src/pipes.rs#L31 "uas_pipes") finds the four bulk pipes by their Pipe Usage descriptors (1 command, 2 status, 3 data-in, 4 data-out) and, at SuperSpeed, the stream count from the companion ([`pipes.rs:16`](src/pipes.rs#L16 "UAS")).
- Each command in flight has its own tag from 1; at SuperSpeed the tag is the stream, so the stream count bounds the tags ([`tags.rs:16`](src/tags.rs#L16 "Tags")).
- On USB 2 the device says READ READY or WRITE READY before data moves; at SuperSpeed the data moves on the stream at once. A Sense IU with the tag ends the command; a Response IU fails it ([`exchange.rs:18`](src/exchange.rs#L18 "READY")).
- An IU for another tag or after the command ended is let go and counted; the status pipe is read again at most [`DROPS_MAX`](src/heed.rs#L30 "DROPS_MAX") 8 times, so a silent device is not waited on for ever.

## What it holds

| File | Holds |
|---|---|
| [`src/command.rs`](src/command.rs#L22 "DataDir") | the `ScsiCommand` trait |
| [`src/pipes.rs`](src/pipes.rs#L31 "uas_pipes"), [`src/pipe.rs`](src/pipe.rs#L28 "UasPipes") | pipes from the configuration |
| [`src/iu.rs`](src/iu.rs#L37 "command_iu") | Command IU (32 bytes) and Task Management IU (16 bytes) |
| [`src/status.rs`](src/status.rs#L49 "status_iu") | READ READY, WRITE READY, Sense and Response IUs |
| [`src/tags.rs`](src/tags.rs#L21 "Tags") | tags in use |
| [`src/exchange.rs`](src/exchange.rs#L27 "Exchange"), `heed.rs`, `step.rs` | one exchange, step by step |

## Run it

```
cargo test --manifest-path userland/nonos_uas/Cargo.toml
```

Run here on 2026-12-14: 0 tests in the crate itself; the properties are in `userland/uas_proofs` (not run here). The crate declares a `kani` cfg in `Cargo.toml`.

## Limits

- Every layout is recalled from USB UAS 1.0 and T10 UAS and marked unverified ([`lib.rs:17`](src/lib.rs#L17 "unverified")).
- No SCSI command set here; that is the caller crate.

# service

`service` (crate `nonos-example-service`, binary `echo_service`) registers the name `example.echo` on port 5000 and replies to every message with the same bytes ([`main.rs:26`](src/main.rs#L26 "main")). It shows the service and IPC calls of `nonos_runtime`. It is an example only: no `Capsule.mk` builds it ([examples index](../README.md)).

The loop, from [`src/main.rs:27`](src/main.rs#L27 "register"):

```rust
    if !service::register(b"example.echo", PORT) {
        exit(1);
    }
    let mut buf = [0u8; 256];
    loop {
        let mut sender: u32 = 0;
        let n = ipc::recv_from(PORT as u64, &mut buf, 0, &mut sender);
        if n > 0 {
            let _ = ipc::reply(sender, &buf[..n as usize]);
        } else {
            yield_now();
        }
```

## What it holds

| File | Holds |
|---|---|
| [`src/main.rs`](src/main.rs#L22 "CAPS") | the capability word (CoreExec, IPC, Memory, RegisterService), [`PORT`](src/main.rs#L24 "PORT") 5000, the echo loop |

## Run it

It is `no_std` and `no_main` for a NONOS user target. On the host, `cargo build` of its manifest stops at E0152 (a second `panic_impl` lang item beside `std`), as checked for `hello` here on 2026-12-14. It has no tests.

## Limits

- A message longer than the 256 byte buffer is not handled beyond what `recv_from` returns.
- A failed registration exits with 1; nothing else is reported.
- Not signed, enrolled or carried by any image.

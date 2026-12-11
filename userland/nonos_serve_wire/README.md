# nonos_serve_wire

The frames between the capsule the SERVE_ONE names of a box (the SimpleX window,
`app.simplex`) and the Linux personality that serves the one loopback of the box
port. Both sides import this crate, so the numbers cannot drift: the
header, the four ops, the statuses and the bounds are in `src/ops.rs`, and
`src/lib.rs` has the table of what each op carries. The design is
the SERVE_ONE design.

`cargo test` holds the codec: a `len` that is not the body, a body past
64 KiB, a bad magic or op, and a question its op may not carry are refused.

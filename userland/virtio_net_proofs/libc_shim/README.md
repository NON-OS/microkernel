# virtio_net_proofs_libc_shim

The things the included driver files take from `nonos_libc`.

It is the `nonos_libc` that `virtio_net_proofs` and its fuzz target build
against on the host, in place of the real libc. It exists only for host
tests and fuzzing: no capsule and no image links it.

It has no tests of its own; the crates that use it test through it. A call a
mounted file makes that the shim does not provide is a build error in those
crates, never a silent default.

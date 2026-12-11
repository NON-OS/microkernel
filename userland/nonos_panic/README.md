# nonos-panic

The native runtime `#[panic_handler]`: it exits with 134 through `MEXT` and
prints nothing. `nonos_runtime` links it. See [the libc and std page](../../docs/userland/libc.md).

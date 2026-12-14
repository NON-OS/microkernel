# gfx_pool_proofs_libc_shim

The `nonos_libc` that [`gfx_pool_proofs`](../README.md) links on the host in
place of the real libc, named `nonos_libc` so the mounted surface pool files
resolve their `use` lines unchanged ([`Cargo.toml`](Cargo.toml)). It models
anonymous mappings, the driver pid, the compositor service and the surface
registry on the kernel rules, and lets a test read back what is mapped and
registered or cue a call to refuse ([`src/lib.rs:17`](src/lib.rs#L17 "nonos_libc")).
No capsule and no image links it.

| Module | What it stands in for |
|---|---|
| [`mem.rs`](src/mem.rs#L25 "POISON") | anonymous mappings as host memory, handed out filled with `POISON` so only the zeroing of the driver makes a page zero |
| [`mem_read.rs`](src/mem_read.rs#L24 "maps") | what a test reads back of the mappings, and the cue that refuses one |
| [`registry.rs`](src/registry.rs#L29 "Entry"), [`share.rs`](src/share.rs#L25 "mk_surface_share") | the surface registry: register answers a sid, share answers the handle |
| [`surface_registry.rs`](src/surface_registry.rs#L20 "SURFACE_SHARE_WRITE") | the registry types, field for field as libc defines them |
| [`service.rs`](src/service.rs#L23 "OWN_PID") | the driver pid, and the compositor service, absent until a test registers it |
| [`proc_stat.rs`](src/proc_stat.rs#L20 "procstat_header") | `MkProcStat` with no process table |
| [`cues.rs`](src/cues.rs#L26 "live") | the registry read-back and refusal cues |

The shim has no tests of its own.

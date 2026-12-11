# capsule_tide_proofs

Host tests for the parts of `capsule_tide` that make no system call,
mounted by `#[path]` so the source of the capsule is what runs:

- `text.rs`: the names of the data volume for model files and sleeping caches,
  the `[TIDE] nevl` stats line and the `[TIDE] workers` line, and the heap
  sizes taken from the memory the kernel reports free.
- `crew/`: the worker crew the pool of the engine runs on, here on host threads
  with the 64 KiB worker stacks of NONOS: every chunk of a job runs once and
  gives what one thread gives over many rounds, a job posted from inside a
  job runs in place, and the engine sixteen-row tile kernels (AMX where
  the host has it) fit the stack of a worker.

What the capsule runs beyond these, opening split models, the owning
runners and the service, is that of the engine, proven in `tide_engine_proofs`.

Run with `cargo test --release` from this directory.

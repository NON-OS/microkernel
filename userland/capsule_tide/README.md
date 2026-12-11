# capsule_tide: engine.tide

The Tide engine as a NONOS capsule. Agents find it by the service name
`engine.tide` (port 4620, replies on `endpoint.tide.reply`, 4621) and speak
the engine ABI (`abi/engine.toml`, `docs/abi/engine.md`) to it: the
service in `tide_engine::service` answers each frame, and between requests,
while any session has work, the capsule runs a wave, so a caller polling
for tokens finds the engine moving.

- **Models.** `open_model` names a model by digest. The capsule opens only
  models of the signed set (`tide_engine::catalogue`, MODELS.md), a split
  model by the digest of its first part. Each file is held to its pinned
  SHA-256 and length by the import record of the kernel (`MkDataImport`): a
  file the disk plan carries is imported at its first use and checked
  whole, later opens are answered from the record, and a file of the name
  that was not imported at that digest is refused. The parts' headers are joined, and the model is held
  in memory when it fits what is left of the half of the heap for models, or
  rides the tide from the volume, a unit at a time (`tide::Parts` over
  `MkDataRead`).
- **Workers.** A worker thread for every processor beyond the first (the
  kernel process-stat count, at most 15), each on libc guarded worker
  stack, shares the chunks of every matmul with the serving thread (`tide_engine::pool::Crew`,
  `workers`). They sleep on the kernel futex between jobs and make no IPC
  call. The count leaves once as `[TIDE] workers <n>`.
- **Memory.** The heap is backed when it is made, so it is sized once at
  start: a quarter of the memory the machine has free, between 64 MiB and
  4 GiB, leaving the rest to the services beside it.
- **Sleeping sessions.** A session put to sleep has its cache fed to the
  volume as `/tide-sleep-<id>`, whose length and SHA-256 are known before
  its first byte, so the volume links it only whole; waking reads it back
  and removes it.
- **Stats.** Once a second each model `engine_stats` record leaves as a
  kernel log line, `[TIDE] nevl 0401 0004 <body hex>`, for the event log
  producer to read through `MkLogTail` and frame into the log.
- **Capabilities.** IPC, Memory, FileSystem (models off the volume),
  StoreWrite (a model imported from the disk plan, held by the kernel to
  its signed digest) and StreamImport (sleeping caches): `0x4_0400_0058`. Debug (`0x100`) is
  optional, granted only by a kernel built with `capsule-serial-debug`;
  without it the [TIDE] lines, the stats records among them, do not reach
  the kernel log, and the counters of the engine remain the ABI `status`.

`capsule_tide_proofs` holds the volume names, the stats and workers lines
and the heap sizes on a host, and runs the crew on host threads with
The 64 KiB worker stacks of NONOS: every chunk once over many rounds, a job
from inside a job in place, and the tile kernels (AMX where the host has
it) inside the stack of a worker. What the capsule runs, opening split models from parts,
the owning runners and the service, is that of the engine, proven in
`tide_engine_proofs`.

## Built, and what remains

The capsule builds for `x86_64-nonos-user` and `aarch64-nonos-user` as
`nonos-mk/capsule.mk` builds capsules. The kernel mirror
(`src/userspace/capsule_tide`), its spawn beside the services of the desktop and
its reserved names are in the tree behind the `nonos-capsule-tide` feature.
What remains is that of the sealing owner, since it signs: the publisher keys,
the certificate, manifest and trailer in the trust set, the capsule entry
in `tools/nix/capsules.json` and `mk/20-build.mk`, the feature in a
profile, and a boot of that image, where the gates are measured again.

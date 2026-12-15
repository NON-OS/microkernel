# records_proofs

Host tests for [capsule_records](../capsule_records/README.md) pure part,
`userland/capsule_records/src/stats.rs`, mounted by `#[path]` so the tests run the file of the capsule: nearest-rank percentiles over a sorted sample, a spread scaled from
counter ticks to microseconds, MiB a second from bytes and ticks, the
random 4 KiB block offsets the storage figure reads at, and the
`[RECORD]` lines `tools/nonos-records` reads.

    cargo test

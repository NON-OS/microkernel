# capsule_driver_virtio_rng

## Role

`capsule_driver_virtio_rng` is the virtio entropy-device capsule. It owns the
device-facing virtqueue and serves raw entropy bytes over IPC. It does not
mix entropy, stretch entropy, run a CSPRNG, or make cryptographic policy
decisions; those belong to entropy and crypto capsules above it.

```text
kernel (the only sender the endpoint admits)
    |
    | IPC request
    v
driver.virtio_rng -- virtqueue DMA --> virtio-rng device
    |
    `-- IPC reply with transient bytes
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contract.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [Wire format, state, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

No entropy mixing, no software fallback RNG, no persistent health telemetry,
no key generation, and no crypto API live in this capsule. Nor do continuous
health tests: the SP 800-90B repetition-count and adaptive-proportion tests
are run on its bytes by the entropy accumulator of the kernel (K9, the plan), which
mixes them in and never credits the capsule alone. The capsule refuses only
an all-zero startup fill.

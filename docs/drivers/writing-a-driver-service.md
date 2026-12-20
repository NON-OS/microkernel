# Writing a driver: the service and the build

Steps 9 to 16 of [Writing a driver](writing-a-driver.md), which covers the
crate, the manifest, the start, registers, DMA memory and interrupts.

## 9. The service

`server::run` receives a request, decodes the 20-byte header and dispatches on the op ([`userland/capsule_driver_virtio_rng/src/server/runner.rs:37-58`](../../userland/capsule_driver_virtio_rng/src/server/runner.rs#L37-L58 "run")):

```rust
pub fn run(driver: &mut Driver) -> ! {
    let mut rx = vec![0u8; RX_BUF_LEN];
    let mut tx = vec![0u8; TX_BUF_LEN];
    loop {
        let n = mk_ipc_recv(0, rx.as_mut_ptr(), RX_BUF_LEN, 0);
        if !nonos_libc::recv_ready(n) {
            continue;
        }
        let req = match decode_request(&rx[..n as usize]) {
            Some(r) => r,
            None => {
                reply_decode_failed(&mut tx, E_INVAL);
                continue;
            }
        };
        match req.op {
            OP_FILL_RANDOM => handlers::fill::handle(driver, &req, &mut tx),
            OP_HEALTHCHECK => handlers::health::handle(&req, &mut tx),
            _ => reply_with_status(&mut tx, &req, E_INVAL),
        }
    }
}
```

The header is magic, version, op, flags, a reserved word, request id and payload length, all little-endian; the virtio-rng `MAGIC` is 0x4E4F5244, `NORD` ([`userland/capsule_driver_virtio_rng/src/protocol/header.rs:30-42`](../../userland/capsule_driver_virtio_rng/src/protocol/header.rs#L30-L42 "MAGIC")). The ops are `OP_FILL_RANDOM` (1) and `OP_HEALTHCHECK` (2) ([`userland/capsule_driver_virtio_rng/src/protocol/ops.rs:22`](../../userland/capsule_driver_virtio_rng/src/protocol/ops.rs#L22 "OP_HEALTHCHECK")). An unknown op gets a reply with status -22 that echoes its request id; a header that does not decode gets one with request id 0. `reply_with_status` sends every reply to `KERNEL_REPLY_ENDPOINT`, the inbox of the kernel client, since only the kernel talks to this driver (`userland/capsule_driver_virtio_rng/src/server/error.rs:27-36`). `recv_ready` sleeps `RECV_PARK_MS` (100 ms) after a receive that failed at once, so a loop whose inbox is gone holds no core ([`userland/libc/src/bringup/run.rs:70-74`](../../userland/libc/src/bringup/run.rs#L70-L74 "RECV_PARK_MS"), [`userland/libc/src/bringup/recv_turn.rs:36-38`](../../userland/libc/src/bringup/recv_turn.rs#L36-L38 "RECV_PARK_MS")).

## 10. Teardown

`release` drops the grants in reverse order: buffer, queue, registers, then the claim ([`userland/capsule_driver_virtio_rng/src/setup/driver.rs:40-42`](../../userland/capsule_driver_virtio_rng/src/setup/driver.rs#L40-L42 "release")). The kernel does the same for a driver that exits or crashes, so a missed release leaks nothing past the process.

## 11. The kernel mirror

The kernel mirror is a module under `src/hardware/`, declared in `src/hardware/mod.rs` as `virtio_rng_capsule` ([`src/hardware/mod.rs:40`](../../src/hardware/mod.rs#L40 "rndis_capsule")). It holds:

- `embed.rs`: the ELF, certificate, manifest and [attestation trailer](../overview/glossary-amnesic-boot.md#attestation-trailer) behind the Cargo feature, as `DRIVER_VIRTIO_RNG_ELF` and its siblings, and empty slices without it ([`src/hardware/virtio_rng_capsule/embed.rs:24-53`](../../src/hardware/virtio_rng_capsule/embed.rs#L24-L53 "DRIVER_VIRTIO_RNG_ELF")).
- `spawn.rs`: `spawn_driver_virtio_rng_capsule` fills a `CapsuleSpecVerified` with the endpoints and `requested_caps` and calls `spawn_verified` ([`src/hardware/virtio_rng_capsule/spawn.rs:63-66`](../../src/hardware/virtio_rng_capsule/spawn.rs#L63-L66 "spawn_verified")). Its `requested_caps` must stay inside the manifest or the spawn is refused, and `check_mirror_caps.py` holds `requested_caps` to the manifest on the host ([`scripts/check_mirror_caps.py:22-35`](../../scripts/check_mirror_caps.py#L22-L35 "requested_caps")).
- `client/`: the kernel side of the protocol. `round_trip` sends one request and waits for its reply under a lock ([`src/hardware/virtio_rng_capsule/client/transport.rs:37-52`](../../src/hardware/virtio_rng_capsule/client/transport.rs#L37-L52 "round_trip")), and `gate_read` refuses the call when the current process does not hold `CAP_DRIVER` ([`src/hardware/virtio_rng_capsule/capability.rs:23-32`](../../src/hardware/virtio_rng_capsule/capability.rs#L23-L32 "CAP_DRIVER")).

In this release nothing in the kernel calls the virtio-rng client; the kernel reads entropy from its own boot-time driver. The mirror still shows the whole shape.

## 12. Who may send to it

A driver serves its device raw, so its endpoint goes into `HELD` with the services allowed to reach it, or with `KERNEL_ONLY` as virtio-rng does ([`src/services/registry/held_table.rs:32-41`](../../src/services/registry/held_table.rs#L32-L41 "KERNEL_ONLY")). A storage driver may instead check each sender with `mk_cap_check`, as NVMe does ([`userland/capsule_driver_nvme/src/server/medium.rs:30-31`](../../userland/capsule_driver_nvme/src/server/medium.rs#L30-L31 "mk_cap_check")). The host test `every_driver_the_kernel_spawns_is_classified` fails on a spawned `driver.` endpoint that is neither in `HELD` nor in its own `GATED_IN_DRIVER` list, which names only `driver.nvme0`, `driver.ahci0` and `driver.virtio_blk0`. A new driver that checks its own senders goes on `GATED_IN_DRIVER` too ([`userland/kernel_proofs/src/ipc_held_tests/classified.rs:27-58`](../../userland/kernel_proofs/src/ipc_held_tests/classified.rs#L27-L58 "GATED_IN_DRIVER")).

## 13. Starting it at boot

`spawn_rng` starts the capsule whenever its feature is on, and an empty `spawn_rng` stands in when the feature is off ([`src/userspace/init/spawn_plan/drivers_virtio_io.rs:23-34`](../../src/userspace/init/spawn_plan/drivers_virtio_io.rs#L23-L34 "spawn_rng")). The `spawn` of the file calls it ([`src/userspace/init/spawn_plan/drivers_virtio_io.rs:17-20`](../../src/userspace/init/spawn_plan/drivers_virtio_io.rs#L17-L20 "spawn")), and `spawn_drivers` reaches that through `drivers_virtio` ([`src/userspace/init/spawn_plan/orchestrator.rs:74-82`](../../src/userspace/init/spawn_plan/orchestrator.rs#L74-L82 "drivers_virtio")), so the spawn function of a new driver goes into one of the files `spawn_drivers` already calls. A driver for hardware a machine may lack asks `present` with a `HardwareFamily` first, as `spawn_blk` does ([`src/userspace/init/spawn_plan/drivers_virtio_io.rs:36-49`](../../src/userspace/init/spawn_plan/drivers_virtio_io.rs#L36-L49 "spawn_blk")). A new device class needs a variant in `HardwareFamily` and a rule in `classify_family` ([`src/hardware/inventory/classify.rs:25-46`](../../src/hardware/inventory/classify.rs#L25-L46 "classify_family")).

## 14. Feature, profile and build

- Add the feature `nonos-capsule-driver-<name> = []` beside the others ([`Cargo.toml:298-366`](../../Cargo.toml#L298-L366 "nonos-capsule-driver-virtio-rng")), and a single-driver profile in the shape of `microkernel-driver-virtio-rng` ([`Cargo.toml:600-605`](../../Cargo.toml#L600-L605 "microkernel-driver-virtio-rng")).
- Add the feature to each image profile that should carry the driver: `microkernel-desktop-offline` for every image with a desktop, or `microkernel-full-gui` for the real-hardware images only ([`Cargo.toml:1171-1222`](../../Cargo.toml#L1171-L1222 "microkernel-desktop-offline"), [`Cargo.toml:1274-1326`](../../Cargo.toml#L1274-L1326 "microkernel-full-gui")).
- A network driver also goes into `networkFeatures`, so the Air-Gapped image leaves it out ([`tools/nix/config.nix:50-60`](../../tools/nix/config.nix#L50-L60 "networkFeatures")), and into `NETWORK_DRIVERS`, so Air-Gapped, Safe Mode and Recovery boots refuse to start it (`src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs:21-28`).
- Include the manifest with the other drivers (`mk/20-build.mk:528-547`).
- Regenerate the capsule catalogue `tools/nix/capsules.json` with `tools/nix/catalogues.py`; the flake `catalogues` check fails while it is stale ([`mk/60-nix.mk:8-17`](../../mk/60-nix.mk#L8-L17 "catalogues")). Then run `python3 tools/nix/inputs.py` and commit `tools/nix/inputs.json`: the new crate, the `#[path]` lines of the proof crate and the `include_bytes!` of the mirror each change it, and the flake `inputs` check fails until it matches the tree ([`tools/nix/checks.nix:286-290`](../../tools/nix/checks.nix#L286-L290 "src"), `inputs`).
- Do not add the driver to `userland/apps.list`. That list is for installed tool apps, one line each with a slug, a binary, a `service_port` and a reply port ([`userland/apps.list:1-3`](../../userland/apps.list#L1-L3 "service_port")).
- Write the README. The static checks fail on a driver README without the sections from `## Role` to `## Verification`, a `text` diagram, the `CAPSULE_REQUIRED_CAPS` it runs with and the broker calls it makes, through the `driver_doc_fail` loop ([`nonos-ci/run-static-checks.sh:221-264`](../../nonos-ci/run-static-checks.sh#L221-L264 "driver_doc_fail")).

## 15. The proof crate

Every driver needs a proof crate. `check_driver_proofs.py` fails on a new driver without one, through `unproved` ([`scripts/check_driver_proofs.py:42-54`](../../scripts/check_driver_proofs.py#L42-L54 "unproved")). The virtio-rng proof crate mounts the shipping `constants`, `queue` and `init` modules by `#[path]`, so its tests run the code that boots ([`userland/virtio_rng_proofs/src/lib.rs:43-48`](../../userland/virtio_rng_proofs/src/lib.rs#L43-L48 "queue")):

```rust
#[path = "../../capsule_driver_virtio_rng/src/constants/mod.rs"]
pub mod constants;

pub mod regs;

#[path = "../../capsule_driver_virtio_rng/src/queue/mod.rs"]
pub mod queue;

#[path = "../../capsule_driver_virtio_rng/src/init.rs"]
pub mod init;

#[cfg(test)]
mod tests;
```

The register accessors run against a `FakeBar` from `nonos_devmodel`, a register window in host memory ([`userland/virtio_rng_proofs/src/tests/model.rs:20-31`](../../userland/virtio_rng_proofs/src/tests/model.rs#L20-L31 "nonos_devmodel")). One test drives the virtio handshake of the driver, `init::bring_up`, not the retry loop of the same name in `nonos_libc`, and checks that the status byte ends with every bit the virtio specification requires and no `STATUS_FAILED` ([`userland/virtio_rng_proofs/src/tests/status_tests.rs:22-38`](../../userland/virtio_rng_proofs/src/tests/status_tests.rs#L22-L38 "STATUS_FAILED")). The port-I/O accessor has no host build, so the crate assembles `Regs` with a shim in its place that refuses to be called ([`userland/virtio_rng_proofs/src/regs/mod.rs:21-39`](../../userland/virtio_rng_proofs/src/regs/mod.rs#L21-L39 "nonos_libc")).

The flake finds every `userland/*_proofs` directory with a `Cargo.lock` on its own as `proofDirs` ([`tools/nix/checks.nix:22-33`](../../tools/nix/checks.nix#L22-L33 "proofDirs")). Each runs `cargo test --release` with overflow checks on, then `clippy` with warnings as errors, except for the few crates the `lintLib` and `lintNone` lists still excuse; a new crate joins neither list ([`tools/nix/checks.nix:85-103`](../../tools/nix/checks.nix#L85-L103 "lintNone"), [`tools/nix/checks.nix:101-110`](../../tools/nix/checks.nix#L101-L110 "lintNone")). At this commit `proofs-virtio_rng_proofs` passes with 12 tests.

## 16. Check it

The proof-crate check runs on any machine with Python and reads only the tree:

```sh
python3 scripts/check_driver_proofs.py
```

On 2026-12-20 its last line is `driver-proofs: 67 of 67 drivers carry a proof crate`.

Building the capsule, running its proofs and running the static checks:

```sh
make nonos-mk-driver-virtio-rng
cd userland/virtio_rng_proofs && cargo test --release
bash nonos-ci/run-static-checks.sh
```

These three commands, as written, were not run for this release. The flake runs the same proof crate and the same static checks in its own build.

The static checks hold virtio-rng, with the other smoke capsules and drivers on one list, to an import rule: no `use` of an item named `read`, `write`, `mmap` or `_exit`, while a path such as `read::x` is allowed ([`nonos-ci/run-static-checks.sh:4816-4835`](../../nonos-ci/run-static-checks.sh#L4816-L4835 "forbidden_import_hits")). On 2026-12-20 no crate on that list breaks it.

Signing needs the private seed of the publisher. The committed trust directory, `NONOS_BAKED_TRUST_DIR`, holds publisher public keys, capsule certificates and manifests and the trust-anchor policy; the seeds stay in a directory git ignores ([`nonos-mk/capsule.mk:64-72`](../../nonos-mk/capsule.mk#L64-L72 "NONOS_BAKED_TRUST_DIR")), so `nonos-mk-<slug>-sign` runs only where the seed is. [Signing and publisher keys](../userland/signing-and-publisher-keys.md) covers publisher keys.

## See also

- [Drivers](README.md)
- [Broker API](broker-api.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [Tests and proofs](../contributing/tests-and-proofs.md)
- [Make targets](../build/make-targets.md)
- [The hardware broker](../kernel/hardware-broker.md)

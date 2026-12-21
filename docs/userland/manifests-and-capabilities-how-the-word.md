# Manifests and capabilities: How the word is fixed

Part of [Manifests and capabilities](manifests-and-capabilities.md).

## How the word is fixed

The word a capsule runs with is decided in three places, and none of them is the
capsule.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
  A[Capsule.mk] --> B[certificate ceiling]
  A --> C[manifest]
  C --> D[STARK enrollment]
  B --> E[spawn gate]
  C --> E
  D --> E
  F[spawn grant] --> E
  E --> G[install_caps]
  G --> H[boot profile]
  H --> I[capability word]
```

At signing. The ceiling of the certificate is the required and optional sets together
unless `Capsule.mk` sets one (`nonos-mk/capsule.mk:70-74`,
`CAPSULE_CAPS_CEILING`). Before any certificate or manifest is signed,
`scripts/check_device_secret_cap.py` refuses DeviceSecret in every capsule but
`prove` ([`scripts/check_device_secret_cap.py:35-44`](../../scripts/check_device_secret_cap.py#L35-L44 "prove"), `DEVICE_SECRET_BIT`). The
kernel ties the bit to no name: it honours it in any capsule the vendor root
proved, and in none proved under a root enrolled on the machine
([`src/syscall/microkernel/device_proof/gate.rs:28-36`](../../src/syscall/microkernel/device_proof/gate.rs#L28-L36 "device_secret_caller"), `device_secret_caller`).
Among the capsules the vendor root proves, this build check is what keeps it to
one ([`scripts/check_device_secret_cap.py:17-23`](../../scripts/check_device_secret_cap.py#L17-L23 "DeviceSecret"), `DeviceSecret`). Run with no
arguments it reads every `Capsule.mk`, the ten the build leaves out included:

```sh
python3 scripts/check_device_secret_cap.py
```

On 2026-12-20 it prints `device-secret-cap: 191 capsules, 0 problems`.

At enrollment. The STARK
[enrollment](../overview/glossary-dma-pool.md#enrollment) takes each capsule as
its required capabilities, its ELF and the path of its [attestation
trailer](../overview/glossary-amnesic-boot.md#attestation-trailer)
(`mk/20-build.mk:604-605`, `NONOS_STARK_ENROLL`). At spawn the gate checks the
trailer against the ELF and the manifest required set
([`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:68-77`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L68-L77 "image_ceiling"),
`required_caps`), so a capsule whose required set changes needs a new
enrollment. The [STARK attestation](../security/stark-attestation.md) page
covers the proof.

At spawn. The spawn site offers a grant: a kernel mirror `requested_caps`, or
for a capsule loaded from the file store, the request of the caller masked to the
manifest
(`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/spawn.rs:66`,
`requested_caps`). A grant with a bit outside the manifest refuses the spawn.
Otherwise the capsule gets every required bit and the optional bits the grant
names, nothing else (`src/security/capsule_manifest/verify/caps_bits.rs:33-47`,
`install_caps`).

After that, the [boot
profile](../overview/glossary-amnesic-boot.md#boot-profile) can only take away.
On a boot without network, Network is removed from every capsule
(`src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:48-55`,
`caps`), and the result is what `install_spawn` stores
([`src/process/caps/calls.rs:100-104`](../../src/process/caps/calls.rs#L100-L104 "install_spawn"),
`install_spawn`). The boot modes themselves are described in [Boot
modes](../install/boot-modes.md).

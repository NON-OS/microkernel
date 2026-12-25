# Signing and publisher keys

Every [capsule](../overview/glossary-boot-root-record.md#capsule) is signed with two hybrid key pairs and enrolled once with the rest of the set, and the kernel refuses any capsule whose certificate, [manifest](../overview/glossary-linux-personality.md#manifest), signatures or proof do not check out.

## The keys

Two kinds of key sign a capsule, and both come as a hybrid pair: one Ed25519 key and one ML-DSA-65 key.

- The [trust anchor](../overview/glossary-stark-proof.md#trust-anchor) signs every [NONOS ID certificate](../overview/glossary-linux-personality.md#nonos-id-certificate). Its public halves are `nonos_trust_anchor_ed25519.pub` and `nonos_trust_anchor_mldsa65.pub` under `nonos-data/trust/keys/` ([`tools/nonos_seal/keys.py:32`](../../tools/nonos_seal/keys.py#L32 "TA_PUBS"), `TA_PUBS`). The trust anchor policy built from them is baked into the kernel ([`mk/20-build.mk:364-367`](../../mk/20-build.mk#L364-L367 "BAKED_TRUST_ANCHOR_POLICY"), `BAKED_TRUST_ANCHOR_POLICY`).
- A [publisher](../overview/glossary-peer-list.md#publisher) key pair signs a capsule manifest. Each capsule has its own pair, named after its binary: `<bin>_publisher_ed25519.pub` and `<bin>_publisher_mldsa65.pub` in the same directory ([`nonos-mk/capsule.mk:89`](../../nonos-mk/capsule.mk#L89 "CAPSULE_KEY_PUB_PREFIX"), `CAPSULE_KEY_PUB_PREFIX`). The 19 Linux userland programs share one publisher, `linux_userland_publisher` ([`userland/linux_userland/Userland.mk:119-120`](../../userland/linux_userland/Userland.mk#L119-L120 "linux_userland_publisher"), `CAPSULE_KEY_PUB_PREFIX`).

The `.pub` files, certificates, manifests, trailers and the policy are committed under `nonos-data/trust/`. The private halves are seeds kept in `.keys/`, a directory `.gitignore` keeps out of git ([`nonos-mk/src/commands/mod.rs:21-28`](../../nonos-mk/src/commands/mod.rs#L21-L28 "keygen"), `NONOS_BAKED_TRUST_DIR`). Key files are self-tagged binary blobs, `NONOSSK1` for a seed and `NONOSPK1` for a public key ([`nonos-sign/src/cli/usage.rs:36-37`](../../nonos-sign/src/cli/usage.rs#L36-L37 "NONOSPK1"), `keygen`). The kernel embeds the trust set through `baked_trust!`, which reads `nonos-data/trust` unless the build names another directory in `NONOS_BAKED_TRUST_DIR`, the same variable the signing rules write to: a test build signs a set with keys made outside the tree and embeds that set, and never writes the one of the tree (`build_baked_trust.rs`, `src/security/nonos_trust_anchor/baked_trust.rs`). A kernel built with `nonos-release`, the feature every image the seal may seal for release carries, refuses to build while `NONOS_BAKED_TRUST_DIR` or the test policy key `NONOS_DEVICE_POLICY_PUBKEY` is set (`refusal`, `build_baked_trust.rs`).

To see which publisher pairs a build needs, list the key prefix of every capsule the make files include:

```sh
python3 tools/nonos-capsule-key-prefixes
```

On 2026-12-20 it prints 186 names on one line, from `proof_io` and `spawn_proof` to `cpython`. The script reads only the `include` lines of the make files, so the shared Linux userland publisher is not among them. The release signer makes one publisher pair per name, then one for the Linux userland publisher (`linux_userland_publisher`). It also makes the enrollment key, `.keys/enroll_key.bin`: 32 secret bytes with no public half, which key the pad seed of the build-time enrollment and proof blinding and are used for nothing else ([Deterministic signing and enrollment](../security/signing-determinism.md)). The seal hands it to `nonos-stark-enroll` as `NONOS_ENROLL_KEY` and refuses a release without it; a scratch or development tree makes its own once and keeps it (`nonos-ci/scratch-trust-bootstrap.sh`).

## capsule-sign

The host tool is the binary `capsule-sign`, built in `nonos-sign` around the `nonos_capsule_sign` library ([`nonos-sign/Cargo.toml:17-23`](../../nonos-sign/Cargo.toml#L17-L23 "nonos_capsule_sign")). Its subcommands are `keygen`, `derive-id`, `mk-trust-policy`, `sign-id-cert`, `sign-manifest`, `sign-release`, `verify-release`, `verify-policy`, `verify-cert` and `verify-manifest` ([`nonos-sign/src/cli/dispatch.rs:30-46`](../../nonos-sign/src/cli/dispatch.rs#L30-L46 "keygen"), `dispatch`). The `nonos-sign` host tests the flake check runs, 40 of them, passed on 2026-12-21.

## How a capsule is signed

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
  participant M as make
  participant S as capsule-sign
  participant E as nonos-stark-enroll
  M->>S: derive-id
  M->>S: sign-id-cert
  M->>S: sign-manifest
  M->>S: verify-manifest
  M->>E: capsules
```

The template in `nonos-mk/capsule.mk` drives `capsule-sign` for each capsule, and the [seal](../overview/glossary-rollback-index.md#seal), `tools/nonos_seal/capsules.py`, runs the same steps with the same arguments read from `tools/nix/capsules.json` ([`tools/nonos_seal/capsules.py:112-131`](../../tools/nonos_seal/capsules.py#L112-L131 "sign"), `sign`).

1. The publisher NONOS ID is a BLAKE3 hash over the domain string `nonos.id.v1` and the length-prefixed handle, domain and recovery string, so it survives a certificate renewal ([`nonos-sign/src/wire/derive/nonos_id.rs:22-39`](../../nonos-sign/src/wire/derive/nonos_id.rs#L22-L39 "derive_nonos_id"), `derive_nonos_id`). The template recomputes it on every signing with `derive-id` (`nonos-mk/capsule.mk:213-218`, `nonos_id`).
2. Before signing, `scripts/check_device_secret_cap.py` refuses DeviceSecret in any capsule but `prove` ([`nonos-mk/capsule.mk:307-308`](../../nonos-mk/capsule.mk#L307-L308 "check_device_secret_cap"), `check_device_secret_cap`).
3. `sign-id-cert` writes the certificate: serial, NONOS ID, namespace glob, [capability ceiling](../overview/glossary-boot-root-record.md#capability-ceiling), trust anchor epoch, validity window and both publisher public keys, signed with both trust anchor seeds ([`nonos-mk/capsule.mk:262-276`](../../nonos-mk/capsule.mk#L262-L276 "CAPSULE_SIGN_BIN"), `CAPSULE_SIGN_BIN`). The seal issues every certificate under epoch 1, valid from 2026-01-01 to 2030-01-01 in Unix milliseconds ([`tools/nonos_seal/capsules.py:33-35`](../../tools/nonos_seal/capsules.py#L33-L35 "VALID_FROM_MS"), `VALID_FROM_MS`).
4. `sign-manifest` hashes the ELF and signs the manifest with both publisher seeds, then `verify-manifest` checks the result against the trust anchor policy ([`nonos-mk/capsule.mk:282-300`](../../nonos-mk/capsule.mk#L282-L300 "CAPSULE_SIGN_BIN"), `CAPSULE_SIGN_BIN`).
5. `nonos-stark-enroll capsules` takes every capsule as `CAPS:elf:trailer` and writes the [policy root](../overview/glossary-peer-list.md#policy-root) and one [attestation trailer](../overview/glossary-amnesic-boot.md#attestation-trailer) per capsule in one run (`mk/20-build.mk:600-605`, `NONOS_STARK_ENROLL`).

The seal does not repeat a long [enrollment](../overview/glossary-dma-pool.md#enrollment) it can reuse. When the root and trailers in the tree still pass the [spawn gate](../overview/glossary-rollback-index.md#spawn-gate) check for every capsule built, it keeps them; otherwise it enrolls the whole set again ([`tools/nonos_seal/capsules.py:161-191`](../../tools/nonos_seal/capsules.py#L161-L191 "enrolled"), `enrolled`).

A build with `NONOS_TRUST_REUSE=1` signs nothing at all. It requires the committed certificate and manifest, verifies them under the baked policy and checks that the freshly built ELF measures to the enrolled payload hash; a capsule that drifts fails by name ([`nonos-mk/capsule.mk:274-302`](../../nonos-mk/capsule.mk#L274-L302 "NONOS_TRUST_REUSE"), `NONOS_TRUST_REUSE`).

## Make targets and tools

The template gives every included capsule four targets (`nonos-mk/capsule.mk:177`, `NONOS_CAPSULE_RULES` defines them):

| Target | What it does |
|---|---|
| `nonos-mk-<slug>` | builds the ELF |
| `nonos-mk-<slug>-sign` | writes the certificate and the manifest, and brings the enrollment of the whole set, which writes the trailer, up to date |
| `nonos-mk-<slug>-verify` | runs `verify-manifest` on the committed artifacts |
| `nonos-mk-check-<slug>-keys` | fails when a seed or `.pub` file is missing |

Two more cover the whole set: `nonos-mk-stark-enroll-capsules` runs the enrollment and `nonos-mk-all-capsules-attested` builds, signs and attests every capsule in the set ([`mk/20-build.mk:913-931`](../../mk/20-build.mk#L913-L931 "ZK_CAPSULE_ROOT"), `ZK_CAPSULE_ROOT`). For example:

```sh
make nonos-mk-hello-sign
```

Not tested in this release.

It needs the two publisher seeds for `hello` and the two trust anchor seeds in `.keys/`, and it stops on the first missing one, naming the file and the `keygen` command that makes it ([`nonos-mk/src/commands/mod.rs:21-28`](../../nonos-mk/src/commands/mod.rs#L21-L28 "keygen")).

Two front ends run the whole sequence:

- `nix run .#seal` builds, signs, enrolls and packs an image (`tools/nonos-seal:18-19`, `nonos_seal`). Before it stages anything for git, it refuses a file that looks like a private key ([`tools/nonos_seal/keys.py:97-119`](../../tools/nonos_seal/keys.py#L97-L119 "guard"), `guard`). [The seal](../build/seal.md) describes it.
- `python3 tools/nonos-enroll --from <dir>` enrolls a set built by a reproducible builder: it checks the artifact is for this commit, verifies every binary against the manifest of the builder, places them, then signs and enrolls through `nonos-mk-all-capsules-attested` ([`tools/nonos_enroll/__main__.py:56-65`](../../tools/nonos_enroll/__main__.py#L56-L65 "run_make"), `run_make`).

```sh
nix run .#seal
python3 tools/nonos-enroll --from <dir>
```

Not tested in this release.

## Publishers outside the project

A capsule whose namespace is `systems.nonos` or below it is an enrolled system capsule; any other namespace belongs to a publisher ([`src/kernel_core/process_spawn/capsule_spawn/runner/tier.rs:22-28`](../../src/kernel_core/process_spawn/capsule_spawn/runner/tier.rs#L22-L28 "classify"), `classify`). A publisher capsule passes the same certificate and manifest checks, and it still runs only with a trailer that verifies, under the vendor root or a root the person enrolled on this machine ([`src/kernel_core/process_spawn/capsule_spawn/runner/publisher_gate.rs:37-42`](../../src/kernel_core/process_spawn/capsule_spawn/runner/publisher_gate.rs#L37-L42 "publisher"), `attest_gate`). An enrolled root lasts until the next reboot ([`src/security/dev_roots/authority.rs:31-34`](../../src/security/dev_roots/authority.rs#L31-L34 "Developer"), `Developer`). The build root of this machine is the exception in practice: setup keeps a consent token at `/nonos/consent/local.token`, and the setup wizard enrolls the root again from it on each later boot (`mk_local_restore` in `userland/capsule_setup_wizard/src/consent/restore.rs:49`). The kernel records which root proved each running capsule, `vendor` or `developer`, and prints it on the `[ZK-ATTEST] ok` line ([`src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs:42-53`](../../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L42-L53 "authority"), `authority`). A third value, `publisher`, is kept for a capsule that runs on a signature alone, and the gate admits no such capsule in this release ([`src/security/capsule_manifest/verify/mod.rs:29-32`](../../src/security/capsule_manifest/verify/mod.rs#L29-L32 "publisher"), `Publisher`).

Four capsules in this tree use a `com.example` namespace and so take the publisher path: `gui_demo`, `game_2048`, `mdview` and `qrgen` (for example [`userland/capsule_qrgen/Capsule.mk:7`](../../userland/capsule_qrgen/Capsule.mk#L7 "qrgen"), `CAPSULE_NAMESPACE`). They are signed, enrolled and proved like the rest; only the tier the gate files them under differs.

### The market

The market service `market.index` holds the signed catalogue and answers what is listed and whether a release passes the install gates; it installs nothing itself. A catalogue is accepted only when it decodes, its serial is newer than the one held, its operator key is trusted and the signature of the operator verifies ([`userland/capsule_market/src/ingest/load/load_verified.rs:25-47`](../../userland/capsule_market/src/ingest/load/load_verified.rs#L25-L47 "load_verified"), `load_verified`). One operator key is trusted ([`userland/capsule_market/src/bootstrap_trust/keys.rs:23`](../../userland/capsule_market/src/bootstrap_trust/keys.rs#L23 "TRUSTED_OPERATORS"), `TRUSTED_OPERATORS`). Each release publisher signature is checked on its own, so a bad one blocks that release and not the catalogue ([`userland/capsule_market/src/ingest/load/verify_publisher_signatures.rs:25`](../../userland/capsule_market/src/ingest/load/verify_publisher_signatures.rs#L25 "verify_publisher_signatures"), `verify_publisher_signatures`).

The catalogue format lives in `marketplace_abi`. A publisher signs a release under the domain `NONOS.marketplace.release.v2` ([`userland/marketplace_abi/src/codec/release_signing.rs:28`](../../userland/marketplace_abi/src/codec/release_signing.rs#L28 "RELEASE_SIGNING_DOMAIN"), `RELEASE_SIGNING_DOMAIN`). A catalogue holds at most 1024 entries of at most 64 releases each, and a blob over 2 MiB is refused before it is parsed ([`userland/marketplace_abi/src/limits.rs:56`](../../userland/marketplace_abi/src/limits.rs#L56 "MAX_INDEX_BLOB"), `MAX_INDEX_BLOB`). The `market_proofs` host tests, 418 of them, passed on 2026-12-21.

Installing goes through the kernel. `MkAppInstall` needs AppInstall ([`abi/syscalls.toml:1189-1193`](../../abi/syscalls.toml#L1189-L1193 "desc.MAIN"), `MAIN`). A capsule the installer reads from the [file store](../overview/glossary-dma-pool.md#file-store) is started with `MkCapsuleLoad`, which runs the same spawn path as a capsule in the kernel image, and takes its service name and endpoints from the signed manifest, never from the caller ([`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/spawn.rs:32-39`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/spawn.rs#L32-L39 "load_capsule_from_vfs"), `load_capsule_from_vfs`). The call itself needs only CoreExec, IPC and Memory, which every app holds ([`abi/syscalls.toml:533-536`](../../abi/syscalls.toml#L533-L536 "nr"), `MCLD`): what the loaded capsule may do is fixed by its own manifest and proof, not by its caller. How a person uses this is in [Marketplace](../using/marketplace.md).

## What the kernel refuses

The certificate is checked first. It is refused when its trust anchor epoch is older than the epoch of the policy, its serial or NONOS ID is revoked, or the clock is outside its validity window ([`src/security/nonos_id_cert/verify/checks.rs:32-49`](../../src/security/nonos_id_cert/verify/checks.rs#L32-L49 "EpochStale"), `EpochStale`), and when either trust anchor signature fails. The window is checked only for a capsule loaded from the file store, and only once the wall clock has been set from the RTC or firmware ([`src/kernel_core/process_spawn/capsule_spawn/from_vfs/validity_clock.rs:27-29`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/validity_clock.rs#L27-L29 "validity_now_ms"), `validity_now_ms`). A capsule in the kernel image is spawned with no clock at all, so its window is never checked; the signatures always are ([`src/userspace/capsule_hello/spawn.rs:58`](../../src/userspace/capsule_hello/spawn.rs#L58 "spawn_verified"), `spawn_verified`).

The manifest checks follow; [Manifests and capabilities](manifests-and-capabilities.md) lists them in order. Then the trailer: an empty trailer or one that does not verify refuses the capsule and puts a `[ZK-ATTEST]` line on the serial log ([`src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs:26-37`](../../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L26-L37 "attest_gate"), `attest_gate`).

For a capsule loaded from the file store, `MkCapsuleLoad` answers with an errno:

| Answer | When |
|---|---|
| `-EINVAL` | an artifact is empty or over 16 MiB, the manifest does not decode, or it declares no service or no reply [endpoint](../overview/glossary-dma-pool.md#endpoint) |
| `-EEXIST` | a live instance already holds the service or reply endpoint |
| `-EACCES` | the certificate, the manifest, a signature, the trailer or the [boot profile](../overview/glossary-amnesic-boot.md#boot-profile) refused it, or the spawn failed after the checks, for example loading the ELF |
| `-EFAULT` | a pointer in the request is not readable user memory |
| `-ENOMEM` | the kernel heap cannot hold an artifact |

The size limit is `MAX_ARTIFACT` ([`src/syscall/microkernel/capsule_load/errno.rs:33`](../../src/syscall/microkernel/capsule_load/errno.rs#L33 "load_errno")), the missing endpoint case is `endpoint` ([`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/endpoint.rs:23-29`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/endpoint.rs#L23-L29 "endpoint")), and the mapping from loader errors is `load_errno` ([`src/syscall/microkernel/capsule_load/errno.rs:32-37`](../../src/syscall/microkernel/capsule_load/errno.rs#L32-L37 "load_errno")).

## See also

- [Shipping an app](shipping-an-app.md)
- [Boot chain and signatures](../security/boot-chain-and-signatures.md)
- [STARK attestation](../security/stark-attestation.md)
- [Device secrets and keys](../security/device-secrets-and-keys.md)
- [Make targets](../build/make-targets.md)
- [Manifests and capabilities](manifests-and-capabilities.md)

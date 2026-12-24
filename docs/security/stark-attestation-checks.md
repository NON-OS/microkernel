# STARK attestation: who checks the trailers

This page covers every place a trailer is checked, the anonymous device proof, and where the STARK code comes from.

## Who checks them

### At every capsule spawn

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
    participant P as preflight
    participant G as attest_gate
    participant V as verify_measured
    participant A as verify_against
    participant N as nox_verify
    participant E as enrolled_roots
    P->>G: spec, required_caps
    G->>V: trailer, ELF, required_caps
    V->>A: the vendor root
    A->>N: proof and public words
    N-->>A: accepted or a refusal code
    A-->>V: measurement or AttestError
    V->>E: only after a vendor refusal
    V-->>G: Proved or the vendor error
    G-->>P: Proved or AttestationRejected
```

`preflight` sorts the manifest namespace: `systems.nonos` and names under it are `Tier::Enrolled`, everything else `Tier::Publisher` ([`src/kernel_core/process_spawn/capsule_spawn/runner/tier.rs:19-28`](../../src/kernel_core/process_spawn/capsule_spawn/runner/tier.rs#L19-L28 "Publisher")). Both tiers end in the same `attest_gate`, with the manifest `required_caps` as the capability word of the context ([`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:78-87`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L78-L87 "required_caps"), [`src/services/registry/policy.rs:88-93`](../../src/services/registry/policy.rs#L88-L93 "required_caps")).

`attest_gate` refuses an empty trailer outright, and any refusal reaches `preflight` as `AttestationRejected`. It prints `[ZK-ATTEST] ok`, `none` or `FAIL` on the serial line with the capsule name and then the authority or the reason, and for a refused proof the `nox_verify` code ([`src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs:36-62`](../../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L36-L62 "AttestationRejected")). The reasons are the strings of `AttestError`: missing, malformed, root unavailable, rejected, or `ProofRefused` with a code from 1 to 7 ([`src/security/capsule_attest/error.rs:28-41`](../../src/security/capsule_attest/error.rs#L28-L41 "ProofRefused")).

`MeasuredImage::of` hashes the ELF once with BLAKE3, in serve units so that a long hash still answers [TLB shootdowns](../overview/glossary-stark-proof.md#tlb-shootdown) (`measure`, [`src/security/capsule_attest/image/measured.rs:72-78`](../../src/security/capsule_attest/image/measured.rs#L72-L78 "measure")), and `verify_measured` reads that digest. It tries the vendor root first and always; only when that refuses does it try `enrolled_roots`, the roots a person enrolled on this machine, and when none admits the capsule it returns the refusal of the vendor root ([`src/security/capsule_attest/verify.rs:20-75`](../../src/security/capsule_attest/verify.rs#L20-L75 "enrolled_roots")). Against the vendor root only a v5 trailer counts. Under an enrolled root, `enrolled` checks a trailer that starts with the local-build magic as a keyed tag of a build made on this machine, not as a STARK ([`src/security/capsule_attest/against_root.rs:38-49`](../../src/security/capsule_attest/against_root.rs#L38-L49 "enrolled")).

`verify_against` builds `capsule_context` from the measurement, the capability word and `POLICY_EPOCH`, and folds a v5 trailer with `verify_v5` under the root; any other trailer is refused as malformed. A development image (`nonos-dev-attest`, which `nonos-release` refuses) also takes a v4 trailer, path and STARK, from a tree enrolled before v5 ([`src/security/capsule_attest/path.rs:73-109`](../../src/security/capsule_attest/path.rs#L73-L109 "verify_v5")). A success is a `Proved`: the measurement and the `Authority` that vouched, kept as one value ([`src/security/capsule_attest/proved.rs:17-26`](../../src/security/capsule_attest/proved.rs#L17-L26 "Authority")). The spawn writes both into the attestation registry with `record_attested` once the process exists and before it can run (`record` in [`src/kernel_core/process_spawn/capsule_spawn/runner/preflighted.rs:58-61`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflighted.rs#L58-L61 "record"), called by `install` at [`src/security/attest_registry/record.rs:31`](../../src/security/attest_registry/record.rs#L31 "record_attested")).

### Before the kernel runs

The loader check of the kernel trailer is in its verification module, which these pages do not describe. `attest_kernel` turns its result into a boot or a stop, in every mode ([`nonos-bootloader/src/boot/attestation/kernel_gate.rs:34-52`](../../nonos-bootloader/src/boot/attestation/kernel_gate.rs#L34-L52 "attest_kernel")). The `AttestPolicy` of the handoff carries the kernel root only when that gate ran and passed, and zero otherwise ([`nonos-bootloader/src/handoff/types/security.rs:53-69`](../../nonos-bootloader/src/handoff/types/security.rs#L53-L69 "AttestPolicy")). The kernel keeps a copy of the same check, `verify_kernel_self_attestation`: a v4 kernel trailer, `boot_context` over BLAKE3 of the image at `BOOT_EPOCH`, the path and then the proof, and nothing calls it ([`src/security/kernel_attest.rs:33-53`](../../src/security/kernel_attest.rs#L33-L53 "BOOT_EPOCH")).

### The loader, checked by the kernel

`membership` checks the loader slot the way the [spawn gate](../overview/glossary-rollback-index.md#spawn-gate) checks a capsule: `boot_context` over the Authenticode digest at `BOOT_EPOCH`, the path under the signed root, then the STARK with the bootloader kind ([`nonos-boot-measure/src/gate/membership.rs:26-59`](../../nonos-boot-measure/src/gate/membership.rs#L26-L59 "BOOT_EPOCH")). A refused proof is logged as 400 plus the `nox_verify` code (`BootError`, [`nonos-boot-measure/src/gate/error.rs:42-55`](../../nonos-boot-measure/src/gate/error.rs#L42-L55 "BootError")). Where the measurement and the root come from is on [Measured boot and the TPM](measured-boot-and-tpm.md).

### From userspace

`MkAttestPolicy` returns the root, epoch and depth of the kernel tree when the handoff marks them as checked, and those of the capsule tree (`sys_attest_policy`, [`src/syscall/microkernel/attest_policy.rs:27-46`](../../src/syscall/microkernel/attest_policy.rs#L27-L46 "sys_attest_policy")). Any caller with a valid token may ask (`MkAttestPolicy`, [`src/syscall/contract/cap_table/mk.rs:38-42`](../../src/syscall/contract/cap_table/mk.rs#L38-L42 "MkAttestPolicy")).

## The anonymous device proof

`nonos-device-attest` proves, to a verifier that learns nothing else, that an approved bootloader started the machine (a `Bootloader` slot in the loader tree), that an approved kernel runs on it (a `Kernel` slot in the kernel tree), that it is an enrolled device (a commitment to its secret is a leaf of a device registry), and that a tag is its tag for the verifier scope; which loader, which kernel and which device stay hidden from it, and one device has one tag per scope ([`nonos-device-attest/src/lib.rs:22-37`](../../nonos-device-attest/src/lib.rs#L22-L37 "Kernel")). The public side is `Statement`: the three roots, the registry depth, the verifier scope and context, and the tag, all absorbed before the first commitment, so a proof is bound to the verifier nonce ([`nonos-device-attest/src/statement.rs:24-55`](../../nonos-device-attest/src/statement.rs#L24-L55 "Statement")). It is proven at `N_QUERIES` 19 with a 28-bit grind and 5 extra blowup bits over a trace of `2^14` rows, and the registry ships at depth 20 ([`nonos-device-attest/src/params.rs:52-75`](../../nonos-device-attest/src/params.rs#L52-L75 "N_QUERIES")).

The proof shows that an approved chain exists and that the prover holds an enrolled secret. That this machine booted that chain is the [TPM](../overview/glossary-stark-proof.md#tpm) part: the TPM derives the [device secret](../overview/glossary-claim-epoch.md#device-secret) only under the release `PolicyAuthorize` over [PCR](../overview/glossary-linux-personality.md#pcr) 9 and this machine PCRs 0, 4 and 7 ([`nonos-device-attest/src/lib.rs:32-35`](../../nonos-device-attest/src/lib.rs#L32-L35 "PolicyAuthorize")). The derivation is on [Measured boot and the TPM](measured-boot-and-tpm.md).

The capsule that proves on the booted system is `nonos.prove`, namespace `systems.nonos.app.prove`. Its `CAPSULE_REQUIRED_CAPS` has no network bit, so the person brings the request in and the proof stays on the [data volume](../overview/glossary-claim-epoch.md#data-volume) ([`userland/capsule_prove/Capsule.mk:35-48`](../../userland/capsule_prove/Capsule.mk#L35-L48 "CAPSULE_REQUIRED_CAPS")). It is the one capsule allowed to hold `DeviceSecret`: `DEVICE_SECRET_BIT` 35 is refused in the caps of any other capsule at signing time ([`scripts/check_device_secret_cap.py:34-51`](../../scripts/check_device_secret_cap.py#L34-L51 "DEVICE_SECRET_BIT")), and the kernel answers the call only for a caller the vendor root proved (`device_secret_caller`, [`src/syscall/microkernel/device_proof/gate.rs:28-36`](../../src/syscall/microkernel/device_proof/gate.rs#L28-L36 "device_secret_caller")). Its [proof crate](../overview/glossary-peer-list.md#proof-crate), `proofs-prove_proofs`, passed 30 tests in this release flake checks; the tests of `nonos-device-attest` itself are not among those checks.

## Where the STARK code comes from

The kernel depends on `nox_verify` from the [STARKs repository](https://github.com/NON-OS/STARKs) (`nox_verify`, [`Cargo.toml:1625-1627`](../../Cargo.toml#L1625-L1627 "nox_verify")). Every manifest names its `main` branch, and the one pin is the flake `starks` input (`flake.nix:24-32`), locked at `a41bb8bb0dacfea614acc6fb500d0b96abd78d2b` in `flake.lock`. `tools/nonos-starks-sync --check` fails when a lock or a manifest names another commit, and the flake check `starks-pin` runs it against `starks.rev` ([`tools/nix/checks.nix:554`](../../tools/nix/checks.nix#L554 "starks")).

Two crates in this tree are older or separate. `stark-attest` is the v3-era engine, crate `nonos-stark` in `stark-attest/crates/stark-core`; its README says the gates have moved to v4 trailers and `nox_verify`, and that it checks v3 trailers only ([`stark-attest/README.md:18-26`](../../stark-attest/README.md#L18-L26 "nox_verify")). `nonos-device-attest` takes `stark_proofs` and `nonos-stark` from STARKs, at the same pinned commit ([`nonos-device-attest/Cargo.toml:13-20`](../../nonos-device-attest/Cargo.toml#L13-L20 "stark_proofs")).

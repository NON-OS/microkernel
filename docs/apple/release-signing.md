# Signing a release first stage for the Mac

This page is for the person who builds and signs a release of the first
stage (`boot.bin`) and the installer that places it on an Apple silicon
Mac. It lists what is built where, which keys each step reads, and the
order. The development path, with scratch keys, is
[install-a1-dev.md](install-a1-dev.md).

## Where each step runs

The build host holds only public material: the release Ed25519 public key
and the release ML-DSA-65 public key (the installer and stage builds read
public keys alone: [`build.rs:44`](../../tools/nonos-install-mac/build.rs#L44 "NONOS_MLDSA65_PUBKEY")). The private release keys stay on the
Mac where the release signer signs, and only signatures leave it.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
    participant B as Build host (public keys)
    participant O as the Mac of Release signer (release keys)
    B->>B: build and enrol the aarch64 kernel
    B->>O: enrolled kernel ELF, attestation root, trailer
    O->>O: sign-kernel --rollback-index N
    O->>B: kernel_signed.bin
    B->>B: embed the trailer, build and enrol the stage
    B->>O: stage attestation root
    O->>O: sign the boot-root record (device policy key)
    O->>B: boot_root.approval
    B->>B: build boot.bin with the kernel, trailer and record
    B->>O: boot.bin
    O->>O: sign-kernel --boot-object
    O->>O: build the release installer
    O->>O: nonos-install-mac stage (no --dev-trust)
```

## Parts

- [Steps 1 to 3: the kernel, its signature, and boot.bin](release-signing-build.md)
- [The stage evidence, and steps 4 to 6: signing, the installer, placing](release-signing-evidence.md)

## Why the keys are split this way

Every artifact that crosses from the build host to the Mac is public or
is about to be signed. The release seeds are read only by `sign-kernel` on
the Mac ([`args.rs:31`](../../nonos-bootloader/tools/sign-kernel/src/args.rs#L31 "key")), so a build host that is compromised can produce a bad `boot.bin`
but cannot sign it; the release signer check of the SHA-256 before step 4 is
where a bad object is caught.

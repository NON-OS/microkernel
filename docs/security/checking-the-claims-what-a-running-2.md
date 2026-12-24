# Checking the security claims yourself: What a running machine shows about itself, continued

Part of [Checking the security claims yourself](checking-the-claims.md).

## What a running machine shows about itself, continued

In the Terminal, `log [word ...]` prints the serial console lines the kernel
keeps in memory: the newest 200, or every line that names one of the words,
ignoring case (`NEWEST`,
[`userland/capsule_terminal/src/command/builtin/log_lines.rs:27-53`](../../userland/capsule_terminal/src/command/builtin/log_lines.rs#L27-L53 "NEWEST")). The kernel keeps
the first 64 KiB of the boot and the last 64 KiB (`HEAD` and `CAPACITY`,
[`src/sys/serial/tail.rs:27-32`](../../src/sys/serial/tail.rs#L27-L32 "CAPACITY")), and only in an image built with
`capsule-serial-debug`, which the hardened and airgapped [build
profiles](../overview/glossary-boot-root-record.md#build-profile) drop
(`debugFeatures`, [`tools/nix/config.nix:76`](../../tools/nix/config.nix#L76 "debugFeatures"), [`tools/nix/config.nix:76`](../../tools/nix/config.nix#L76 "debugFeatures")). The
call needs `AttestRead` (`can_attest_read`,
[`src/syscall/caps/checks/system.rs:56`](../../src/syscall/caps/checks/system.rs#L56 "can_attest_read")), which the Terminal holds
(`CAPSULE_REQUIRED_CAPS`, [`userland/capsule_terminal/Capsule.mk:24-29`](../../userland/capsule_terminal/Capsule.mk#L24-L29 "CAPSULE_REQUIRED_CAPS")). The
spawn gate writes one line for each capsule whose trailer it checks:
`[ZK-ATTEST] ok <name> <authority>`, `[ZK-ATTEST] FAIL <name>: <reason>` or
`[ZK-ATTEST] none <name>` (`print`,
[`src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs:31-62`](../../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L31-L62 "verify_measured")).

```sh
log zk-attest
```

Not tested in this release.

`receipt` prints what the kernel recorded about every running capsule, read with
`mk_attest_entries`
([`userland/capsule_terminal/src/command/builtin/receipt/run.rs:36`](../../userland/capsule_terminal/src/command/builtin/receipt/run.rs#L36 "mk_attest_entries")), which needs
`AttestRead` too (`src/syscall/contract/cap_table/mk.rs:58`).
[Terminal](../using/terminal.md) has the other commands.


## See also

- [Protections and limits](protections-and-limits.md)
- [STARK attestation](stark-attestation.md)
- [Capsule isolation](capsule-isolation.md)
- [Threat model](../overview/threat-model.md)
- [CI](../build/ci.md)
- [Make targets](../build/make-targets.md)
- [Tests and proofs](../contributing/tests-and-proofs.md)
- [Kernel logging](../kernel/logging.md)
- [The Linux personality](../userland/linux-personality.md)

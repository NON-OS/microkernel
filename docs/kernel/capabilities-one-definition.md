# Capabilities: One definition

Part of [Capabilities](capabilities.md).

## One definition

The kernel names every capability once, in the `capability_table` list, with the
bit it occupies ([`src/capabilities/types/defs.rs:18-99`](../../src/capabilities/types/defs.rs#L18-L99 "capability_table")). There are 51, on bits
0 to 50, and `count` is derived from the list so it cannot drift from it
([`src/capabilities/types/table.rs:42-46`](../../src/capabilities/types/table.rs#L42-L46 "count")).

[abi/caps.toml](../../abi/caps.toml) publishes the same bits for toolchains and
[capsule](../overview/glossary-boot-root-record.md#capsule) authors. Its `[bits]` table, starting
at `CORE_EXEC`, is generated from the kernel list by `scripts/gen_caps_abi.py`
([`abi/caps.toml:6-9`](../../abi/caps.toml#L6-L9 "CORE_EXEC")). The kernel never reads the file;
`scripts/check_caps_abi.py` compares the two:

```
$ python3 scripts/check_caps_abi.py
caps-abi: 40 published bits agree with the kernel
```

## The capability word

A [capability word](../overview/glossary-boot-root-record.md#capability-word) is a `u64` with one
bit per capability. `caps_to_bits` and `bits_to_caps` convert between the word
and a list ([`src/capabilities/bits.rs:48-56`](../../src/capabilities/bits.rs#L48-L56 "bits_to_caps")). The word is what a
[manifest](../overview/glossary-linux-personality.md#manifest) declares, what an
[endpoint](../overview/glossary-dma-pool.md#endpoint) requires, and what `MkCapGrant` and
`MkCapRevoke` take.

Each process control block holds its [capability
token](../overview/glossary-boot-root-record.md#capability-token) as the source of truth and
`caps_bits` as a cached copy of the word ([`src/security/capsule_manifest/verify/mod.rs:22-27`](../../src/security/capsule_manifest/verify/mod.rs#L22-L27 "caps_bits")). `has`
asks whether a pid holds every bit of a mask and answers no for an unknown pid
([`src/process/caps/calls.rs:35-37`](../../src/process/caps/calls.rs#L35-L37 "has")).

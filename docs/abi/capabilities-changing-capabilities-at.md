# Capabilities: Changing capabilities at run time

Part of [Capabilities](capabilities.md).

## Changing capabilities at run time

Three calls work on the mask of another process. `sys_cap_grant` needs `Admin`, the
caller must already hold every bit it grants, so a grant never creates
authority, and the bits must lie inside the envelope of the target
(`grant_rule::grant_decision`). `sys_cap_revoke` lets a process drop its own
bits freely; from another process it needs `Admin` and being init or the
parent of the target, and a protected service (compositor, input router, policy,
the net stack) answers to init alone (`grant_rule::revoke_decision`). Both mint the target a
fresh token, and `revoke` also raises the revocation epoch of the target first, so a
copy of its old token fails `check_revocation_epoch`
([`src/process/caps/calls.rs:52-61`](../../src/process/caps/calls.rs#L52-L61 "revoke")). `sys_cap_check` returns 1 when the target holds
every bit of the mask and 0 otherwise, for any caller with a valid token
([`src/syscall/microkernel/capability/handlers.rs:96-102`](../../src/syscall/microkernel/capability/handlers.rs#L96-L102 "sys_cap_check")). `u32_arg` refuses the
pid argument, rather than truncating it, when it does not fit in 32 bits
([`src/syscall/microkernel/dispatch/capability.rs:30-31`](../../src/syscall/microkernel/dispatch/capability.rs#L30-L31 "SYS_OBJ_MINT")).

## Groups and delegation

`abi/caps.toml` also publishes named groups and the rights each group may hand
to another. They are policy, written by hand. The file says each group is the
mask of a real capsule, `SERVICE` for one being that of the keyring
([`abi/caps.toml:64-70`](../../abi/caps.toml#L64-L70 "SERVICE")). None matches its capsule exactly on 2026-12-20: the
keyring, for one, declares `IPC`, `Memory`, `Crypto` and `Keyring`, 0x10000038
(`CAPSULE_REQUIRED_CAPS`, [`userland/capsule_keyring/Capsule.mk:20`](../../userland/capsule_keyring/Capsule.mk#L20 "CAPSULE_REQUIRED_CAPS")),
where `SERVICE` holds `CORE_EXEC`, `MEMORY` and `IPC`. The kernel
does not read this file.

| Entry | Capabilities |
|---|---|
| `BASIC` | `CORE_EXEC`, `MEMORY` |
| `SERVICE` | `CORE_EXEC`, `MEMORY`, `IPC` |
| `OPER` | `CORE_EXEC`, `MEMORY`, `IPC`, `PROCESS_CONTROL` |
| `GRAPHICS_SERVICE` | `CORE_EXEC`, `MEMORY`, `IPC`, `GRAPHICS_DISPLAY_QUERY`, `GRAPHICS_SURFACE_CREATE`, `GRAPHICS_SURFACE_MAP`, `GRAPHICS_PRESENT` |
| `BASIC_to_BASIC` | `CORE_EXEC`, `MEMORY` |
| `OPER_to_SERVICE` | `CORE_EXEC`, `MEMORY`, `IPC` |
| `OPER_to_BASIC` | `CORE_EXEC`, `MEMORY` |
| `SERVICE_to_BASIC` | `CORE_EXEC`, `MEMORY` |

## Limits

- The `[token]` section of `abi/caps.toml` does not describe the kernel token:
  `id_bytes` and `mac_bytes` say 32, while `CapabilityToken` holds a `u64`
  `token_id` and a 64-byte `signature` ([`abi/caps.toml:79-86`](../../abi/caps.toml#L79-L86 "mac_bytes"),
  [`src/capabilities/token/types/defs.rs:28-38`](../../src/capabilities/token/types/defs.rs#L28-L38 "signature")), which `sign_token` fills with
  `mac64` ([`src/capabilities/token/sign.rs:22-29`](../../src/capabilities/token/sign.rs#L22-L29 "mac64")). The `algo` the `[mac]`
  section publishes is `sha3-256` ([`abi/caps.toml:67-70`](../../abi/caps.toml#L67-L70 "groups")). The `mac64` the
  kernel computes is one keyed BLAKE3 hash read to 64 bytes
  (`src/capabilities/token/material.rs:45-54`).
- `check_caps_abi.py` checks bit values, and `read_abi` collects every name a
  group or delegation line uses, each of which must be a published bit
  ([`scripts/check_caps_abi.py:71-81`](../../scripts/check_caps_abi.py#L71-L81 "read_abi")). Which capabilities a group should hold is
  policy, and no script judges it.

## See also

- [The NONOS ABI](README.md)
- [Syscalls](syscalls.md)
- [Kernel capabilities](../kernel/capabilities.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [Shipping an app: choosing the capability
  word](../userland/shipping-an-app-declare.md#choosing-the-capability-word)
- [Capsule isolation](../security/capsule-isolation.md)
- [abi/caps.toml](../../abi/caps.toml)

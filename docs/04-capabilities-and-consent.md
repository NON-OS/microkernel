# 4. Capabilities and consent

A capability is one bit in a 64-bit word that the kernel keeps for each
process. Each kernel system call names the bits it needs, and `dispatch`
checks them before the handler runs ([section 1.3](01-architecture-and-layers.md#13-the-one-entry)).
After spawn, the kernel widens a word in one way only: `MkCapGrant` from a
holder of `Admin`, inside the envelope of the target. A code typed by the
person at the machine widens other things: the bits the next start of a
program built here gets, the roots the machine runs, one send, or a
workbench. Removing bits needs neither.

## 4.1 The word

The bits are defined once, in [`src/capabilities/types/defs.rs:20`](../src/capabilities/types/defs.rs#L20 "CoreExec"),
and `scripts/gen_caps_abi.py` writes them to `abi/caps.toml`, which
`check_caps_abi.py` checks. `check_cap_parity.py` fails the checks if either
userland copy differs from the kernel. 52 bits are defined. The kernel checks 49 of
them; `IO`, `Hardware` and `Entropy` are defined but no call checks them
([`tools/nonos_cap_audit_checks.py:34`](../tools/nonos_cap_audit_checks.py#L34 "UNENFORCED")).

A new process inherits from its parent only `CoreExec`, `IPC` and `Memory`
([`src/process/core/table/ambient.rs:28`](../src/process/core/table/ambient.rs#L28 "AMBIENT_CAPS")),
and a compile-time assertion keeps hardware, `Admin`, `Debug` and the other
sensitive bits out of that set
([`src/process/core/table/ambient.rs:65`](../src/process/core/table/ambient.rs#L65 "assert")).
A spawned capsule then gets the word from its manifest, as
[section 0.2](00-what-nonos-is.md#02-the-guarantees) states. A boot profile
that runs no network removes `Network` from every other program
([`profile_gate.rs:52`](../src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs#L52 "caps")).

## 4.2 Grant, revoke, check

| Call | Allowed when | Otherwise |
|---|---|---|
| `MkCapGrant(pid, mask)` | the caller holds `Admin` and every bit of `mask` ([`grant_rule.rs:25`](../src/syscall/microkernel/capability/grant_rule.rs#L25 "may_grant")), and `mask` lies inside the envelope of the target ([`grant_rule.rs:33`](../src/syscall/microkernel/capability/grant_rule.rs#L33 "within_envelope")) | EPERM |
| `MkCapRevoke(pid, mask)` | the caller is in the process of the target; or it holds `Admin` and is init or the parent; init alone for the compositor, input router, net stack and policy ([`grant_rule.rs:60`](../src/syscall/microkernel/capability/grant_rule.rs#L60 "revoke_decision")) | EPERM |
| `MkCapCheck(pid, mask)` | the caller asks about its own group, a process it took a message from, or holds `AttestRead` or `ProcessControl` ([`handlers.rs:98`](../src/syscall/microkernel/capability/handlers.rs#L98 "sys_cap_check")) | EPERM |

The envelope is the required and optional bits of the manifest under the
image ceiling, recorded at spawn, so no grant lifts a process above what its
manifest admitted. A revoke raises the revocation epoch of the target and
issues a new token without the bits
([`src/process/caps/calls.rs:52`](../src/process/caps/calls.rs#L52 "revoke")),
so a copy of the old token fails the epoch check
([`check_epoch.rs:25`](../src/syscall/contract/resolver/check_epoch.rs#L25 "check_revocation_epoch")).

## Parts

- [4.3 Consent and 4.4 Limits](04-capabilities-and-consent-limits.md)

## 4.5 Check it yourself

```
python3 tools/nonos-cap-audit         # 52 declared, 49 consulted, 3 known unenforced
python3 scripts/check_cap_parity.py   # kernel and 2 mirrors agree
```

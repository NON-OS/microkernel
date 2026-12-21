# nsh/1 roles and grants

A user logs in with a role grant. The host checks it against a signed role
table and a signed revocation list. Every time is a `u64` count of
milliseconds that the host reads from its own clock and passes in. All
integers are little-endian.

Implemented in: [`userland/nsh_roles/src/lib.rs:19-24`](../../userland/nsh_roles/src/lib.rs#L19-L24 "nsh-policy"); the time is the `now_ms` the caller passes ([`check/host.rs:36`](../../userland/nsh_roles/src/check/host.rs#L36 "now_ms")).

## Pages

| Page | Covers |
|---|---|
| [nsh-v1-roles-formats.md](nsh-v1-roles-formats.md) | `nsh-grant/1` and its approvals, `nsh-policy/1`, `nsh-revoke/1`. |
| [nsh-v1-roles-caps.md](nsh-v1-roles-caps.md) | The kernel capability names, the forbidden ones, the shipped roles. |
| [nsh-v1-roles-checks.md](nsh-v1-roles-checks.md) | The login checks and the escalation checks, in order, and their refusals. |

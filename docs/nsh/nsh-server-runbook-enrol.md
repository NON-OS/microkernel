# nsh in the server profile: enrolment and records

This page covers sections 4 and 5 of the runbook: enrolling a machine off the machine, and the records nsh.attest reads for it.

## 4. Enrol the machine (operator, off the machine)

Copy the request files off the machine (the Files app, or the Terminal,
onto removable media): `host.public`, `enrol.nonce`, `enrol.doc`,
`ek.public`, `ek.cert` when the TPM holds one, and `ak.public`
([`userland/capsule_nsh_attest/src/request.rs:34`](../../userland/capsule_nsh_attest/src/request.rs#L34 "host.public"), [`userland/capsule_nsh_attest/src/tpm_keys.rs:31`](../../userland/capsule_nsh_attest/src/tpm_keys.rs#L31 "ek.public")).

First the machine shows that its AK lives in the TPM with that EK. On the
machine the operator runs, with `tools/nsh-enrol`
([`tools/nsh-enrol/src/cli/credential.rs:37`](../../tools/nsh-enrol/src/cli/credential.rs#L37 "make")):

```
nsh-enrol credential --ek-public ek.public --ek-cert ek.cert \
    [--ek-ca CA ...] --ak-public ak.public --out cred
```

Put `cred/credential.blob` and `cred/credential.secret` under `/nonos/nsh`
on the machine, with the Files app. Within five seconds
([`userland/capsule_nsh_attest/src/credential.rs:36`](../../userland/capsule_nsh_attest/src/credential.rs#L36 "LOOK_MS")) nsh.attest
activates them against its EK and writes `/nonos/nsh/credential.answer`;
its serial line says so, or that the TPM refused them
([`userland/capsule_nsh_attest/src/activation.rs:53`](../../userland/capsule_nsh_attest/src/activation.rs#L53 "line")).
Copy that file off; `cred/credential.expect` never leaves the operator.

```
nsh-enrol activated --expect cred/credential.expect --answer credential.answer
```

prints the AK, x then y in hex, only for the answer of the TPM holding
that EK and AK ([`tools/nsh-enrol/src/cli/credential.rs:59`](../../tools/nsh-enrol/src/cli/credential.rs#L59 "activated")). Then, with
`tools/nsh-enrol` ([`tools/nsh-enrol/src/cli/dispatch.rs:33`](../../tools/nsh-enrol/src/cli/dispatch.rs#L33 "inspect"), [`tools/nsh-enrol/src/cli/make.rs:27`](../../tools/nsh-enrol/src/cli/make.rs#L27 "body"),
[`tools/nsh-enrol/src/cli/sign.rs:28`](../../tools/nsh-enrol/src/cli/sign.rs#L28 "expect")):

```
nsh-enrol inspect --doc enrol.doc
nsh-enrol body --expect cred/credential.expect --answer credential.answer \
    --doc enrol.doc --nonce "$(cat enrol.nonce)" \
    --host-keys host.public --host NAME --fleet FLEET_HEX \
    --loader LOADER_HEX [--boot-app HEX ...] --days N \
    --authority authority.public --out body
nsh-enrol sign --body body --expect BODY_SHA256 --key authority.secret --out enrol
```

`inspect` prints the attestation key the TPM quoted with
([`tools/nsh-enrol/src/inspect.rs:32`](../../tools/nsh-enrol/src/inspect.rs#L32 "ak")). `--days` takes 1 to 3650
([`tools/nsh-enrol/src/cli/make.rs:43`](../../tools/nsh-enrol/src/cli/make.rs#L43 "days")), and `sign` refuses a body whose SHA-256 is not
`--expect`, the value `body` prints ([`tools/nsh-enrol/src/cli/make.rs:63`](../../tools/nsh-enrol/src/cli/make.rs#L63 "expect")). `body` takes
the AK only from the activation ([`tools/nsh-enrol/src/cli/make.rs:33`](../../tools/nsh-enrol/src/cli/make.rs#L33 "activated")):
`credential.expect` from `nsh-enrol credential`, and the answer the machine
gave by activating that credential against its EK (`src/security/tpm/enroll`,
`activate_credential`). It refuses an answer that is not the credential, then
checks the quote, the binding to these host keys and the event log. The nonce belongs to the machine: the document is as fresh as the
first boot of the machine, and it names exactly the keys in `host.public`.

## 5. The records of the machine

nsh.attest reads four files from `/nonos/nsh` for **every** connection and
hands them to nsh.front, which checks them before it serves
([`userland/capsule_nsh_attest/src/records.rs:55-59`](../../userland/capsule_nsh_attest/src/records.rs#L55-L59 "ENROL_PATH")):

| file | what | made by |
|---|---|---|
| `enrol` | the machine `nsh-enrol/1` certificate ([`userland/nsh_wire/src/enrol.rs:17`](../../userland/nsh_wire/src/enrol.rs#L17 "nsh-enrol/1")) | `nsh-enrol sign` (section 4) |
| `roles` | the signed role table (`nsh-policy/1`, [`userland/nsh_roles/src/policy/mod.rs:17`](../../userland/nsh_roles/src/policy/mod.rs#L17 "nsh-policy/1")) | `nsh-roles table` |
| `roles.anchor` | the key id the table is pinned under: the hex `nsh-roles table` prints ([`tools/nsh-roles/src/cli/make.rs:53`](../../tools/nsh-roles/src/cli/make.rs#L53 "anchor")), or the 32 bytes raw ([`userland/capsule_nsh_attest/src/records.rs:25`](../../userland/capsule_nsh_attest/src/records.rs#L25 "anchor")) | `nsh-roles table` |
| `revocations` | the signed revocation list (`nsh-revoke/1`, [`userland/nsh_roles/src/revoke/mod.rs:17`](../../userland/nsh_roles/src/revoke/mod.rs#L17 "nsh-revoke/1")) | `nsh-roles revoke` ([`tools/nsh-roles/src/cli/dispatch.rs:30`](../../tools/nsh-roles/src/cli/dispatch.rs#L30 "revoke")) |

Put them on the machine as the request came off it. Each is signed or
pinned data: a file that does not open is refused, never trusted
([`userland/capsule_nsh_front/src/unready.rs:75`](../../userland/capsule_nsh_front/src/unready.rs#L75 "Table")).

**Freshness.** The role table says how long a revocation list is trusted
(`revocation_max_age_ms`, at most one day,
[`userland/nsh_roles/src/policy/mod.rs:43`](../../userland/nsh_roles/src/policy/mod.rs#L43 "MAX_REVOCATION_AGE_MS")). The rule is applied to the list
the machine holds, at each login, against the machine clock: a stale
list refuses every login `REVOCATION_STALE` until a fresh one is put in
place ([`userland/nsh_roles/src/check/host.rs:49-50`](../../userland/nsh_roles/src/check/host.rs#L49-L50 "fresh")). The image itself never ages, since it carries no list: refresh
`/nonos/nsh/revocations` with `nsh-roles revoke` within the age of the table,
and the next login reads it, with no reboot ([`userland/capsule_nsh_attest/src/records.rs:22`](../../userland/capsule_nsh_attest/src/records.rs#L22 "reboot")).

**Rollback.** nsh.front keeps the newest table serial and list issue time
it has served under this boot, and turns away a table or list older than
either (`capsule_nsh_front/src/marks.rs`). Across a reboot the freshness
rule keeps an old list out.

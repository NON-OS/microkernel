# nsh in the server profile: enrolment and records

This page covers sections 4 and 5 of the runbook: enrolling a machine off the machine, and the records nsh.attest reads for it.

## 4. Enrol the machine (operator, off the machine)

Copy the three request files off the machine (the Files app, or the
Terminal, onto removable media). On the machine the operator runs, with
`tools/nsh-enrol`:

```
nsh-enrol inspect --doc enrol.doc
nsh-enrol body --doc enrol.doc --nonce "$(cat enrol.nonce)" --ak AK_HEX \
    --host-keys host.public --host NAME --fleet FLEET_HEX \
    --loader LOADER_HEX [--boot-app HEX ...] --days N \
    --authority authority.public --out body
nsh-enrol sign --body body --expect BODY_SHA256 --key authority.secret --out enrol
```

`inspect` prints the attestation key the TPM quoted with. Pass `body` only
an AK the registrar activated against the machine EK
(`src/security/tpm/enroll`, `activate_credential`); `nsh-enrol` checks the
quote, the binding to these host keys and the event log, not that the AK is
one the TPM itself made. The nonce belongs to the machine: the document is as fresh as the
first boot of the machine, and it names exactly the keys in `host.public`.

## 5. The records of the machine

nsh.attest reads four files from `/nonos/nsh` for **every** connection and
hands them to nsh.front, which checks them before it serves:

| file | what | made by |
|---|---|---|
| `enrol` | the machine `nsh-enrol/1` certificate | `nsh-enrol sign` (section 4) |
| `roles` | the signed role table (`nsh-policy/1`) | `nsh-roles table` |
| `roles.anchor` | the key id the table is pinned under: the hex `nsh-roles table` prints, or the 32 bytes raw | `nsh-roles table` |
| `revocations` | the signed revocation list (`nsh-revoke/1`) | `nsh-roles revoke` |

Put them on the machine as the request came off it. Each is signed or
pinned data: a file that does not open is refused, never trusted.

**Freshness.** The role table says how long a revocation list is trusted
(`revocation_max_age_ms`, at most one day). The rule is applied to the list
the machine holds, at each login, against the machine clock: a stale
list refuses every login `REVOCATION_STALE` until a fresh one is put in
place. The image itself never ages, since it carries no list: refresh
`/nonos/nsh/revocations` with `nsh-roles revoke` within the age of the table,
and the next login reads it, with no reboot.

**Rollback.** nsh.front keeps the newest table serial and list issue time
it has served under this boot, and turns away a table or list older than
either (`capsule_nsh_front/src/marks.rs`). Across a reboot the freshness
rule keeps an old list out.

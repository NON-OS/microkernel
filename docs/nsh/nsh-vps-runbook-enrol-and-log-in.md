# nsh on a NØNOS guest: enrol, log in, check the record

Steps 4 to 6: enrol the guest and boot again, log in, and check the session record offline. Part of [the runbook](nsh-vps-runbook.md), which says what a development guest can prove and what runs where.

## 4. Enrol it and boot again (pending)

Copy the request of the machine (`host.public`, `enrol.nonce`, `enrol.doc` from
`/nonos/nsh`) off the guest into a directory
([`userland/capsule_nsh_attest/src/said.rs:68`](../../userland/capsule_nsh_attest/src/said.rs#L68 "Request")), then:

```
cd userland/nsh_server_proofs
cargo run --bin nsh-devkit -- enrol ../../target/dev/nsh-records \
    ../../target/dev/nsh-client REQ/host.public REQ/enrol.doc LOADER
```

This writes the records again with new keys, and an `enrol` naming the
machine, its key, its PCRs, its other PCR 4 applications as boot
applications, and the host keys it made
([`userland/nsh_server_proofs/src/bin/nsh_devkit.rs:25-29`](../../userland/nsh_server_proofs/src/bin/nsh_devkit.rs#L25-L29 "enrol"),
[`userland/nsh_server_proofs/src/kit/devkit/files.rs:60-61`](../../userland/nsh_server_proofs/src/kit/devkit/files.rs#L60-L61 "enrolment")). The client files in
`target/dev/nsh-client` are written again with it; use the new ones. Put
`enrol`, `roles`, `roles.anchor` and `revocations` under `/nonos/nsh` on the
guest. No rebuild and no reboot: the records are read again for the next
connection ([`userland/capsule_nsh_attest/src/records.rs:17-22`](../../userland/capsule_nsh_attest/src/records.rs#L17-L22 "records")), and its measurement does not depend on them.

## 5. Log in (pending)

```
cd userland/nsh_client
cargo run --release --features cli,nonos --bin nsh -- \
    --connect 127.0.0.1:2222 --host db-1.eu.example \
    --fleet f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1 \
    --authority ../../target/dev/nsh-client/authority.public \
    --releases ../../target/dev/nsh-probe/releases \
    --files-sha256 PIN_HEX \
    --key ../../target/dev/nsh-client/user.secret \
    --grant ../../target/dev/nsh-client/grant \
    --records records
```

`--files-sha256` pins the trust files: SHA-256 of `nsh-client-files/1` and a
NUL, then each file named by `--authority`, `--releases` and `--revoked-enrol`,
in that order, as its length in eight little-endian bytes and its bytes
([`userland/nsh_client/src/connect/files.rs:82`](../../userland/nsh_client/src/connect/files.rs#L82 "files_digest")). `nsh`
reads each file once and refuses them unless they hash to the pin; the refusal
names the digest they have ([`userland/nsh_client/src/connect/files.rs:94`](../../userland/nsh_client/src/connect/files.rs#L94 "pinned")),
to compare with the one `nsh-enrol files-pin` printed where the files were made
([`tools/nsh-enrol/src/cli/files_pin.rs:27`](../../tools/nsh-enrol/src/cli/files_pin.rs#L27 "run")).

The client checks the host hybrid signature, its enrolment and its
attestation **before** it sends the user credential
([`userland/nsh_client/src/client/proof.rs:43-58`](../../userland/nsh_client/src/client/proof.rs#L43-L58 "signed")). A host that has not
admitted the login 60 seconds after the connection is given up on; a slow
guest under TCG may need more, with `--handshake SECS` (1 to 3600)
([`userland/nsh_client/src/connect/args.rs:47-48`](../../userland/nsh_client/src/connect/args.rs#L47-L48 "HANDSHAKE_SECS"), [`userland/nsh_client/src/connect/args.rs:87-90`](../../userland/nsh_client/src/connect/args.rs#L87-L90 "secs")). When
the client refuses the host, or the host refuses the login, `nsh` prints
what failed and what to change, then the name of the refusal from
`nsh-v1-refusals.md` in brackets, and exits 255
([`userland/nsh_client/src/connect/explain.rs:67`](../../userland/nsh_client/src/connect/explain.rs#L67 "Refused"), [`userland/nsh_client/src/connect/mod.rs:68-71`](../../userland/nsh_client/src/connect/mod.rs#L68-L71 "status")). A connection closed before
the login is said apart from one lost during a session: through the QEMU
forward it is what a guest that does not listen looks like, so check that
the route is Direct ([`userland/nsh_client/src/connect/explain.rs:68-71`](../../userland/nsh_client/src/connect/explain.rs#L68-L71 "Lost")). The session then runs
the shared NONOS shell (`nonos_shell::session`):

```
for i in 1 2 3; do echo nsh-$i; done
if test 6 -lt 7; then seq 40 | tail -n 1; fi
date; uptime; mem; ps | grep nsh
exit
```

`help` lists every command ([`userland/nonos_shell/src/route/session.rs:49`](../../userland/nonos_shell/src/route/session.rs#L49 "help")). nsh.front holds no filesystem capability
([`userland/capsule_nsh_front/Capsule.mk:2`](../../userland/capsule_nsh_front/Capsule.mk#L2 "FileSystem")), so
`diff` and redirects are refused ([`userland/capsule_nsh_front/src/shell_host.rs:58-59`](../../userland/capsule_nsh_front/src/shell_host.rs#L58-L59 "read_file"),
[`userland/nonos_shell/src/session/simple.rs:55`](../../userland/nonos_shell/src/session/simple.rs#L55 "redirects")).

`exit`, Ctrl-] or the end of standard input closes the session; the host
then ends it and sends its record. A host that has not ended a closed
session 60 seconds later is given up on, with `--close-wait SECS` (1 to
3600) to allow more, and no record is kept ([`userland/nsh_client/src/connect/args.rs:52`](../../userland/nsh_client/src/connect/args.rs#L52 "CLOSE_WAIT_SECS"),
[`userland/nsh_client/src/connect/session.rs:92-93`](../../userland/nsh_client/src/connect/session.rs#L92-L93 "closed_by"), [`userland/nsh_client/src/connect/explain.rs:79-81`](../../userland/nsh_client/src/connect/explain.rs#L79-L81 "Unended")).

## 6. Check the record (pending)

With `--records`, the client keeps the session record and the attestation
document beside it ([`userland/nsh_client/src/connect/report_record.rs:42`](../../userland/nsh_client/src/connect/report_record.rs#L42 "records")). Check them offline with `nsh-verify-record`
(`nsh-v1-record.md`).

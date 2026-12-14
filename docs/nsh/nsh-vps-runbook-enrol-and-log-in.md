# nsh on a NØNOS guest: enrol, log in, check the record

Steps 4 to 6: enrol the guest and boot again, log in, and check the session record offline. Part of [the runbook](nsh-vps-runbook.md), which says what a development guest can prove and what runs where.

## 4. Enrol it and boot again (pending)

Copy the request of the machine (`host.public`, `enrol.nonce`, `enrol.doc` from
`/nonos/nsh`) off the guest into a directory, then:

```
cd userland/nsh_server_proofs
cargo run --bin nsh-devkit -- enrol ../../target/dev/nsh-records \
    ../../target/dev/nsh-client REQ/host.public REQ/enrol.doc LOADER
```

This writes the records again with new keys, and an `enrol` naming the
machine, its key, its PCRs, its other PCR 4 applications as boot
applications, and the host keys it made. The client files in
`target/dev/nsh-client` are written again with it; use the new ones. Put
`enrol`, `roles`, `roles.anchor` and `revocations` under `/nonos/nsh` on the
guest. No rebuild and no reboot: nsh.front reads the records for the next
connection, and its measurement does not depend on them.

## 5. Log in (pending)

```
cd userland/nsh_client
cargo run --release --features cli,nonos --bin nsh -- \
    --connect 127.0.0.1:2222 --host db-1.eu.example \
    --fleet f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1 \
    --authority ../../target/dev/nsh-client/authority.public \
    --releases ../../target/dev/nsh-probe/releases \
    --key ../../target/dev/nsh-client/user.secret \
    --grant ../../target/dev/nsh-client/grant \
    --records records
```

The client checks the host hybrid signature, its enrolment and its
attestation **before** it sends the user credential. A host that has not
admitted the login 60 seconds after the connection is given up on; a slow
guest under TCG may need more, with `--handshake SECS` (1 to 3600). When
the client refuses the host, or the host refuses the login, `nsh` prints
what failed and what to change, then the name of the refusal from
`nsh-v1-refusals.md` in brackets, and exits 255. A connection closed before
the login is said apart from one lost during a session: through the QEMU
forward it is what a guest that does not listen looks like, so check that
the route is Direct. The session then runs
the shared NONOS shell (`nonos_shell::session`):

```
for i in 1 2 3; do echo nsh-$i; done
if test 6 -lt 7; then seq 40 | tail -n 1; fi
date; uptime; mem; ps | grep nsh
exit
```

`help` lists every command. nsh.front holds no filesystem capability, so
`diff` and redirects are refused.

`exit`, Ctrl-] or the end of standard input closes the session; the host
then ends it and sends its record. A host that has not ended a closed
session 60 seconds later is given up on, with `--close-wait SECS` (1 to
3600) to allow more, and no record is kept.

## 6. Check the record (pending)

With `--records`, the client keeps the session record and the attestation
document beside it. Check them offline with `nsh-verify-record`
(`nsh-v1-record.md`).

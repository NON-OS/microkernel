# nsh.front / nsh.attest: the in-guest nsh/1 host

This note describes the two NØNOS capsules that let `nsh`, the attested,
post-quantum remote shell, run **inside** a booted NØNOS guest and accept a
connection from the finished `nsh` client, how they are built and wired, how to
produce the development fixtures they need, and exactly what remains for a full
in-guest boot test. It is the companion to the nsh specification in `docs/nsh`
("What waits") and `docs/nsh/nsh-v1*.md`.

Both are release capsules, shipped by the `server` profile alone
(`nonos-server`); a sealed release admits them only through the
signer of the release, whose public halves are under `nonos-data/trust/`. The release build
and the steps of the operator are in [nsh-server-runbook.md](nsh-server-runbook.md).
This note covers the development side: the devkit and the development twin,
which use throwaway keys only. Nothing here signs or enrols anything with the
release keys.

## Parts

- [The architecture of the two capsules](nsh-front-devkit-architecture.md)
- [Ports, the clearnet listener, the mixnet rule and the build](nsh-front-devkit-ports.md)
- [Development records and the boot test](nsh-front-devkit-records.md)

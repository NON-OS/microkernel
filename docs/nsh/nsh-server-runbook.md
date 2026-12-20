# nsh in the server profile: the runbook

This runbook covers a NØNOS image that serves nsh/1 for real: the `standard`
profile, which carries the nsh capsules, or the `server` profile, which is the
same system, sealed with the release keys like every other release image, and
the steps of the operator to enrol each machine that boots it. The development
twin of the same profile is the test image (section 6); it uses throwaway
keys only.

## Parts

- [1 and 2. What ships, where the keys live, and the seal](nsh-server-runbook-keys.md)
- [3. First boot of a machine, with no TPM or a new kernel](nsh-server-runbook-first-boot.md)
- [4 and 5. Enrolling the machine and its records](nsh-server-runbook-enrol.md)
- [6. The twin and the client](nsh-server-runbook-twin.md)

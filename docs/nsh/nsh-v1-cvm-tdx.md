# nsh/1 and Intel TDX

How the client checks the quote of an Intel TDX trust domain. The reasons
for checking hardware evidence at all, and the SEV-SNP check, are in
[nsh-v1-cvm.md](nsh-v1-cvm.md).

Implemented in: `userland/nsh_cvm/src/tdx/`. Proofs:
`userland/nsh_cvm_proofs` (`tdx_accept`, `tdx_refuse`, `tdx_fields`, `tdx_revoke`,
`tdx_tcb_info`, `tdx_tcb_grade`, `tdx_qe_identity`, `json_reader`).

## Parts

- [The evidence, the binding and the pinned root](nsh-v1-cvm-tdx-evidence.md)
- [The checks of the client, its TDX policy, the limits and the state of the system](nsh-v1-cvm-tdx-checks.md)

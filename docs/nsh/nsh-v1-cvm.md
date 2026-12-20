# nsh/1 and confidential VMs

On a machine someone else runs, the hosting provider controls the
hypervisor, the memory of every ordinary guest, and any virtual TPM it
offers. A TPM quote from such a guest proves what the virtual TPM of the provider
was told, which the provider decides. A confidential VM moves the root
of trust from the provider to the CPU vendor: the CPU measures the guest at
launch, encrypts its memory, and signs a report with a key only the CPU
holds, under a chain that ends at the vendor root.

`nsh_cvm` is the client check of that report. It runs offline, from
roots pinned in the client, so a provider that answers for the vendor key
server gains nothing. The SEV-SNP check is in the parts below; the TDX check is in
[nsh-v1-cvm-tdx.md](nsh-v1-cvm-tdx.md). What each hosting mode protects
against the provider is in [nsh-v1-trust-modes.md](nsh-v1-trust-modes.md).

Implemented in: `userland/nsh_cvm`. Proofs: `userland/nsh_cvm_proofs`.

## Parts

- [AMD SEV-SNP: the evidence, the binding and the pinned keys](nsh-v1-cvm-snp-evidence.md)
- [AMD SEV-SNP: the checks, the policy, the limits and the state of the system](nsh-v1-cvm-snp-checks.md)

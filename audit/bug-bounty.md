# NØNOS security bug bounty (draft)

Draft policy for the maintainers to review. Amounts, currency, dates and the final contact are the maintainers' to set.
Items marked **proposed** are suggestions, not commitments the project has made.

## 1. Before you start

- NØNOS is pre-1.0 ([`VERSION`](../VERSION) 0.9.3.5 on 2026-12-20). Fixes land on `main`. There is no long-term-support branch.
- **What is not yet shown to work.** Several protections exist in code but have no committed
 evidence of running on a booted system:
 - the bootloader STARK check of the kernel at boot;
 - the spawn gate of the kernel refusing bad capsules on `main`;
 - the kernel check of the bootloader;
 - LocalSign;
 - the Linux personality.

 Breaking any of these still counts. A report that shows one of them does not do what its code
 says is exactly what this programme pays for.
- **No hardware runs yet.** Every result so far is from QEMU or host tests. A report that only
 reproduces on real hardware is welcome. Please give the machine model, firmware version and TPM
 interface.
- **Secure Boot signing does not exist yet.** "The firmware boots an unsigned loader" is a known
 gap, not a finding ([section 3](bug-bounty-scope.md#3-out-of-scope)).

## Parts

- [2 and 3: in scope and out of scope](bug-bounty-scope.md)
- [4: severity](bug-bounty-severity.md)
- [5 to 7: rewards, safe harbour, and reporting and disclosure](bug-bounty-rewards.md)

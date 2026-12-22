# nsh/1 on a confidential VM: what a NØNOS guest needs

The client check of a confidential VM is built
([nsh-v1-cvm.md](nsh-v1-cvm.md), [nsh-v1-cvm-tdx.md](nsh-v1-cvm-tdx.md)):
given an SEV-SNP report or a TDX quote and its certificates, it proves
the evidence came from a genuine AMD or Intel part, at an accepted TCB,
running an accepted launch measurement, for this handshake. This page
states what the NØNOS kernel needs to be that guest, which parts exist
in the tree today, and which do not. A NØNOS kernel does not yet run as
an SEV-SNP or TDX guest.

## The evidence a guest must produce

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
    participant C as nsh client
    participant F as nsh.front
    participant A as nsh.attest
    participant K as kernel
    participant P as AMD-SP or TDX module
    C->>F: CLIENT_HELLO
    F->>A: the challenge of this handshake
    A->>K: REPORT_DATA = SHA-512(label || challenge)
    K->>P: SNP_GUEST_REQUEST or TDG.MR.REPORT
    P-->>K: signed report, or a TD report to quote
    K-->>A: the report, and the VCEK or PCK chain
    A-->>F: evidence
    F-->>C: HOST_PROOF with the evidence
```

`REPORT_DATA` is fixed by the client: SHA-512 of `nsh/1 snp report\0`
or `nsh/1 tdx report\0`, then the 32-byte handshake challenge
([`userland/nsh_cvm/src/snp/bind.rs:28`](../../userland/nsh_cvm/src/snp/bind.rs#L28 "report_data"), [`userland/nsh_cvm/src/tdx/bind.rs:28`](../../userland/nsh_cvm/src/tdx/bind.rs#L28 "report_data")).
The guest kernel must put exactly those 64 bytes in its request and
nothing the host chose.

## What exists in the tree

| Piece | Where | What it does |
|---|---|---|
| Encryption detection | [`src/memory/encryption/detect.rs:22`](../../src/memory/encryption/detect.rs#L22 "detect_encryption_support") | Reads CPUID 0x8000001F: SME and SEV support, the C-bit position, the physical address reduction ([`src/memory/encryption/detect.rs:43`](../../src/memory/encryption/detect.rs#L43 "detect_amd_encryption")); CPUID 7 for Intel TME ([`src/memory/encryption/detect.rs:55`](../../src/memory/encryption/detect.rs#L55 "detect_intel_encryption")). Records whether CPUID 1 reports a hypervisor ([`src/memory/encryption/detect.rs:24`](../../src/memory/encryption/detect.rs#L24 "hypervisor")). |
| SEV guest status | [`src/memory/encryption/sme/init_sme.rs:25`](../../src/memory/encryption/sme/init_sme.rs#L25 "init_sme"), [`src/memory/encryption/sme/constants.rs:19`](../../src/memory/encryption/sme/constants.rs#L19 "MSR_AMD_SEV_STATUS") | Under a hypervisor with SEV advertised, reads `SEV_STATUS` (MSR 0xC0010131) and accepts bit 0, SEV enabled. Bits 1 (SEV-ES) and 2 (SNP) are not read. |
| C-bit walker | [`src/memory/encryption/walker/apply_cbit_to_kernel_mappings.rs:31`](../../src/memory/encryption/walker/apply_cbit_to_kernel_mappings.rs#L31 "apply_cbit_to_kernel_mappings") | Sets the C-bit on the kernel mappings for host SME. |
| Boot refusal | [`src/boot/main/init_memory_encryption.rs:53`](../../src/boot/main/init_memory_encryption.rs#L53 "halt_loop") | Halts when the hardware advertises encryption and enabling it faults, rather than run in plaintext. |
| Client check | `userland/nsh_cvm` | The full SNP and TDX checks, with revocation ([`userland/nsh_cvm/src/snp/check.rs:31`](../../userland/nsh_cvm/src/snp/check.rs#L31 "check"), [`userland/nsh_cvm/src/tdx/check.rs:54`](../../userland/nsh_cvm/src/tdx/check.rs#L54 "check")). |

## What an SEV-SNP guest needs and the tree lacks

1. **SNP detected.** `SEV_STATUS` bit 2 set must select the SNP path;
   bit 1 alone, SEV-ES. A kernel that sees bit 0 only runs SNP memory
   with SME host code paths.
2. **A #VC handler.** Under SEV-ES and SNP, CPUID, MSR access, port I/O
   and MMIO to shared pages raise #VC. The handler emulates each through
   the GHCB: one page per CPU, shared with the hypervisor (C-bit clear),
   whose address is set in MSR 0xC0010130. The CPUID values the
   hypervisor returns are untrusted; SNP supplies a CPUID page the
   firmware validated, and the handler answers from it.
3. **Page validation.** Every private page is validated with PVALIDATE
   before first use; a page the firmware did not validate and the kernel
   did not either faults. Memory the UEFI firmware validated is handed
   over in the memory map; the rest is validated as the frame allocator
   first gives it out, and a page found already validated is a refusal:
   the hypervisor remapped it.
4. **Shared pages for devices.** A virtio queue or buffer the hypervisor
   reads must be shared: its C-bit clear and a Page State Change through
   the GHCB to make it shared. Device DMA goes through bounce buffers in
   that shared region; no private page is ever shared for a device.
5. **The report.** `SNP_GUEST_REQUEST` with `MSG_REPORT_REQ`, encrypted
   under the VMPCK the firmware places in the secrets page, at the VMPL
   the policy names (0 for a guest with no service module). The answer
   is the 1184-byte report `nsh_cvm` reads, and the kernel hands it,
   with the VCEK certificate the host supplies, to nsh.attest through
   the same call that today returns the `NONOSATT` document.
6. **The launch measurement.** `MEASUREMENT` covers what the firmware
   loaded at launch: the OVMF image for SEV-SNP, with the hashes of the
   kernel, initrd and command line in its measured table when booted
   directly. The release build computes that digest for its firmware,
   kernel and vCPU count, and the client policy lists it
   (`SnpPolicy::measurements`, [`userland/nsh_cvm/src/snp/policy.rs:30`](../../userland/nsh_cvm/src/snp/policy.rs#L30 "measurements")).

## What a TDX guest needs and the tree lacks

1. **TDX detected.** CPUID leaf 0x21 with vendor `IntelTDX    ` selects
   the TDX path.
2. **A #VE handler.** CPUID, MSR, port I/O and MMIO raise #VE; the
   handler answers through `TDG.VP.VMCALL`, and as on SNP treats the
   values the host returns as untrusted.
3. **Accepting memory.** Private pages are accepted with
   `TDG.MEM.PAGE.ACCEPT` before first use, as the allocator gives them
   out; the memory map marks what the firmware accepted.
4. **Shared pages for devices.** The shared bit of the guest physical
   address marks a shared page; `MapGPA` converts it. Device DMA goes
   through bounce buffers in shared memory, as on SNP.
5. **The quote.** `TDG.MR.REPORT` with the 64-byte `REPORTDATA` gives a
   TD report; a quoting enclave on the host turns it into the quote
   `nsh_cvm` reads, through `TDG.VP.VMCALL<GetQuote>`. The host carries
   the quote but cannot change it: the PCK chain and the quoting enclave
   identity are checked by the client.
6. **The measurements.** `MRTD` covers the TD firmware; RTMR 0 to 2 are
   extended by the firmware with the configuration, the boot loader and
   the kernel it loads. The client policy lists each accepted release as
   `MRTD` with RTMR 0, 1 and 2 (`TdxPolicy::releases`, [`userland/nsh_cvm/src/tdx/policy.rs:35`](../../userland/nsh_cvm/src/tdx/policy.rs#L35 "releases")).

## What does not change

- nsh.attest still holds the host keys and still never holds `Network`
  ([`userland/capsule_nsh_attest/Capsule.mk:24`](../../userland/capsule_nsh_attest/Capsule.mk#L24 "CAPSULE_REQUIRED_CAPS")); the evidence is one more answer of the same call.
- The client check, its order and its refusals are as built: the guest
  supplies evidence, it does not choose what is checked.
- Availability: on every confidential VM the host can stop, pause or
  starve the guest ([nsh-v1-trust-modes.md](nsh-v1-trust-modes.md), E).

## Running a guest

An SEV-SNP guest needs an EPYC host with SNP enabled in its firmware and
a hypervisor that launches SNP guests, or a rented confidential VM of
that kind; a TDX guest, a Xeon host with TDX, or a rented TDX VM. No
such machine is part of the build lanes. Until the pieces above exist, a
rented confidential VM can run a Linux guest only, which proves the
client check against real evidence and not a NØNOS guest.

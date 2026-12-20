# capsule_prove: capabilities, files, keying and refusals

The capabilities the capsule holds, the three files on the data volume, how the device is looked up, and the refusals.

## Capabilities

From `Capsule.mk`:

```make
CAPSULE_REQUIRED_CAPS := 0xC00001879
```

That is CoreExec, IPC, Memory, Crypto, FileSystem, GraphicsDisplayQuery, GraphicsSurfaceCreate,
StreamImport and DeviceSecret. The comment above it gives the use of each bit.

AttestRead (bit 31) is optional in `Capsule.mk` (`CAPSULE_OPTIONAL_CAPS := 0x80000100`, with
Debug), and only a RECEIPT job asks for it (`src/userspace/capsule_prove/job_argv.rs`
`job_caps`), for the one MkAttestDoc a receipt makes. It also opens MkAttestEntries,
MkAcpiMeasured, MkLogTail (the kernel log) and other processes' capability masks in
MkProcStat. The window and the PROVE and DELIVER jobs never hold it.

The capsule holds no Network capability. The person places the request and the transcript on the
data volume; `nonos.prove.fetch`, the capsule meant to fetch them, does not exist yet. It also
holds no Debug capability.

## Files

All three files sit on the data volume. All integers in them are little-endian. A "word" is a
u64 below p, the modulus of the STARK field.

**The request, `/prove.request`** ([`src/assemble/request.rs`](../src/assemble/request.rs)). It is at most `REQUEST_MAX`
(209) bytes, and it must be exactly 81 + n bytes long.

| offset | bytes | field |
|---|---|---|
| 0 | 8 | `NZKDREQ1` |
| 8 | 8 | the window |
| 16 | 32 | the context nonce: four words |
| 48 | 32 | the device root the verifier accepts: four words |
| 80 | 1 | n, the verifier the length of id, 1 to 128 |
| 81 | n | the verifier id, bytes 0x21 to 0x7E |

**The registry transcript, `/registry.transcript`.** This is `Registry::transcript()` text, at
most `TRANSCRIPT_MAX` (192 MiB).

**The proof, `/proof-<16 hex>`** ([`src/assemble/output.rs`](../src/assemble/output.rs)). It is at most `OUTPUT_MAX`
(1 MiB).

| offset | bytes | field |
|---|---|---|
| 0 | 8 | `NZKDPRF1` |
| 8 | 32 | boot_root |
| 40 | 32 | kernel_root |
| 72 | 32 | device_root |
| 104 | 4 | device_depth, 1 to 20 |
| 108 | 16 | scope, two words |
| 124 | 32 | context |
| 156 | 32 | tag |
| 188 | 4 | L, the length of the proof |
| 192 | L | the proof, `nonos-device-attest` wire bytes |

To check a proof, a verifier runs `decode` and then `verify`. It must also compare the roots
with the published ones and the scope and context with its own.

## How the device is keyed

The device is looked up by `ek_id` over the TPM2B_PUBLIC of the EK, size field included. These are
the bytes `tpm2_createek` writes and the registrar hands to `MakeCredential`. The registrar must
use the same bytes when it calls `Registry::enroll`.

## Refusals

Every refusal is a `Refusal` variant ([`src/assemble/error.rs`](../src/assemble/error.rs)). Each one has its own words in the
window (`error_text.rs`). After any refusal nothing is proven, and everything the run made is
dropped.

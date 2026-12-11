# Verification coverage by subsystem

Part of [the verification architecture](ARCHITECTURE.md): what is proved for
each subsystem, and by which instrument.

### Cryptography

The crate `userland/crypto_proofs` includes the real `src/crypto` source and
checks it against the official vectors:

- SHA-256 and SHA-512 against NIST FIPS 180-4, including the one-million-byte
  long message.
- SHA-3-256 and SHA-3-512 against NIST FIPS 202.
- BLAKE3 hash, keyed hash, and derive-key against the reference test set.
- HMAC-SHA256 against RFC 4231, including that the constant-time verify rejects a
  tampered tag.
- HKDF-SHA256 extract and expand against RFC 5869.
- ChaCha20-Poly1305 against RFC 8439, including that decryption rejects a tampered
  tag, ciphertext, or associated data.
- AES-128-GCM against the NIST GCM test cases, with and without associated data.
- Ed25519 against RFC 8032: public-key derivation, deterministic signing byte for
  byte, and verification, plus rejection of flipped R, flipped S, altered
  messages, and wrong keys.
- P-256 and P-384 ECDSA verification against RFC 6979.
- secp256k1 scalar multiplication anchored on the SEC 2 generator, plus a
  deterministic RFC 6979 sign and verify round trip.
- RSA PKCS#1 v1.5 (SHA-256) verification of a 2048-bit signature produced by
  OpenSSL, so the check is proven to interoperate with a reference implementation
  rather than only with itself.

The constant-time comparison, selection, and integer-predicate primitives that
gate every MAC, tag, and signature check are proven functionally correct
(equal to the ordinary operation they replace) over roughly a million sampled
inputs and by Kani over all inputs. A masking bug in these would silently accept
or reject; the proof rules that out. The timing property itself is by
construction: the code is branch free and touches every byte.

Ed25519 is the trust root. The bootloader and the capsule loader execute code
only if this verifier accepts the signature, so proving it is byte for byte the
RFC 8032 algorithm is proving the gate that admits all other code.

### Boot

The crate `nonos-bootloader/boot_proofs` runs the real `security::tpm_nv` floor
read and raise, the floor rule and the `image_format` footer parser. Against a
TPM scripted to the specification it proves that a new TPM starts the floor at
1, that a counter the project undefines reads above its old floor, that any other
read answer is no floor, that raising never lowers, and that without a floor
Hardened and Air-Gapped refuse; `userland/tpm_enroll_proofs` runs the same files
on swtpm. Over
roughly 125,000 crafted image footers with adversarial region offsets and sizes,
the parser never panics and never returns a region slice that escapes the input.
Kani extends the core claims over all inputs.

### Kernel isolation and authorization

The crate `userland/kernel_proofs` runs the real kernel source for the memory
and authorization boundary:

- W^X. A permission set that is not a write-execute violation never encodes a
  page-table entry that is both writable and executable, so a mapper that rejects
  `is_wx_violation` cannot install a W+X page. Proven over the real `to_pte_flags`
  encoding, runnable and by Kani.
- User copy. The `check_range` guard on every kernel-to-user copy is total, and
  an accepted range is page aligned and lies inside user space without wrapping.
- Syscall decode. Decoding an untrusted `u64` syscall id never panics for any
  value, the id table is consistent with the name table, and known ids round
  trip.
- Authorization. The real `is_allowed` cap table denies an empty token every
  syscall, permits a crypto syscall only for a token that grants the crypto
  capability, and never removes access when a capability is added.
- Loader. The capsule ELF header and program-header-bounds parsers reject a
  truncated header and never let `phoff + phnum * phentsize` overflow or run past
  the file, over adversarial headers with large offsets and counts.

### IPC and paging

The Verus crate proves the IPC length gate of the kernel (zero rejected, oversized
rejected, accepted lengths bounded, send and reply sharing one gate) and the
page-permission encoding (present, writable, user, and no-execute bits matching
their permissions, no W+X under a non-violating permission, and permission
subset monotonic). The Lean modules `Ipc` and `Paging` state the same
properties abstractly.

### Network

The crate `userland/net_proofs` runs the real capsule parsers for DNS, ICMP,
ARP, TCP, and DHCP over large adversarial input sets. The DNS response parser
terminates and never panics across every two-byte compression-pointer value,
including self-referential pointers, so the classic compression-pointer loop is
absent. The ICMP and TCP parsers never return a payload slice outside the input.
The TCP reassembly buffer never panics on hostile streams of overlapping,
out-of-order, and sequence-wrapping segments, and joins contiguous data in order
while stopping at gaps. The DHCP option parser rejects an option whose length
runs past the packet rather than reading out of bounds.

### Drivers

The crate `userland/driver_proofs` proves the AHCI read/write request parser
never accepts a request that reaches past the disk: an accepted request has a
bounded sector count and `lba + count` neither overflows nor exceeds capacity.
The crate `userland/usb_proofs` proves the USB HID configuration-descriptor
parser, which runs on fully device-controlled data, never panics, rejects a
descriptor claiming a zero length rather than looping on it, and never returns
more bindings than its fixed cap.

The same pattern covers the other storage and transport drivers. The crate
`userland/nvme_proofs` proves the NVMe command bounds and that the identify
page parsers stay inside device-returned buffers, and runs the driver
enable, disable and completion waits against scripted hostile controllers:
each ends in bounded time, succeeds only on what the spec allows, and keeps
every doorbell and ring index in range. The crate
`userland/usb_msc_proofs` proves the USB mass-storage descriptor, CSW, and
request parsers reject malformed device data instead of reading through it.
The crate `userland/xhci_proofs` proves the xHCI TRB encodings match the
specification bit for bit. The crate `userland/virtio_net_proofs` proves the
virtio-net RX path confines every frame to its own slot: over hostile used
ring entries the driver clamps a claimed length to the slot payload, drops
an entry whose descriptor id names no primed slot without handing that id
back, and hands a drained slot back to the device only after the frame has
been copied out. The crate
`userland/virtio_blk_proofs` proves virtio-blk requests are bounded and
exactly framed. The crates `userland/e1000_proofs` and
`userland/rtl8139_proofs` prove the e1000 descriptor rings behave as bounded
state machines over hostile descriptors and that the RTL8139 ring walk stays
confined to its buffer across wraparound.

# NØNOS verification map

The aim: prove the code that runs and connect it to a specification. Four
verification technologies, each where it belongs. Not every row reaches the
code: a Lean module is tied to the kernel only where
[lean/REFINEMENT.md](lean/REFINEMENT.md) puts it at level 1 or 2; the Verus
crate proves its theorems for its own restatement of the kernel functions, and
includes no kernel file ([verus/README.md](verus/README.md)); a PRIMITIVE entry
is tests (known answers, fuzzing), not a proof. Every row is run by machine and
reproducible from a clean checkout (NKA-2026-037).

```
                          THE REFINEMENT CHAIN

     SPECIFICATION                IMPLEMENTATION                 PRIMITIVE
   ┌────────────────┐          ┌────────────────┐          ┌────────────────┐
   │    Lean 4      │ refined  │ Verus  (SMT,   │  rests   │ Known-answer   │
   │   abstract     │─────────▶│        on Rust)│─────────▶│ tests + fuzz,  │
   │ security theorem│  onto   │ Kani (all      │   on     │ vs NIST / RFC  │
   │                │          │       inputs)  │          │ vectors        │
   └────────────────┘          └────────────────┘          └────────────────┘
   what must be true        Kani: on the real Rust;        tested against
                            Verus: on a restatement        the vectors


                      WHAT IS PROVEN, AND BY WHAT

  SURFACE               SPEC          IMPLEMENTATION        PRIMITIVE        PR
  ─────────────────────────────────────────────────────────────────────────────
  Cryptography          Crypto        .                     56 KATs +       #265
    SHA2/SHA3/BLAKE3                                         constant-time
    HMAC/HKDF                                                (2 ZK bugs
    ChaCha/AES-GCM                                           found + fixed)
    Ed25519/P-256/P-384
    secp256k1/RSA
  Capabilities          Capability    Verus (restatement)   .               #264
  IPC length gate       Ipc           Verus (restatement)   .               #264
  Paging permissions    Paging        Verus (restatement)   .               #264
  Boot anti-rollback    AntiRollback  Kani (all u64)        runnable        #266
  Boot image parser     BootImage     Kani (total)          fuzz            #266
  Kernel W^X            Isolation     Kani (all bits)       runnable        #268
  User-copy bounds      Isolation     Kani (all addr/len)   runnable        #268
  Syscall id decode     Syscall       Kani (all u64)        runnable        #268
  Authorization gate    Authorization .                     runnable        #268
  Capsule ELF loader    Loader        .                     fuzz            #268
  Filesystem paths      Path          Kani                  runnable        #263
  Network parsers       NetParse      .                     fuzz            #267
    DNS/ICMP/ARP                                            (no panic,
    TCP/DHCP                                                 no OOB,
                                                             no loop)
  AHCI block I/O        BlockIO       Kani (all req)        fuzz            #271
  USB HID descriptor    UsbHid        .                     fuzz            #274
  NVMe block I/O        .             .                     fuzz            #276
  USB MSC parsers       .             .                     fuzz            #278
  xHCI TRB encoding     .             .                     runnable        #284
  virtio-net RX slots   .             .                     fuzz            #287
  virtio-blk requests   .             .                     fuzz            #279
  e1000 ring machines   .             .                     fuzz            #282
  RTL8139 ring walk     .             .                     fuzz            #283
  Capability extraction Capability    Charon/Aeneas on      .               #286
                                      real bits.rs MIR
  ─────────────────────────────────────────────────────────────────────────────
  Every crate: clippy -D warnings clean, zero allow(dead_code), source
  included (never copied) so a divergence is a build error.


              TRANSPARENT POST-QUANTUM PROOFS  (new)          #277

   hash-and-integer only, no trusted setup, no elliptic curve, so verification
   is post-quantum. Built from the field up, proven at each layer.

     Goldilocks     Merkle          polynomial          FRI        AIR +      end
     field      ─▶  commitment  ─▶  + low-degree    ─▶  low-    ─▶  Fiat-  ─▶  to
                    (BLAKE3)         extension           degree      Shamir     end
      [done]         [done]           [done]             test
     ring laws      binding,         LDE recovers       [open]     [open]     [open]
     in Lean       tamper-proof      the polynomial
    Stark.Field    Stark.Merkle


                        WHY THIS, NOT A MODEL ALONE

   A model proof leaves a model-implementation gap. Here each abstract theorem
   in Lean names the Verus or Kani proof that discharges it on the real Rust,
   which rests on primitives checked against the published standard vectors.

   Lean spec  ─▶  Verus / Kani on real Rust  ─▶  KAT / fuzz on real primitives
```

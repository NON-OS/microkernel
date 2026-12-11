# SME on Apple silicon

How NØNOS gives a task the Scalable Matrix Extension on the M5, and keeps
it across switches, foreign signals, exec and CPU power-down. The M5
cores report SME, SME2 and SME2p1 with a 512-bit streaming vector (SVL 64
bytes); the [M5 map](m5-map.md) holds the row (A-SME).

## The state a task owns

| Register | Size at SVL 64 | Kept in |
|---|---|---|
| Z0 to Z31 (streaming) | 32 x 64 bytes | the SME area of the task |
| P0 to P15 (streaming) | 16 x 8 bytes | the SME area of the task |
| ZA | 64 x 64 bytes | the SME area of the task |
| ZT0 (SME2) | 64 bytes | the SME area of the task |
| SVCR (SM, ZA) | one word | the slot (`Saved`) |
| FPSR | one word | the slot, so `smstop` does not lose it |
| TPIDR2_EL0 | one word | the slot (`tpidr2`) |

The area is 6,336 bytes, 16-aligned, taken on the first SME use of the task and
freed with the task (`fpu/sme_slot.rs`). Its layout comes from the SVL
RDSVL reads (`fpu/sme_layout.rs`).

## Opening SME lazily

SME starts shut for every task: CPACR_EL1.SMEN traps it at EL0 and EL1. A
the first SME instruction of task raises EC 0x1D. `sme_switch::first_use` then
opens FP/SIMD and SME for that task, since streaming moves need both, and
takes its area. A task that never runs an SME instruction costs nothing:
no area and no extra work at switch.

Tasks are offered SME (`sme_switch::OFFERED_TO_TASKS`) on a core whose ID
registers report it. A trap the kernel does not serve ends the task with a
stated line and SIGILL (`exceptions/handlers/sync.rs`, `refuse_sme`):
`not offered` when SME is shut to tasks, `mode not on` when the
instruction needed streaming mode or ZA the task had not turned on.

## Across a switch

The order is fixed, because leaving streaming mode changes what the FP/SIMD
registers hold:

1. Switch-out (`fpu/switch.rs`, `out_slot`): TPIDR2_EL0 is kept, then the
   SME save stores what SVCR says is live, leaves streaming mode and ZA
   off, and only then does the FP/SIMD save run.
2. Switch-in (`in_slot`): TPIDR2_EL0 is put back, the FP/SIMD restore runs,
   then the SME restore re-enters streaming mode and ZA as saved.

When a switch picks the task that was already running, its state is
restored all the same (`resume_own_user_state`): the save at switch-out
left streaming mode off.

## Each task TPIDR2_EL0

TPIDR2_EL0 holds the AAPCS64 lazy ZA save buffer. EL0 reaches it once
SCTLR_EL1.EnTP2 (bit 60) is set, which happens on a core with SME while
tasks are offered it (`cpu/sctlr.rs`). Each task has its own, switched with
its slot (`fpu/sme_tpidr2.rs`).

## Signals, exec and spawn

- The signal of a foreign task is refused while streaming mode or ZA is live,
  since the handler would start with state the AAPCS64 call does not
  allow (`fpu/guest.rs`, `refuse_if_sme_live`). The handlers of the libc start
  with both off.
- A native thread redirected mid-SME ([ADR 0002](../../adr/0002-thread-redirect.md))
  is delivered at once: its SME state, area and TPIDR2_EL0 move into the
  redirect held context (`fpu/held.rs`), and the handler starts with SME
  shut and TPIDR2_EL0 0. Op 2 discards whatever SME state the handler made
  and gives the thread back its own; the tick neither allocates nor frees.
- A foreign exec starts the new image with a fresh FP/SIMD and SME unit:
  SME shut, SVCR clear and TPIDR2_EL0 zero (`sme_tpidr2::fresh_image`).
- A native program learns of SME from the `hwcap=` and `hwcap2=` words the
  kernel puts in its start header (`cpu/hwcap.rs`, `cpu/start_words.rs`),
  in Linux AT_HWCAP2 bit layout: SME, SME2, SME2p1 and the sub-features
  ID_AA64SMFR0_EL1 reports (SME_I8I32, SME_F32F32 and the rest), named
  only once tasks are offered SME.
- The Tide capsule is spawned on aarch64 with an empty start header for
  those words (`src/userspace/capsule_tide/spawn.rs`), since EL0 cannot read the
  ID registers. The argv is outside the attestation of the capsule, which
  measures only the ELF: the header is a kernel constant, the words are
  written by the kernel from its own ID register read inside the spawn
  (any a parent passes are dropped), and they grant no capability, so a
  wrong word could only make Tide pick a class the core lacks and fault
  itself.

## CPU power-down

A powerdown idle state keeps TPIDR2_EL0, and SMCR_EL1 while SME is open,
in the suspend context (`asm/suspend.S`, `FLAG_SME`). ZA and the streaming
registers are not kept there, so a powerdown is not entered while SME is
open with streaming mode or ZA on (`idle_states/allow.rs`,
`sme_open::live_here`).

## How it is held

| Check | What it holds |
|---|---|
| `proof-sme` boot cell | the save and restore round trip of Z, P, ZA, ZT0 and FPSR; two slots through the halves of the switch, each with its own TPIDR2_EL0; a slot redirected in streaming mode with ZA on, through the delivery and op 2 halves, back byte for byte with its TPIDR2_EL0, FPSR and FPCR after a handler used SME (`[SME-REDIRECT] delivered=yes restored=yes handler-sme=discarded`); a thread marked mid-SME through the redirect slots, its handler starting with TPIDR2_EL0, FPSR, FPCR and Q 0 and using SME, back with every byte of Z, P, ZA, ZT0 with SME2, Q, SVCR, FPSR, FPCR and TPIDR2_EL0 after op 2 (`[SME-REDIRECT] thread: ... tpidr2=yes`, run as under [Running the proof-sme cell](#running-the-proof-sme-cell)) |
| `proof-sme-nofa64` boot cell | every `proof-sme` claim on a core without FA64, and the kernel `fa64=0` |
| `kernel_proofs` (`thread_redirect/arm`) | the hand-over on the host: no allocation at delivery, the same area back, TPIDR2_EL0, SVCR and FPSR round trips, and a clean FP/SIMD state for the handler |
| `esp-capsules` boot cell | an EL0 task ZA, Z0, P0 and TPIDR2_EL0 across 200 yields each; the kernel `[SME] svl= ezt0= smever= fa64=` line at the first open; the classes of Tide declared from the hwcap words, and its SME tiles against dot where the SMOPA of the unit is the architecture |
| `tide-sme-check` on the M5 | the tiled products of the SME class bit for bit against the dot-product class on the unit of the M5 ([decode on the M5](m5-decode.md), step 5) |
| `apple_proofs` and its `hwcap` fuzz target | the HWCAP words from any ID registers: no SME bit unless the core has SME and it is offered |
| `suspend_proofs` | the suspend context offsets and flags, the same in `suspend.h` and Rust |

## Running the proof-sme cell

On a host with `qemu-system-aarch64` (8.2 or later), from the root of the tree:

```
make nonos-mk-arm-proof-sme SIGNING_KEY=.keys/signing_key_v1.bin
python3 scripts/check_aarch64_boot.py --cell proof-sme \
  --elf target/aarch64-nonos/release/nonos-kernel --log /tmp/proof-sme.log
```

Both pass under QEMU 8.2 with `-cpu max`. The line of the kernel reads
`[SME] svl=64 ezt0=0 smever=0 fa64=1` there, then every `[SME-PROOF]` and
`[SME-REDIRECT]` line ends in `yes` (`zt0=none`, as QEMU has SME1 alone).

The `proof-sme-nofa64` cell boots the same image on a core without
FEAT_SME_FA64 (`-cpu max,sme_fa64=off`), as the M5 may be: the kernel
must say `fa64=0`, and the thread step takes Q from the saved Z
registers instead of reading it in streaming mode:

```
python3 scripts/check_aarch64_boot.py --cell proof-sme-nofa64 \
  --elf target/aarch64-nonos/release/nonos-kernel
```

## Not yet

- A run on the M5 itself: SME2 ZT0 moves and EZT0 have run in no
  emulator, since QEMU 8.2 has SME1 alone, and its 4-way SMOPA is not the
  those of architecture, so the SME tiles' equality with dot is the M5 to show
  ([runs on the M5](m5-runs.md)).

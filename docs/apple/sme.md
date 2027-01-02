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
| SVCR (SM, ZA) | one word | the slot ([`Saved`](../../src/arch/aarch64/fpu/sme_layout.rs#L89 "Saved")) |
| FPSR | one word | the slot, so `smstop` does not lose it |
| TPIDR2_EL0 | one word | the slot ([`tpidr2`](../../src/arch/aarch64/fpu/sme_slot.rs#L40 "tpidr2")) |

The area is 6,336 bytes, 16-aligned, taken on the first SME use of the task and
freed with the task ([`src/arch/aarch64/fpu/sme_slot.rs:31`](../../src/arch/aarch64/fpu/sme_slot.rs#L31 "AREA"), [`src/arch/aarch64/fpu/sme_slot.rs:56`](../../src/arch/aarch64/fpu/sme_slot.rs#L56 "area")). Its layout comes
from the SVL RDSVL reads ([`src/arch/aarch64/fpu/sme_layout.rs:37`](../../src/arch/aarch64/fpu/sme_layout.rs#L37 "new")).

## Opening SME lazily

SME starts shut for every task: CPACR_EL1.SMEN traps it at EL0 and EL1
([`src/arch/aarch64/fpu/sme_open.rs:27`](../../src/arch/aarch64/fpu/sme_open.rs#L27 "CPACR_SMEN")). The first SME instruction of a task raises EC 0x1D
([`src/arch/aarch64/exceptions/handlers/sync.rs:44`](../../src/arch/aarch64/exceptions/handlers/sync.rs#L44 "EC_SME")). `sme_switch::first_use` then opens FP/SIMD and SME
for that task, since streaming moves need both, and takes its area
([`src/arch/aarch64/fpu/sme_switch.rs:90`](../../src/arch/aarch64/fpu/sme_switch.rs#L90 "first_use")). A task that never runs an SME instruction takes no
area; a switch only keeps and puts back its TPIDR2_EL0.

Tasks are offered SME ([`src/arch/aarch64/fpu/sme_switch.rs:44`](../../src/arch/aarch64/fpu/sme_switch.rs#L44 "OFFERED_TO_TASKS")) on a core whose ID
registers report it ([`src/arch/aarch64/fpu/sme_switch.rs:76`](../../src/arch/aarch64/fpu/sme_switch.rs#L76 "has_feature")). A trap the kernel does not serve ends the
task with a stated line and SIGILL ([`src/arch/aarch64/exceptions/handlers/sync.rs:102`](../../src/arch/aarch64/exceptions/handlers/sync.rs#L102 "refuse_sme")):
`not offered` when SME is shut to tasks, `mode not on` when the
instruction needed streaming mode or ZA the task had not turned on.

## Across a switch

The order is fixed, because leaving streaming mode changes what the FP/SIMD
registers hold:

1. Switch-out ([`src/arch/aarch64/fpu/switch.rs:38`](../../src/arch/aarch64/fpu/switch.rs#L38 "out_slot")): TPIDR2_EL0 is kept, then the
   SME save stores what SVCR says is live, leaves streaming mode and ZA
   off, and only then does the FP/SIMD save run.
2. Switch-in ([`src/arch/aarch64/fpu/switch.rs:54`](../../src/arch/aarch64/fpu/switch.rs#L54 "in_slot")): TPIDR2_EL0 is put back, the FP/SIMD restore runs,
   then the SME restore re-enters streaming mode and ZA as saved.

When a switch picks the task that was already running, its state is
restored all the same ([`src/arch/outgoing.rs:38`](../../src/arch/outgoing.rs#L38 "resume_own_user_state")): the save at switch-out
left streaming mode off.

## Each task TPIDR2_EL0

TPIDR2_EL0 holds the AAPCS64 lazy ZA save buffer. EL0 reaches it once
SCTLR_EL1.EnTP2 (bit 60) is set, which happens on a core with SME while
tasks are offered it ([`src/arch/aarch64/cpu/sctlr.rs:52`](../../src/arch/aarch64/cpu/sctlr.rs#L52 "in_use"), [`src/arch/aarch64/fpu/sme_tpidr2.rs:29`](../../src/arch/aarch64/fpu/sme_tpidr2.rs#L29 "in_use")). Each task has
its own, switched with its slot ([`src/arch/aarch64/fpu/sme_tpidr2.rs:34`](../../src/arch/aarch64/fpu/sme_tpidr2.rs#L34 "keep"), [`src/arch/aarch64/fpu/sme_tpidr2.rs:43`](../../src/arch/aarch64/fpu/sme_tpidr2.rs#L43 "put")).

## Signals, exec and spawn

- A foreign thread whose signal handler starts or returns while streaming mode
  or ZA is live is ended with SIGILL, since the handler would start with state the AAPCS64 call does not
  allow ([`src/arch/aarch64/fpu/guest.rs:34`](../../src/arch/aarch64/fpu/guest.rs#L34 "refuse_if_sme_live")).
- A native thread redirected mid-SME ([ADR 0002](../../adr/0002-thread-redirect.md))
  is delivered at once: its SME state, area and TPIDR2_EL0 move into the
  redirect held context ([`src/arch/aarch64/fpu/held.rs:33`](../../src/arch/aarch64/fpu/held.rs#L33 "HeldFpu"), [`src/arch/aarch64/fpu/sme_slot.rs:68`](../../src/arch/aarch64/fpu/sme_slot.rs#L68 "give")), and the handler starts with SME
  shut and TPIDR2_EL0 0. Op 2 discards whatever SME state the handler made
  and gives the thread back its own; the tick neither allocates nor frees.
- A foreign exec starts the new image with a fresh FP/SIMD and SME unit:
  SME shut, SVCR clear and TPIDR2_EL0 zero ([`src/arch/aarch64/fpu/sme_tpidr2.rs:52`](../../src/arch/aarch64/fpu/sme_tpidr2.rs#L52 "fresh_image")).
- A native program learns of SME from the `hwcap=` and `hwcap2=` words the
  kernel puts in its start header ([`src/arch/aarch64/cpu/hwcap.rs:82`](../../src/arch/aarch64/cpu/hwcap.rs#L82 "hwcaps"), [`src/arch/aarch64/cpu/start_words.rs:34`](../../src/arch/aarch64/cpu/start_words.rs#L34 "put")),
  in the Linux AT_HWCAP2 bit layout: SME, SME2, SME2p1 and the sub-features
  ID_AA64SMFR0_EL1 reports (SME_I8I32, SME_F32F32 and the rest), named
  only once tasks are offered SME ([`src/arch/aarch64/cpu/hwcap.rs:69`](../../src/arch/aarch64/cpu/hwcap.rs#L69 "sme"), [`src/arch/aarch64/cpu/hwcap_rules.rs:95`](../../src/arch/aarch64/cpu/hwcap_rules.rs#L95 "SME_SUB")).
- The Tide capsule is spawned on aarch64 with an empty start header for
  those words ([`src/userspace/capsule_tide/spawn.rs:78`](../../src/userspace/capsule_tide/spawn.rs#L78 "argv")), since EL0 cannot read the
  ID registers. The argv is outside the capsule attestation, which
  measures only the ELF: the header is a kernel constant, the words are
  written by the kernel from its own ID register read inside the spawn
  (any a parent passes are dropped), and they grant no capability, so a
  wrong word could only make Tide pick a class the core lacks and fault
  itself.

## CPU power-down

A powerdown idle state keeps TPIDR2_EL0, and SMCR_EL1 while SME is open,
in the suspend context ([`src/arch/aarch64/asm/suspend.S:120`](../../src/arch/aarch64/asm/suspend.S#L120 "FLAG_SME")). ZA and the streaming
registers are not kept there, so a powerdown is not entered while SME is
open with streaming mode or ZA on ([`src/arch/aarch64/idle_states/allow.rs:28`](../../src/arch/aarch64/idle_states/allow.rs#L28 "live_here"),
[`src/arch/aarch64/fpu/sme_open.rs:99`](../../src/arch/aarch64/fpu/sme_open.rs#L99 "live_here")).

## How it is held

| Check | What it holds |
|---|---|
| `proof-sme` boot cell | the save and restore round trip of Z, P, ZA, ZT0 and FPSR; two slots through the halves of the switch itself, each with its own TPIDR2_EL0; a slot redirected in streaming mode with ZA on, through the delivery and op 2 halves, back byte for byte with its TPIDR2_EL0, FPSR and FPCR after a handler used SME (`[SME-REDIRECT] delivered=yes restored=yes handler-sme=discarded`); a thread marked mid-SME through the redirect slots, its handler starting with TPIDR2_EL0, FPSR, FPCR and Q 0 and using SME, back with every byte of Z, P, ZA, ZT0 with SME2, Q, SVCR, FPSR, FPCR and TPIDR2_EL0 after op 2 (`[SME-REDIRECT] thread: ... tpidr2=yes`, run as under [Running the proof-sme cell](sme-proof.md#running-the-proof-sme-cell); [`scripts/aarch64_boot_checks/processor_checks.py:40`](../../scripts/aarch64_boot_checks/processor_checks.py#L40 "judge_sme"), [`src/arch/aarch64/fpu/sme_redirect_thread_proof.rs:51`](../../src/arch/aarch64/fpu/sme_redirect_thread_proof.rs#L51 "SME-REDIRECT")) |
| `proof-sme-nofa64` boot cell | every `proof-sme` claim on a core without FA64, and the kernel `fa64=0` ([`scripts/aarch64_boot_checks/processor_checks.py:55`](../../scripts/aarch64_boot_checks/processor_checks.py#L55 "judge_sme_nofa64")) |
| `kernel_proofs` (`thread_redirect/arm`) | the hand-over on the host: no allocation at delivery, the same area back, TPIDR2_EL0, SVCR and FPSR round trips, and a clean FP/SIMD state for the handler ([`userland/kernel_proofs/src/thread_redirect/arm/sme_tests.rs:37`](../../userland/kernel_proofs/src/thread_redirect/arm/sme_tests.rs#L37 "delivery_moves_the_area_and_tpidr2_out_and_op_2_moves_them_back")) |
| `esp-capsules` boot cell | an EL0 task ZA, Z0, P0 and TPIDR2_EL0 across 200 yields each; the kernel `[SME] svl= ezt0= smever= fa64=` line at the first open; the classes of Tide declared from the hwcap words, and its SME tiles against dot where the SMOPA of the unit is the architecture ([`scripts/aarch64_boot_checks/cell_help.py:91`](../../scripts/aarch64_boot_checks/cell_help.py#L91 "esp"), [`src/arch/aarch64/fpu/sme_open.rs:120`](../../src/arch/aarch64/fpu/sme_open.rs#L120 "say_granted")) |
| `tide-sme-check` on the M5 | the tiled products of the SME class bit for bit against the dot-product class on the unit of the M5 ([decode on the M5](m5-decode.md), step 5; [`userland/tide_bench/src/bin/tide_sme_check.rs:29`](../../userland/tide_bench/src/bin/tide_sme_check.rs#L29 "main")) |
| `apple_proofs` and its `hwcap` fuzz target | the HWCAP words from any ID registers: no SME bit unless the core has SME and it is offered ([`userland/apple_proofs/fuzz/fuzz_targets/hwcap.rs:27`](../../userland/apple_proofs/fuzz/fuzz_targets/hwcap.rs#L27 "fuzz_target")) |
| `suspend_proofs` | the suspend context offsets and flags, the same in `suspend.h` and Rust ([`userland/suspend_proofs/src/layout_tests.rs:26`](../../userland/suspend_proofs/src/layout_tests.rs#L26 "rust_and_the_header_agree")) |

## Parts

- [Running the proof-sme cell](sme-proof.md)

## Not yet

- A run on the M5 itself: SME2 ZT0 moves and EZT0 have run in no
  emulator, since QEMU 8.2 has SME1 alone, and its 4-way SMOPA is not the
  one of the architecture, so the equality of the SME tiles with dot is left for the M5 to show
  ([runs on the M5](m5-runs.md)).

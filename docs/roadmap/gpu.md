# GPU support

GPU drivers and GPU inference are gated on real cards: a row passes only on
a booted image on the card itself.

## Design

1. One memory hierarchy. Tide streams weights from SSD to RAM to VRAM, and
   the NVMe driver writes into GPU memory directly by peer DMA through the
   IOMMU, so the model size is bounded by the SSD rather than VRAM.
2. Waves on the GPU: one pass over the weights advances every waiting
   thought, with speculative drafts.
3. Deterministic GPU inference: fixed kernels, reduction order and wave
   slots, so two cards of one family produce the same tokens and receipt.
4. The GPU is a capability: per-thought GPU memory is isolated by the IOMMU
   and the page tables of the card itself, cleared between owners, and granted like
   any other capability.
5. Firmware is measured: every vendor blob is hashed, recorded in PCR 14,
   and never given a network path.

## Release gates

| Row | Gate |
|---|---|
| G1 | AMD RDNA2 and RDNA3 driver: initialisation, memory, command submission and reset on a booted image on the card |
| G2 | NVIDIA Ampere and Ada driver (GSP firmware path) on an RTX 3090 or 4090 |
| G3 | Intel Arc (Xe) driver |
| G4 | compute kernels per family (matmul, attention, the Tide quantisation formats), checked against the CPU results |
| G5 | Tide on GPU: SSD to RAM to VRAM streaming with peer DMA; a model larger than VRAM runs; tokens per second at 1, 8, 16 and 32 agents published |
| G6 | deterministic GPU mode: identical tokens and receipt on two cards of one family |
| G7 | isolation: a thought cannot read the VRAM of another or of a previous owner; GPU access only by grant |
| G8 | firmware measured in PCR 14, with no network path; a refusal names the blob |
| G9 | a machine with no supported GPU runs every row on the CPU, unchanged |

The Apple silicon GPU is not covered: its hardware is undocumented.

## Test hardware

A machine with an RTX 3090 or 4090 and an AMD RDNA2 or RDNA3 card that
boots NØNOS directly, with serial console and remote power, or a host with
IOMMU passthrough. Until one is available, G1 to G8 can be built but not
passed.

# IOMMU: The boot DMA pass

Part of [IOMMU](iommu.md).

## The boot DMA pass

Before the first remapping unit is probed, the kernel acts on the DMA
record the loader hands over (`src/arch/x86_64/dma_pass/pass.rs`). It
judges the record by the same rule the hand-off was accepted under
(`src/boot/handoff/types/dma_rule.rs`), then clears Bus Master on every
function the record does not leave mastering and reads it back. A function
that will not read back stopped, or that the record lists UNSTOPPED, is
kept out of every domain, and so is the VMD of such a drive with its other
drives. A host or ISA bridge on bus 0 is always left as found, whatever the
record says of it, and so is a host bridge on another root bus of segment
0: a bus no PCI-to-PCI bridge's range covers, read from every bridge once
(`src/boot/handoff/types/dma_root.rs`). One on a bus a bridge forwards to,
or on another segment, is an endpoint like any other.

Each step is said on serial:

```
[DMA] DMA record refused, <rule>; pass not run
[DMA] kept out of every domain <segment>:<bus>:<device>.<function>
[DMA] no room to name <segment>:<bus>:<device>.<function>; every function but the owner is now kept out
[DMA] record overflowed: all but the owner kept out, no disk
[BROKER] claim refused: reaches <segment>:<bus>:<device>.<function>, kept out by the boot DMA pass
[DMA] no unit enforcing: a function kept out but not stopped still masters
```

Kept out means no domain is given to it: that holds once a remapping unit
is in service. With none enforcing, a function that would not stop keeps
mastering, and the last line says so. The summary line counts the
functions left, stopped and kept out, and the ranges kept for the owner's
domain, which bring-up maps.

A record refused at the hand-off stops the boot, and the line
`[NONOS] DMA rule broken: <rule>` names the rule it broke.

An overflowed record, one with more mastering functions than its table
holds, is not trusted: every function but the framebuffer's owner is kept
out of every domain. A claim on a function, or on one whose isolation group
or requester-id aliases reach a function kept out, is refused, so such a
boot has no disk; the framebuffer stays on screen.

The framebuffer owner's other functions, such as the HDMI audio of a
discrete GPU, are stopped rather than kept out under an overflowed record,
so the GPU's isolation group still admits its driver. One that will not
read back stopped is kept out by name, and the GPU's claim is then refused
with a line naming it; the boot framebuffer stays.

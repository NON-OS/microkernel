# `nonos hwreport`: what it reads, what it signs, what is still open

Tier 3 of the hardware evidence (`docs/roadmap/hardware.md`): on a real
machine, `nonos hwreport` takes the device inventory, the selftest and the
benchmarks, and writes a receipt the machine TPM signed. The published
compatibility list is made only of these receipts. This page records how
each part is built from what the tree already has, and names the parts that
need the maintainers' decision before they can exist.

## Parts

- [What is built, what the tool does, and reading a report into matrix rows](hwreport-tool.md)
- [Settled by the plan and the ABI](hwreport-settled.md)
- [Open questions for the maintainers](hwreport-open.md)

# Hardware evidence: failures

Every failure the hardware evidence finds has a row here: the emulated
the failing rows of the matrix ([emulated-matrix.md](emulated-matrix.md)), the
firmware replay refusals that may be NØNOS ([corpus.md](corpus.md)), and
hardware receipts that do not verify. A row is closed only by a commit that
fixes it, together with the run that shows it fixed, or by a reason it is not
NØNOS to fix.

Codes: `HW-T1-*` for the emulated matrix, `HW-T2-*` for the firmware replay
and `HW-T3-*` for hardware receipts. The failure codes of a matrix row
(`HWM-*`, `tools/hwmatrix/judge.py`) say how it failed. The `HW-` code says
which defect it is.

| Code | Where | What fails | Status |
|---|---|---|---|
| HW-T2-001 | `nonos_aml` loading an Intel processor-power SSDT of six Skylake-era boards: ASRock H170 Pro4S and Z170 Extreme4, ASUS Z170-A, G752VL and GL752VW, and Dell Inspiron 5759 | `aml-misplaced`: opcode 0x08 (Name) at offset 0x2C7, where the parser does not allow it. The SSDT is refused whole. The DSDT and the other SSDTs load. | Open. Not yet known whether the firmware is outside the ACPI grammar or `nonos_aml` misreads a package before it. Next step: compare the bytes before 0x2C7 with the disassembly of iasl in the linuxhw source. |
| HW-T2-002 | `nonos_aml` loading an SSDT of two AMD Phoenix laptops: ASUS TUF Gaming A16 FA607PV (SSDTs 9 and 23) and ROG Strix G713PV (SSDT 11) | `aml-misplaced`: opcode 0x5B81 (Field) at 0x5A0 and 0x5D6 | Open, with the same next step as HW-T2-001. |

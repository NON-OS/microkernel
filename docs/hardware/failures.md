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
| HW-T2-001 | `nonos_aml` loading an Intel processor-power SSDT (`PmRef Cpu0Ist`) of six Skylake-era boards: ASRock H170 Pro4S and Z170 Extreme4, ASUS Z170-A, G752VL and GL752VW, and Dell Inspiron 5759 | `aml-misplaced`: opcode 0x08 (Name) at offset 0x2C7. The SSDT is refused whole, and the DSDT and the other SSDTs load. The firmware `Name (LPSS, Package (0x10) {…})` has a package length of 995 bytes (`43 3E` at 0xB4), but its 16 six-dword entries end after 531. The declared length runs over the `Name (TPSS, Package (0x1E) {…})` that follows, whose own length (993 for 30 entries) is right. The firmware is outside the ACPI grammar. | the defect of Not NØNOS. On these boards NØNOS gets no LPSS or TPSS (the low-power and turbo P-state tables), so ACPI P-state control is missing there. Accepting an over-long package, as ACPICA does with a warning, is a choice for the owner. Until then the refusal stands and is named. |
| HW-T2-002 | `nonos_aml` loading SSDTs 9 and 23 of the ASUS TUF Gaming A16 FA607PV and SSDT 11 of the ROG Strix G713PV | `aml-misplaced`: opcode 0x5B81 (Field) at 0x5A0 and 0x5D6. The table defines `Name (ASMI, 0xB2)` and then `OperationRegion (PSMI, SystemIO, ASMI, 2)`. The parser counted a call arguments only from Methods and method Externals, so it read `ASMI` as the DSDT one-argument method at the root. It took the `2` as the argument of that call, and the Field as the length of the region. | Fixed. The parser now records every object a table defines that is never called (Name, Device, OperationRegion, Processor and the like) with no arguments, so the nearer definition wins as section 5.3 search rules say. The regression test (`nonos_aml_proofs` `load_arity_tests`) fails at the parent commit and passes with the fix. The full replay now refuses 7 tables, not 10. |

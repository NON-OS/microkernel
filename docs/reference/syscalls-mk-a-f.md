# System calls: microkernel, MA to MF

Part of the [generated reference](README.md).

89 calls, in tag order. The number is the four ASCII letters of the tag packed little-endian. The gate is the capability check the kernel applies before the call runs; `valid_token` admits any valid token.

`python3 tools/doc_ref/doc_ref.py` writes this page from `abi/syscalls.toml` and `src/syscall/abi/registry/`. Edit the source and run it again; `--check` fails when the page and the source differ.

| Tag | Number | Name | Gate | Arguments | Returns |
|---|---|---|---|---|---|
| `MACP` | `0x5043414D` | `MkAcpiCpu` | `AcpiOwner` | `record: u8*` in, `len: u64` in | `i64` |
| `MADC` | `0x4344414D` | `MkAttestDoc` | `AttestRead` | `challenge_ptr: u64` in, `out_ptr: u64` out, `out_len: u64` in | `i64` |
| `MADN` | `0x4E44414D` | `MkAcpiDeviceName` | `DeviceEnum` | `mode: u64` in, `pid: u64` in, `device_id: u64` in, `out: u8*` out | `i64` |
| `MAEN` | `0x4E45414D` | `MkAttestEntries` | `AttestRead` | `out_ptr: u64` out, `out_len: u64` in | `i64` |
| `MAEV` | `0x5645414D` | `MkAcpiEvent` | `AcpiOwner` | `kind: u64` in, `value: u64` in | `i64` |
| `MAFO` | `0x4F46414D` | `MkAcpiFunctionOf` | `AcpiOwner` | `mode: u64` in, `pid: u64` in, `device_id: u64` in | `i64` |
| `MAFP` | `0x5046414D` | `MkAcpiFirstPass` | `AcpiOwner` | none | `i64` |
| `MAHE` | `0x4548414D` | `MkAcpiHwError` | `AcpiOwner` | `severity: u64` in | `i64` |
| `MAHO` | `0x4F48414D` | `MkAcpiHolds` | `AcpiOwner` | `mode: u64` in, `pid: u64` in, `segment: u64` in, `bus_devfn: u64` in | `i64` |
| `MAHR` | `0x5248414D` | `MkAppleHidRead` | `InputSource` | `out: u8*` out, `out_len: usize` in | `i64` |
| `MAIN` | `0x4E49414D` | `MkAppInstall` | `AppInstall` | `listing_ptr: u64` in, `listing_len: u64` in, `release_ptr: u64` in, `release_len: u64` in | `i64` |
| `MAIS` | `0x5349414D` | `MkAppInstallStatus` | any of `AppInstall`, `LocalSign` | `listing_ptr: u64` in, `listing_len: u64` in, `op: u64` in, `buf_ptr: u8*` inout, `buf_len: u64` in | `i64` |
| `MALD` | `0x444C414D` | `MkAcpiLoaded` | `AcpiOwner` | `table: u8*` in, `len: u64` in | `i64` |
| `MALP` | `0x504C414D` | `MkAcpiLpit` | `AcpiOwner` | `index: u64` in, `field: u64` in | `i64` |
| `MAMR` | `0x524D414D` | `MkAcpiReserved` | `AcpiOwner` | `ranges: u8*` in, `len: u64` in | `i64` |
| `MAMT` | `0x544D414D` | `MkAcpiMeasured` | `AttestRead` | `out_ptr: u8*` out, `out_len: u64` in | `i64` |
| `MAOG` | `0x474F414D` | `MkAcpiOscGrant` | `AcpiOwner` | `segment: u64` in, `buses: u64` in, `offered: u64` in, `granted: u64` in | `i64` |
| `MAPD` | `0x4450414D` | `MkAcpiPlatformDevice` | `AcpiOwner` | `record: u8*` in, `len: u64` in | `i64` |
| `MAPL` | `0x4C50414D` | `MkAppLaunch` | `AppInstall` | `listing_ptr: u64` in, `listing_len: u64` in, `word_ptr: u64` in, `word_len: u64` in | `i64` |
| `MAPW` | `0x5750414D` | `MkAcpiPower` | `AcpiOwner` | `report: u64` in | `i64` |
| `MAPX` | `0x5850414D` | `MkAcpiProximity` | `AcpiOwner` | `segment: u64` in, `buses: u64` in, `domain: u64` in | `i64` |
| `MAPY` | `0x5950414D` | `MkAttestPolicy` | `valid_token` | `out_ptr: u64` out, `out_len: u64` in | `i64` |
| `MASL` | `0x4C53414D` | `MkAcpiSleep` | `AcpiOwner` | `state: u64` in, `slp_typ_a: u64` in, `slp_typ_b: u64` in | `i64` |
| `MAST` | `0x5453414D` | `MkAttestStatus` | `valid_token` | `out_ptr: u64` out | `i64` |
| `MATL` | `0x4C54414D` | `MkAcpiThermalLimit` | `AcpiOwner` | `uid: u64` in, `percent: u64` in | `i64` |
| `MAUN` | `0x4E55414D` | `MkAppUninstall` | `AppInstall` | `listing_ptr: u64` in, `listing_len: u64` in | `i64` |
| `MAUP` | `0x5055414D` | `MkAcpiUsbPorts` | `AcpiOwner` | `segment: u64` in, `bus_devfn: u64` in, `facts: u8*` in, `len: u64` in | `i64` |
| `MAXP` | `0x5058414D` | `MkAcpiExternalPort` | `AcpiOwner` | `segment: u64` in, `bus_devfn: u64` in, `flags: u64` in | `i64` |
| `MBAG` | `0x4741424D` | `MkBootAggregate` | `valid_token` | `out_ptr: u64` out, `out_len: u64` in | `i64` |
| `MBAT` | `0x5441424D` | `MkBatteryStatus` | `valid_token` | `form: u64` in | `i64` |
| `MBFB` | `0x4246424D` | `MkBootFramebuffer` | `Mmio` | `device_id: u64` in, `out: u8*` out, `out_len: usize` in | `i64` |
| `MBFC` | `0x4346424D` | `MkBootFacts` | `AttestRead` | `out_ptr: u64` out, `out_len: u64` in, `selector: u64` in | `i64` |
| `MBGL` | `0x4C47424D` | `MkBootLogo` | `valid_token` | `which: u64` in, `out: u8*` out, `len: usize` in | `i64` |
| `MBSL` | `0x4C53424D` | `MkBootSlots` | `DeviceSecret` | `out_ptr: u64` out, `out_len: u64` in | `i64` |
| `MBTA` | `0x4154424D` | `MkBootAttest` | `valid_token` | `out_ptr: u64` out, `out_len: u64` in | `i64` |
| `MCBD` | `0x4442434D` | `MkConsentBand` | `Mmio` | `width: u64` in, `height: u64` in, `flags: u64` in, `out: u8*` out, `out_len: usize` in | `i64` |
| `MCCK` | `0x4B43434D` | `MkCapCheck` | `valid_token` | `target_pid: u32` in, `caps_mask: u64` in | `i64` |
| `MCEN` | `0x4E45434D` | `MkBootCensus` | `AttestRead` | `out_ptr: u64` out, `out_len: u64` in | `i64` |
| `MCGT` | `0x5447434D` | `MkCapGrant` | `Admin` | `target_pid: u32` in, `cap_mask: u64` in | `i64` |
| `MCLD` | `0x444C434D` | `MkCapsuleLoad` | all of `CoreExec`, `IPC`, `Memory` | `req_ptr: u64` in | `i64` |
| `MCOF` | `0x464F434D` | `MkCapsOf` | `SpawnBroker` | `pid: u64` in, `bit: u64` in, `sent_ms: u64` in | `i64` |
| `MCPG` | `0x4750434D` | `MkClockPage` | `valid_token` | none | `i64` |
| `MCPU` | `0x5550434D` | `MkCpuTime` | `valid_token` | `which: u64` in | `i64` |
| `MCRV` | `0x5652434D` | `MkCapRevoke` | `valid_token` | `target_pid: u32` in, `cap_mask: u64` in | `i64` |
| `MCVF` | `0x4656434D` | `MkCapsuleVerify` | all of `CoreExec`, `IPC`, `Memory` | `req_ptr: u64` in, `out_ptr: u64` out | `i64` |
| `MDBG` | `0x4742444D` | `MkDebug` | `Debug` | `tag: u8*` in, `tag_len: usize` in | `i64` |
| `MDCL` | `0x4C43444D` | `MkDeviceClaim` | `Driver` | `device_id: u64` in | `i64` |
| `MDFB` | `0x4246444D` | `MkDataFeedBegin` | `StreamImport` | `name_ptr: u64` in, `name_len: u64` in, `sha256_ptr: u64` in, `bytes: u64` in, `probe: u64` in | `i64` |
| `MDFD` | `0x4446444D` | `MkDataFeed` | `StreamImport` | `buf_ptr: u64` in, `buf_len: u64` in, `end: u64` in | `i64` |
| `MDGR` | `0x5247444D` | `MkDevGrant` | `valid_token` | `op: u64` in, `elf_ptr_or_answer: u64` in, `elf_len: u64` in, `trailer_ptr: u64` in, `ceiling: u64` in, `unit: u64` in | `i64` |
| `MDHO` | `0x4F48444D` | `MkDataHandover` | all of `StoreWrite`, `FileSystem` | none | `i64` |
| `MDIM` | `0x4D49444D` | `MkDataImport` | all of `StoreWrite`, `FileSystem` | `name_ptr: u64` in, `name_len: u64` in, `sha256_ptr: u64` in, `bytes: u64` in | `i64` |
| `MDIR` | `0x5249444D` | `MkDataImportRead` | all of `FileSystem`, `StoreWrite` | `handle: u64` in, `import_bytes: u64` in, `offset: u64` in, `len: u64` in | `i64` |
| `MDIS` | `0x5349444D` | `MkDmaImportSurface` | all of `Dma`, `GraphicsSurfaceMap` | `device_id: u64` in, `claim_epoch: u64` in, `handle: u64` in, `import_out: u8*` out | `i64` |
| `MDLS` | `0x534C444D` | `MkDeviceList` | `DeviceEnum` | `class: u32` in, `buf: u8*` out, `count: usize` in | `i64` |
| `MDMM` | `0x4D4D444D` | `MkDmaMap` | `Dma` | `device_id: u64` in, `claim_epoch: u64` in, `length: usize` in, `flags: u32` in, `grant_out: u8*` out | `i64` |
| `MDMU` | `0x554D444D` | `MkDmaUnmap` | `Dma` | `grant_id: u64` in | `i64` |
| `MDNN` | `0x4E4E444D` | `MkDeviceNode` | `DeviceEnum` | `device_id: u64` in | `i64` |
| `MDPW` | `0x5750444D` | `MkDataPassphrase` | all of `StoreWrite`, `FileSystem` | `create: u64` in, `passphrase_ptr: u64` in, `passphrase_len: u64` in | `i64` |
| `MDRC` | `0x4352444D` | `MkDevRootConfirm` | `EnrolDevRoot` | `answer: u64` in | `i64` |
| `MDRD` | `0x4452444D` | `MkDataRead` | `FileSystem` | `name_ptr: u64` in, `name_len: u64` in, `offset: u64` in, `buf: u64` out, `buf_len: u64` in, `peer: u64` in | `i64` |
| `MDRL` | `0x4C52444D` | `MkDeviceRelease` | `Driver` | `device_id: u64` in | `i64` |
| `MDRM` | `0x4D52444D` | `MkDataRemove` | `StreamImport` | `name_ptr: u64` in, `name_len: u64` in | `i64` |
| `MDRO` | `0x4F52444D` | `MkDevRootLocal` | `EnrolDevRoot` | none | `i64` |
| `MDRQ` | `0x5152444D` | `MkDevRootRequest` | `EnrolDevRoot` | `root_ptr: u64` in | `i64` |
| `MDST` | `0x5453444D` | `MkDataStat` | `FileSystem` | `name_ptr: u64` in, `name_len: u64` in | `i64` |
| `MDUS` | `0x5355444D` | `MkDmaUnimportSurface` | all of `Dma`, `GraphicsSurfaceMap` | `import_id: u64` in | `i64` |
| `MDVP` | `0x5056444D` | `MkDriveProof` | any of `DrivePackages`, `ForeignExec` | `role: u64` in, `path_ptr: u64` in, `path_len: u64` in, `image_ptr: u64` in, `image_len: u64` in, `out: u64` out | `i64` |
| `MDVR` | `0x5256444D` | `MkDriveRead` | any of `DrivePackages`, `DriveModels` | `role: u64` in, `lba: u64` in, `buf: u64` in, `len: u64` in | `i64` |
| `MDVS` | `0x5356444D` | `MkDeviceSecret` | `DeviceSecret` | `out_ptr: u64` out, `out_len: u64` in | `i64` |
| `MDVW` | `0x5756444D` | `MkDisplayVsyncWait` | `GraphicsDisplayQuery` | `display_id: u32` in, `timeout_us: u32` in | `i64` |
| `MENR` | `0x524E454D` | `MkEnroll` | any of `DeviceSecret`, `Enrol` | `op: u64` in, `kind: u64` in, `in_ptr: u64` in, `in_len: u64` in, `out_ptr: u64` out, `out_len: u64` in | `i64` |
| `MERR` | `0x5252454D` | `MkProcError` | `IPC` | `pid: u64` in, `buf_ptr: u64` out, `buf_len: usize` in | `i64` |
| `MEXG` | `0x4758454D` | `MkExitGroup` | `valid_token` | `code: u32` in | `!` |
| `MEXT` | `0x5458454D` | `MkExit` | `valid_token` | `code: u32` in | `!` |
| `MFAF` | `0x4641464D` | `MkFamilyFact` | `Network` | `pid: u32` in, `what: u64` in, `ptr: u64` in, `len: u64` in | `i64` |
| `MFCX` | `0x5843464D` | `MkForeignContext` | `ForeignExec` | `pid: u32` in, `out: u64*` out | `i64` |
| `MFEX` | `0x5845464D` | `MkForeignExec` | `ForeignExec` | `pid: u32` in, `entry: u64` in, `rsp: u64` in | `i64` |
| `MFFK` | `0x4B46464D` | `MkForeignFork` | `ForeignExec` | `pid: u32` in, `rsp: u64` in | `i64` |
| `MFIN` | `0x4E49464D` | `MkForeignInterrupt` | `ForeignExec` | `pid: u32` in | `i64` |
| `MFRP` | `0x5052464D` | `MkForeignReply` | `ForeignExec` | `pid: u32` in, `value: u64` in | `i64` |
| `MFRT` | `0x5452464D` | `MkFileRoot` | `IPC` | `pid: u64` in, `buf: u64` out, `len: u64` in | `i64` |
| `MFSG` | `0x4753464D` | `MkForeignSignal` | `ForeignExec` | `pid: u32` in, `regs: u64*` in, `kind: u64` in | `i64` |
| `MFSP` | `0x5053464D` | `MkForeignSpawn` | `ForeignExec` | `name_ptr: u64` in, `name_len: u64` in | `i64` |
| `MFST` | `0x5453464D` | `MkForeignStart` | `ForeignExec` | `pid: u32` in, `entry: u64` in, `rsp: u64` in | `i64` |
| `MFTH` | `0x4854464D` | `MkForeignThread` | `ForeignExec` | `pid: u32` in, `entry: u64` in, `rsp: u64` in, `tls: u64` in, `from: u32` in | `i64` |
| `MFTK` | `0x4B54464D` | `MkFutexWake` | `valid_token` | `vaddr: u64` in, `count: u64` in | `i64` |
| `MFTW` | `0x5754464D` | `MkFutexWait` | `valid_token` | `vaddr: u64` in, `expected: u32` in, `timeout_ms: u64` in | `i64` |
| `MFWT` | `0x5457464D` | `MkForeignWait` | `ForeignExec` | `out: u8*` out, `out_len: usize` in, `timeout_ms: u64` in | `i64` |

# System calls: microkernel, MQ to MZ

Part of the [generated reference](README.md).

55 calls, in tag order. The number is the four ASCII letters of the tag packed little-endian. The gate is the capability check the kernel applies before the call runs; `valid_token` admits any valid token.

`python3 tools/doc_ref/doc_ref.py` writes this page from `abi/syscalls.toml` and `src/syscall/abi/registry/`. Edit the source and run it again; `--check` fails when the page and the source differ.

| Tag | Number | Name | Gate | Arguments | Returns |
|---|---|---|---|---|---|
| `MRGN` | `0x4E47524D` | `MkAcpiRegion` | `AcpiOwner` | `space: u64` in, `base: u64` in, `length: u64` in, `out_ptr: u64*` out | `i64` |
| `MRIO` | `0x4F49524D` | `MkAcpiPort` | `AcpiOwner` | `port: u64` in, `width: u64` in, `write: u64` in, `value: u64` in | `i64` |
| `MRPC` | `0x4350524D` | `MkAcpiPci` | `AcpiOwner` | `address: u64` in, `width: u64` in, `write: u64` in, `value: u64` in | `i64` |
| `MRSL` | `0x4C53524D` | `MkAcpiSlot` | `AcpiOwner` | `at: u64` in, `which: u64` in, `write: u64` in, `value: u64` in | `i64` |
| `MSAT` | `0x5441534D` | `MkSurfaceAttach` | `GraphicsSurfaceMap` | `handle: u64` in, `desc_out: u8*` out | `i64` |
| `MSCA` | `0x4143534D` | `MkSendConsentAsk` | `AttestRead` | `digest_ptr: u64` in | `i64` |
| `MSCR` | `0x5243534D` | `MkSendConsentRedeem` | `AttestRead` | `digest_ptr: u64` in, `code: u64` in | `i64` |
| `MSCT` | `0x5443534D` | `MkSendConsentTake` | `Network` | `digest_ptr: u64` in, `sender: u64` in | `i64` |
| `MSEW` | `0x5745534D` | `MkStderrWrite` | `IPC` | `user_ptr: u64` in, `len: u64` in | `i64` |
| `MSFR` | `0x5246534D` | `MkSurfaceFenceRelease` | `GraphicsSurfaceMap` | `handle: u64` in | `i64` |
| `MSFW` | `0x5746534D` | `MkSurfaceFenceWait` | `GraphicsSurfaceCreate` | `sid: u64` in, `seen: u32` in, `timeout_ms: u64` in | `i64` |
| `MSLD` | `0x444C534D` | `MkSealDrop` | `DeviceSecret` | `app_id_ptr: u64` in, `seal_no: u64` in | `i64` |
| `MSLP` | `0x504C534D` | `MkSealPeek` | `DeviceSecret` | `app_id_ptr: u64` in, `out_ptr: u64` out, `out_len: u64` in | `i64` |
| `MSLR` | `0x524C534D` | `MkSealRead` | `DeviceSecret` | `app_id_ptr: u64` in, `out_ptr: u64` out, `out_len: u64` in, `pid: u64` in | `i64` |
| `MSMB` | `0x424D534D` | `MkSmbiosTable` | `AcpiOwner` | `which: u64` in, `out_ptr: u8*` out, `out_len: u64` in | `i64` |
| `MSNT` | `0x544E534D` | `MkSealNote` | `ForeignExec` | `slot: u64` in, `word_ptr: u64` in | `i64` |
| `MSOW` | `0x574F534D` | `MkStdoutWrite` | `IPC` | `user_ptr: u64` in, `len: u64` in | `i64` |
| `MSPI` | `0x4950534D` | `MkSpawnInstance` | `SpawnWindow` | `name_ptr: u64` in, `name_len: u64` in | `i64` |
| `MSPN` | `0x4E50534D` | `MkProcSpawn` | all of `CoreExec`, `IPC`, `Memory`, `ProcessSpawn` | `req_ptr: u64` in | `i64` |
| `MSPR` | `0x5250534D` | `MkSurfacePresent` | `GraphicsPresent` | `handle: u64` in, `x: u64` in, `y: u64` in, `w: u64` in, `h: u64` in | `i64` |
| `MSRD` | `0x4452534D` | `MkStdinRead` | `IPC` | `buf_ptr: u64` out, `buf_len: usize` in | `i64` |
| `MSRG` | `0x4752534D` | `MkSurfaceRegister` | `GraphicsSurfaceCreate` | `desc: u8*` in | `i64` |
| `MSRL` | `0x4C52534D` | `MkSurfaceRelease` | `GraphicsSurfaceCreate` | `handle: u64` in | `i64` |
| `MSRR` | `0x5252534D` | `MkStoreRead` | `StoreWrite` | `lba: u64` in, `user_ptr: u64` out, `len: u64` in | `i64` |
| `MSRV` | `0x5652534D` | `MkServeOne` | `ForeignExec` | `name_ptr: u64` in, `name_len: u64` in, `key_ptr: u64` in, `key_len: u64` in | `i64` |
| `MSSH` | `0x4853534D` | `MkSurfaceShare` | `GraphicsSurfaceCreate` | `sid: u64` in, `receiver_pid: u32` in, `flags: u64` in | `i64` |
| `MSTB` | `0x4254534D` | `MkSetTls` | `valid_token` | `base: u64` in | `i64` |
| `MSVL` | `0x4C56534D` | `MkServiceLookup` | `IPC` | `name: u8*` in, `name_len: usize` in, `port_out: u32*` out, `pid_out: u32*` out | `i64` |
| `MSVR` | `0x5256534D` | `MkServiceRegister` | `IPC` | `name_ptr: u64` in, `name_len: usize` in, `port: u32` in | `i64` |
| `MSWR` | `0x5257534D` | `MkStoreWrite` | `StoreWrite` | `lba: u64` in, `user_ptr: u64` in, `len: u64` in | `i64` |
| `MTAD` | `0x4441544D` | `MkTimeAdjust` | `TimeSet` | `correct_ms: u64` in | `i64` |
| `MTBL` | `0x4C42544D` | `MkAcpiTable` | `AcpiOwner` | `signature: u64` in, `instance: u64` in, `out_ptr: u8*` out, `out_len: u64` in | `i64` |
| `MTCL` | `0x4C43544D` | `MkToolchainList` | `valid_token` | `index: u64` in, `out: u8*` out | `i64` |
| `MTCR` | `0x5243544D` | `MkToolchainRead` | `valid_token` | `bundle: u64` in, `offset: u64` in, `len: u64` in, `buf: u8*` out | `i64` |
| `MTGR` | `0x5247544D` | `MkThreadGroup` | `IPC` | `pid: u64` in | `i64` |
| `MTMS` | `0x534D544D` | `MkTimeMillis` | `valid_token` | none | `i64` |
| `MTNM` | `0x4D4E544D` | `MkThreadName` | `valid_token` | `op: u64` in, `pid: u32` in, `buf_ptr: u64` inout, `buf_len: usize` in | `i64` |
| `MTOW` | `0x574F544D` | `MkTpmOwner` | `valid_token` | `op: u64` in, `consent: u64` in, `state_ptr: u64*` out | `i64` |
| `MTPV` | `0x5650544D` | `MkTpmVendor` | `AttestRead` | `out_ptr: u64` out, `out_len: u64` in | `i64` |
| `MTRD` | `0x4452544D` | `MkThreadRedirect` | `ThreadRedirect` | `op: u64` in, `arg: u64` in, `unused: u64` in | `i64` |
| `MTRN` | `0x4E52544D` | `MkToolRun` | `IPC` | `name_ptr: u64` in, `name_len: u64` in, `argv_ptr: u64` in, `argv_len: u64` in, `env_ptr: u64` in, `env_len: u64` in | `i64` |
| `MTRT` | `0x5452544D` | `MkTimeRtc` | `valid_token` | `out_ptr: u64` out | `i64` |
| `MTSP` | `0x5053544D` | `MkThreadSpawn` | `IPC` | `entry: u64` in, `stack: u64` in | `i64` |
| `MTTQ` | `0x5154544D` | `MkTtyQuery` | `valid_token` | `fd: u64` in | `i64` |
| `MTTY` | `0x5954544D` | `MkTtySet` | `IPC` | `pid: u64` in, `streams: u64` in, `cols: u64` in, `rows: u64` in | `i64` |
| `MUMP` | `0x504D554D` | `MkMunmap` | `Memory` | `addr: u64` in, `len: usize` in | `i64` |
| `MUOD` | `0x444F554D` | `MkUserObjDrop` | `UserFiles` | `id: u64` in | `i64` |
| `MUOP` | `0x504F554D` | `MkUserObjPut` | `UserFiles` | `id: u64` in, `buf_ptr: u64` in, `buf_len: u64` in | `i64` |
| `MUOR` | `0x524F554D` | `MkUserObjRead` | `UserFiles` | `id: u64` in, `offset: u64` in, `buf_ptr: u64` out, `buf_len: u64` in | `i64` |
| `MUOS` | `0x534F554D` | `MkUserObjSize` | `UserFiles` | `id: u64` in | `i64` |
| `MUPF` | `0x4650554D` | `MkUsbPortFacts` | `DeviceEnum` | `device_id: u64` in, `out: u8*` out, `len: u64` in | `i64` |
| `MWAT` | `0x5441574D` | `MkWait` | `IPC` | `pid: u64` in, `timeout_ms: u64` in | `i64` |
| `MWBC` | `0x4342574D` | `MkWorkbenchConsent` | `valid_token` | `op: u64` in, `a: u64` in, `b: u64` in, `c: u64` in | `i64` |
| `MWBO` | `0x4F42574D` | `MkWorkbenchOf` | `valid_token` | `pid: u64` in, `host_ptr: u8*` in, `host_len: u64` in, `out_ptr: u8*` out | `i64` |
| `MYLD` | `0x444C594D` | `MkYield` | `valid_token` | none | `i64` |
